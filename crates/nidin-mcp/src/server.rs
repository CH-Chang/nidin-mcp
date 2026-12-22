use std::collections::HashSet;
use std::io::Cursor;
use std::path::PathBuf;

use base64::Engine;
use base64::prelude::BASE64_STANDARD;
use image::{DynamicImage, ImageFormat, Luma};
use nidin_sdk::models::auth::UpdateUserInfoRequest;
use nidin_sdk::models::group_buy::{GroupBuyingStatus, group_buy_url};
use nidin_sdk::models::member::{
    CouponListQuery, MembershipListQuery, PointHistoryQuery, PointListQuery,
};
use nidin_sdk::models::menu::{MenuProduct, OnShelfMenu};
use nidin_sdk::models::order::{
    AddCartProductRequest, CartListRequest, CartProductItem, CartProductPayload, CreateCartRequest,
    DEFAULT_ORDER_STATUSES, ORDER_TYPE_GROUP_HEAD, OrderListQuery, StartTradeRequest,
    SubmitOrderRequest,
};
use nidin_sdk::models::platform::SearchBrandRequest;
use nidin_sdk::models::store::{StorePositionNewQuery, StorePositionQuery};
use nidin_sdk::{LinePayTrade, NidinClient, NidinError, Session};
use qrcode::QrCode;
use qrcode::render::unicode::Dense1x2;
use rmcp::handler::server::router::tool::ToolRouter;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{
    CallToolResult, ContentBlock, ErrorData as McpError, Implementation, ServerCapabilities,
    ServerConfig,
};
use rmcp::{ServerHandler, tool, tool_handler, tool_router};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

const REDIRECT_TRADE_TYPES: [u64; 9] = [701, 707, 713, 716, 717, 718, 719, 720, 908];
const PAYMENT_STATUS_PAID: u64 = 13;

#[derive(Clone)]
pub struct NidinMcpServer {
    client: NidinClient,
    session_path: PathBuf,
    tool_router: ToolRouter<Self>,
}

fn default_session_path() -> PathBuf {
    if let Ok(custom) = std::env::var("NIDIN_SESSION_PATH")
        && !custom.trim().is_empty()
    {
        return PathBuf::from(custom);
    }
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("nidin-mcp")
        .join("session.json")
}

fn json_result<T: Serialize>(value: &T) -> Result<CallToolResult, McpError> {
    let text = serde_json::to_string_pretty(value)
        .map_err(|e| McpError::internal_error(format!("serialize error: {e}"), None))?;
    Ok(CallToolResult::success(vec![ContentBlock::text(text)]))
}

fn qr_contents(url: &str) -> anyhow::Result<[ContentBlock; 2]> {
    let code = QrCode::new(url)?;
    let text = code
        .render::<Dense1x2>()
        .dark_color(Dense1x2::Light)
        .light_color(Dense1x2::Dark)
        .build();
    let picture = code.render::<Luma<u8>>().min_dimensions(320, 320).build();
    let mut png = Cursor::new(Vec::new());
    DynamicImage::ImageLuma8(picture).write_to(&mut png, ImageFormat::Png)?;
    Ok([
        ContentBlock::text(text),
        ContentBlock::image(BASE64_STANDARD.encode(png.into_inner()), "image/png"),
    ])
}

async fn confirm_line_pay(trade: &LinePayTrade) -> nidin_sdk::Result<Value> {
    let status = trade.status().await?;
    if let Some(url) = status.confirm_url() {
        trade.confirm(url).await?;
    }
    Ok(json!({
        "return_code": status.return_code,
        "return_message": status.return_message,
        "confirmed": status.confirm_url().is_some(),
    }))
}

fn member_json(order: &Value, products: &Value) -> Value {
    let subtotal: f64 = products
        .as_array()
        .into_iter()
        .flatten()
        .map(|p| p["price"].as_f64().unwrap_or(0.0) * p["amount"].as_f64().unwrap_or(0.0))
        .sum();
    json!({
        "order_id": order["order_id"],
        "name": order["contact_name"],
        "subtotal": subtotal,
        "products": products,
    })
}

fn base_product_json(menu: &OnShelfMenu, product: &MenuProduct) -> Value {
    let combines: Vec<Value> = menu
        .product_combines(product)
        .into_iter()
        .map(|c| {
            json!({
                "combine_id": c.combine_id,
                "name": c.name,
                "price": c.product_price().or(product.price),
                "options": menu.combine_options(c).into_iter().map(|(o, price)| json!({
                    "option_id": o.product_id,
                    "price": price,
                })).collect::<Vec<_>>(),
            })
        })
        .collect();
    let available: HashSet<u64> = menu
        .product_combines(product)
        .into_iter()
        .flat_map(|c| menu.combine_options(c))
        .map(|(o, _)| o.product_id)
        .collect();
    let adjusts: Vec<Value> = menu
        .product_adjusts(product)
        .into_iter()
        .filter_map(|(adj, mut opts)| {
            opts.retain(|o| available.contains(&o.product_id));
            (!opts.is_empty()).then(|| {
                json!({
                    "adjust_id": adj.product_id,
                    "name": adj.name,
                    "is_mandatory": adj.is_mandatory,
                    "min_limit": adj.min_limit,
                    "max_limit": adj.max_limit,
                    "options": opts.into_iter().map(|o| json!({
                        "option_id": o.product_id,
                        "name": o.name,
                        "price": o.price,
                    })).collect::<Vec<_>>(),
                })
            })
        })
        .collect();
    json!({
        "product_id": product.product_id,
        "name": product.name,
        "price": product.price,
        "type": product.product_type,
        "description": product.description,
        "combines": combines,
        "adjusts": adjusts,
    })
}

fn product_json(menu: &OnShelfMenu, product: &MenuProduct) -> Value {
    let mut value = base_product_json(menu, product);
    let blocks: Vec<Value> = menu
        .product_blocks(product)
        .into_iter()
        .map(|(block, products)| {
            json!({
                "block_id": block.product_id,
                "name": block.name,
                "is_mandatory": block.is_mandatory,
                "min_limit": block.min_limit,
                "max_limit": block.max_limit,
                "products": products.into_iter().map(|p| base_product_json(menu, p)).collect::<Vec<_>>(),
            })
        })
        .collect();
    if !blocks.is_empty() {
        value["blocks"] = Value::Array(blocks);
    }
    value
}

fn map_err(err: NidinError) -> McpError {
    McpError::internal_error(err.to_string(), None)
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct LoginParams {
    #[schemars(description = "Phone number account (e.g. 09xxxxxxxx)")]
    pub phone: String,
    #[schemars(description = "Account password")]
    pub password: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct UpdateUserInfoParams {
    pub name: Option<String>,
    pub nickname: Option<String>,
    pub phone: Option<String>,
    #[schemars(description = "0 = undisclosed, 1 = male, 2 = female")]
    pub sex: Option<u8>,
    pub email: Option<String>,
    pub birth: Option<String>,
    pub city_code: Option<u32>,
    pub area_code: Option<u32>,
    pub address_short: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct GeoAddressParams {
    #[schemars(description = "Taiwanese address string to geocode into latitude/longitude")]
    pub address: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct SearchBrandsParams {
    #[schemars(description = "Brand search keyword (e.g. COMEBUY, 迷客夏)")]
    pub keyword: String,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub city_code: Option<u32>,
    pub area_code: Option<u32>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct BrandInfoParams {
    pub brand_code: String,
    pub city_code: Option<u32>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct FindStoresParams {
    pub latitude: f64,
    pub longitude: f64,
    pub brand_code: Option<String>,
    #[schemars(description = "Optional radius filter in kilometers (integer, e.g. 5)")]
    pub distance_km: Option<u32>,
    pub address: Option<String>,
    pub page: Option<u32>,
    pub count: Option<u32>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct StoreIdParams {
    pub store_id: u64,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct StoreMenuParams {
    pub store_id: u64,
    #[schemars(description = "Filter products by name and include full options")]
    pub keyword: Option<String>,
    #[schemars(description = "Select one product and include full options")]
    pub product_id: Option<u64>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct MembershipListParams {
    pub page: Option<u32>,
    pub count: Option<u32>,
    pub brand_id: Option<u64>,
    pub store_id: Option<u64>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct MembershipDetailParams {
    #[schemars(description = "Membership group ID (0 for Nidin platform card)")]
    pub membership_group_id: u64,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct PointListParams {
    pub page: Option<u32>,
    pub count: Option<u32>,
    pub brand_id: Option<u64>,
    pub store_id: Option<u64>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct PointHistoryParams {
    pub point_id: u64,
    pub page: Option<u32>,
    pub count: Option<u32>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct CouponsParams {
    #[schemars(description = "Coupon state: avail, used, transfer, or invalid (default: avail)")]
    pub state: Option<String>,
    pub brand_id: Option<u64>,
    pub page: Option<u32>,
    pub size: Option<u32>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct ClaimCodeParams {
    pub claim_code: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct CartListParams {
    pub page: Option<u32>,
    pub count: Option<u32>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct McpCartProductItem {
    pub product_id: u64,
    #[schemars(description = "Product type: 1 = single item, 3 = combo")]
    pub product_type: u32,
    pub amount: u32,
    #[schemars(
        description = "Required for single items: combine_id from the product's combines; every chosen option_id must be listed in that combine's options"
    )]
    pub combine_id: Option<u64>,
    #[schemars(description = "Always []; put chosen options in adjusts")]
    pub options: Option<Value>,
    #[schemars(description = "[{adjust_id, options: [{option_id, amount}]}]")]
    pub adjusts: Option<Value>,
    #[schemars(
        description = "Combo only: [{block_id, items: [{product_id, type, amount, combine_id, options: [], adjusts}]}]"
    )]
    pub blocks: Option<Value>,
    pub items: Option<Value>,
    pub cup_amount: Option<u32>,
    pub sticker_memo: Option<String>,
    pub remark_memo: Option<String>,
    pub shopper_remark: Option<String>,
}

impl From<McpCartProductItem> for CartProductItem {
    fn from(v: McpCartProductItem) -> Self {
        let default_for = |product_type| (v.product_type == product_type).then(|| json!([]));
        Self {
            product_id: v.product_id,
            product_type: v.product_type,
            amount: v.amount,
            combine_id: v.combine_id,
            options: v.options.or_else(|| default_for(1)),
            adjusts: v.adjusts.or_else(|| default_for(1)),
            blocks: v.blocks,
            items: v.items.or_else(|| default_for(3)),
            cup_amount: v.cup_amount,
            sticker_memo: v.sticker_memo,
            remark_memo: v.remark_memo,
            shopper_remark: v.shopper_remark,
        }
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct CreateCartParams {
    pub brand_id: u64,
    pub store_id: u64,
    pub menu_id: u64,
    pub menu_ver_stamp: u64,
    pub total_money: f64,
    #[schemars(
        description = "1 = pickup, 2 = dine-in, 3 = delivery, 4 = takeout, 21 = table QR ordering"
    )]
    pub delivery_type: u32,
    pub items: Vec<McpCartProductItem>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct AddCartProductParams {
    pub order_id: u64,
    pub store_id: u64,
    pub menu_id: u64,
    pub menu_ver_stamp: u64,
    pub total_money: f64,
    pub items: Vec<McpCartProductItem>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct OrderIdParams {
    pub order_id: u64,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct StartGroupBuyParams {
    pub store_id: u64,
    #[schemars(
        description = "Existing cart to convert into a group buy; omit to start an empty group"
    )]
    pub order_id: Option<u64>,
    #[schemars(description = "1 = pickup, 3 = delivery; used only for an empty group, default 1")]
    pub delivery_type: Option<u32>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct SetGroupBuyStatusParams {
    pub order_id: u64,
    #[schemars(description = "true = members can order, false = closed")]
    pub open: bool,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct CheckPaymentParams {
    pub order_id: u64,
    #[schemars(description = "trade_no returned by nidin_start_payment")]
    pub trade_no: Option<String>,
    #[schemars(
        description = "trade_url returned by nidin_start_payment; required for LINE Pay so an authorized payment gets confirmed"
    )]
    pub trade_url: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct OrderListParams {
    pub page: Option<u32>,
    pub count: Option<u32>,
    #[schemars(
        description = "1 or 2 = awaiting payment, 100 = pending, 110 = accepted, 130 = preparing or completed, 99 = cancelled; default excludes orders awaiting payment"
    )]
    pub statuses: Option<Vec<u32>>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct UpdateOrderInfoParams {
    pub order_id: u64,
    #[schemars(
        description = "Only the fields to change: delivery_type, delivery_reserv_start_time as YYYY-MM-DD HH:mm:ss, trade_type from the store trade_types; delivery also needs delivery_reserv_end_time, address, address_short, address_city_code, address_area_code, delivery_latitude, delivery_longitude, delivery_distance, delivery_duration, distance_service_model"
    )]
    pub payload: Value,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct SubmitOrderParams {
    pub order_id: u64,
    pub name: String,
    pub phone: String,
    #[schemars(description = "basic.total_money from order info, before discounts")]
    pub total_money: f64,
    #[schemars(
        description = "10 = paper, 20 = mobile carrier with invoice_carrier_id, 30 = donation with invoice_npoban; omit only when the store has is_invoice_exception"
    )]
    pub invoice_type: Option<u32>,
    pub invoice_carrier_id: Option<String>,
    pub invoice_npoban: Option<String>,
    pub ein: Option<String>,
    pub shopper_remark: Option<String>,
    pub need_plastic_bag: Option<u8>,
    pub plastic_amount: Option<u32>,
    #[schemars(description = "Set to 21 for table QR orders only")]
    pub delivery_type: Option<u32>,
    #[schemars(description = "Table number for table QR orders")]
    pub table_no: Option<String>,
    pub store_memo: Option<String>,
    #[schemars(description = "Required when invoice_type is 10 and store_mode is 3")]
    pub email: Option<String>,
    #[schemars(description = "Required for delivery orders with a shipping fee")]
    pub shipping_item_id: Option<u64>,
    pub shipping_money: Option<f64>,
    #[schemars(description = "Automatic store discount from order info")]
    pub discount_money: Option<f64>,
    pub discount_list: Option<Value>,
    #[schemars(description = "Allowance from order info")]
    pub allowance_money: Option<f64>,
    pub allowance_list: Option<Value>,
    pub coupon_codes: Option<Value>,
    pub coupon_money: Option<f64>,
    pub point_application: Option<Value>,
    pub point_application_money: Option<f64>,
    pub membership_discount: Option<Value>,
    pub membership_discount_money: Option<f64>,
    pub cup_discount_amount: Option<u32>,
    pub cup_discount_money: Option<f64>,
    #[schemars(description = "[{setting_id, value: 0 or 1}]")]
    pub order_special_item_setting: Option<Value>,
    pub order_custom_option: Option<Value>,
    #[schemars(description = "2 = mobile")]
    pub phone_type: Option<u32>,
    #[schemars(
        description = "service_fee_list from order info, with money set to each numeric fee"
    )]
    pub service_fee_list: Option<Value>,
}

#[tool_router]
impl NidinMcpServer {
    pub fn new() -> anyhow::Result<Self> {
        let client = NidinClient::new()?;
        let session_path = default_session_path();

        if let (Ok(uid), Ok(token)) = (std::env::var("NIDIN_USER_ID"), std::env::var("NIDIN_TOKEN"))
            && let Ok(user_id) = uid.parse::<u64>()
            && !token.is_empty()
        {
            client.set_session(user_id, token);
        } else if let Ok(session) = Session::load_from_file(&session_path) {
            client.load_session(session);
        }

        Ok(Self {
            client,
            session_path,
            tool_router: Self::tool_router(),
        })
    }

    fn persist_session(&self) {
        if let Some(session) = self.client.session() {
            let _ = session.save_to_file(&self.session_path);
        }
    }

    #[tool(description = "Log in to Nidin with phone and password; saves 30-day session to disk")]
    async fn nidin_login(
        &self,
        Parameters(params): Parameters<LoginParams>,
    ) -> Result<CallToolResult, McpError> {
        let resp = self
            .client
            .login_with_phone(params.phone, params.password)
            .await
            .map_err(map_err)?;
        self.persist_session();
        json_result(&json!({
            "user_id": resp.user_id,
            "nickname": resp.nickname,
            "session_saved_to": self.session_path.display().to_string(),
        }))
    }

    #[tool(description = "Log out of Nidin and delete the saved session")]
    async fn nidin_logout(&self) -> Result<CallToolResult, McpError> {
        let result = self.client.logout_web().await;
        if let Err(e) = std::fs::remove_file(&self.session_path)
            && e.kind() != std::io::ErrorKind::NotFound
        {
            return Err(McpError::internal_error(e.to_string(), None));
        }
        json_result(&result.map_err(map_err)?)
    }

    #[tool(description = "Check current Nidin authentication status and user_id")]
    async fn nidin_session_status(&self) -> Result<CallToolResult, McpError> {
        let session = self.client.session();
        json_result(&json!({
            "authenticated": session.is_some(),
            "user_id": session.map(|s| s.user_id),
            "session_path": self.session_path.display().to_string(),
        }))
    }

    #[tool(
        description = "Get logged-in user profile, invoice carriers, and dynamic member barcode"
    )]
    async fn nidin_user_info(&self) -> Result<CallToolResult, McpError> {
        let info = self.client.user_info().await.map_err(map_err)?;
        self.persist_session();
        json_result(&info)
    }

    #[tool(description = "Update logged-in user profile fields")]
    async fn nidin_update_user_info(
        &self,
        Parameters(params): Parameters<UpdateUserInfoParams>,
    ) -> Result<CallToolResult, McpError> {
        let req = UpdateUserInfoRequest {
            name: params.name,
            nickname: params.nickname,
            phone: params.phone,
            sex: params.sex,
            email: params.email,
            birth: params.birth,
            city_code: params.city_code,
            area_code: params.area_code,
            address_short: params.address_short,
        };
        let resp = self.client.update_user_info(&req).await.map_err(map_err)?;
        json_result(&resp)
    }

    #[tool(description = "Get user's favorite stores, favorite addresses, and ordered addresses")]
    async fn nidin_user_favorites(&self) -> Result<CallToolResult, McpError> {
        let stores = self.client.favorite_stores().await.map_err(map_err)?;
        let addresses = self.client.favorite_addresses().await.map_err(map_err)?;
        let ordered = self.client.ordered_addresses().await.map_err(map_err)?;
        json_result(&json!({
            "favorite_stores": stores.list,
            "favorite_addresses": addresses.list,
            "ordered_addresses": ordered.list,
        }))
    }

    #[tool(description = "Geocode a Taiwanese address string into latitude/longitude via Nidin")]
    async fn nidin_geo_address(
        &self,
        Parameters(params): Parameters<GeoAddressParams>,
    ) -> Result<CallToolResult, McpError> {
        let list = self
            .client
            .geo_address_list(&params.address)
            .await
            .map_err(map_err)?;
        json_result(&list)
    }

    #[tool(
        description = "List all cities and districts with city_code, area_code, and coordinates"
    )]
    async fn nidin_city_areas(&self) -> Result<CallToolResult, McpError> {
        let list = self.client.city_area_list().await.map_err(map_err)?;
        json_result(&list)
    }

    #[tool(description = "Search Nidin brands by keyword and optional coordinates or city/area")]
    async fn nidin_search_brands(
        &self,
        Parameters(params): Parameters<SearchBrandsParams>,
    ) -> Result<CallToolResult, McpError> {
        let mut req = SearchBrandRequest::new(params.keyword);
        if let (Some(lat), Some(lng)) = (params.latitude, params.longitude) {
            req = req.with_location(lat, lng);
        }
        if let Some(city) = params.city_code {
            req = req.with_city_area(city, params.area_code);
        }
        if let Some(session) = self.client.session() {
            req = req.with_shopper_id(session.user_id);
        }
        let brands = self.client.search_brands(&req).await.map_err(map_err)?;
        json_result(&brands)
    }

    #[tool(description = "Get detailed brand information by brand_code")]
    async fn nidin_brand_info(
        &self,
        Parameters(params): Parameters<BrandInfoParams>,
    ) -> Result<CallToolResult, McpError> {
        let info = self
            .client
            .brand_info(&params.brand_code, params.city_code)
            .await
            .map_err(map_err)?;
        json_result(&info)
    }

    #[tool(
        description = "Find nearby stores by coordinates, optional brand_code, and optional distance_km"
    )]
    async fn nidin_find_stores(
        &self,
        Parameters(params): Parameters<FindStoresParams>,
    ) -> Result<CallToolResult, McpError> {
        let page = params.page.unwrap_or(1);
        let count = params.count.unwrap_or(20);
        let resp = if params.distance_km.is_some() || params.address.is_some() {
            let mut q = StorePositionNewQuery::nearby(params.latitude, params.longitude)
                .with_pagination(page, count);
            if let Some(code) = params.brand_code {
                q = q.with_brand_code(code);
            }
            if let Some(km) = params.distance_km {
                q = q.with_distance_km(km);
            }
            if let Some(addr) = params.address {
                q = q.with_address(addr, None);
            }
            self.client
                .stores_by_position_new(&q)
                .await
                .map_err(map_err)?
        } else {
            let mut q = StorePositionQuery::nearby(params.latitude, params.longitude)
                .with_pagination(page, count);
            if let Some(code) = params.brand_code {
                q = q.with_brand_code(code);
            }
            self.client.stores_by_position(&q).await.map_err(map_err)?
        };
        json_result(&resp)
    }

    #[tool(description = "Get full store information by store_id")]
    async fn nidin_store_info(
        &self,
        Parameters(params): Parameters<StoreIdParams>,
    ) -> Result<CallToolResult, McpError> {
        let info = self
            .client
            .store_info(params.store_id)
            .await
            .map_err(map_err)?;
        json_result(&info)
    }

    #[tool(
        description = "Get store menu; without keyword or product_id returns a product summary, otherwise includes combines, adjusts, and combo blocks needed for ordering"
    )]
    async fn nidin_store_menu(
        &self,
        Parameters(params): Parameters<StoreMenuParams>,
    ) -> Result<CallToolResult, McpError> {
        let menu = self
            .client
            .on_shelf_menu(params.store_id)
            .await
            .map_err(map_err)?;
        let kw = params.keyword.as_deref().map(str::to_lowercase);
        let filtered = kw.is_some() || params.product_id.is_some();

        let categories: Vec<Value> = menu
            .categories
            .iter()
            .filter_map(|cat| {
                let products: Vec<Value> = menu
                    .category_products(cat)
                    .into_iter()
                    .filter(|p| {
                        kw.as_ref()
                            .is_none_or(|k| p.name.to_lowercase().contains(k))
                            && params.product_id.is_none_or(|id| p.product_id == id)
                    })
                    .map(|p| {
                        if filtered {
                            product_json(&menu, p)
                        } else {
                            json!({
                                "product_id": p.product_id,
                                "name": p.name,
                                "price": p.price,
                                "type": p.product_type,
                            })
                        }
                    })
                    .collect();

                if products.is_empty() && filtered {
                    return None;
                }
                Some(json!({
                    "category_id": cat.product_id,
                    "name": cat.name,
                    "products": products,
                }))
            })
            .collect();

        json_result(&json!({
            "menu_id": menu.meta.menu_id,
            "version": menu.meta.version,
            "categories": categories,
        }))
    }

    #[tool(description = "Get product images, descriptions, and warnings for a store")]
    async fn nidin_product_details(
        &self,
        Parameters(params): Parameters<StoreIdParams>,
    ) -> Result<CallToolResult, McpError> {
        let images = self
            .client
            .product_images(params.store_id)
            .await
            .map_err(map_err)?;
        let settings = self
            .client
            .product_settings(params.store_id)
            .await
            .map_err(map_err)?;
        json_result(&json!({
            "images": images.product_list,
            "settings": settings.product_list,
        }))
    }

    #[tool(description = "List logged-in user's membership cards")]
    async fn nidin_memberships(
        &self,
        Parameters(params): Parameters<MembershipListParams>,
    ) -> Result<CallToolResult, McpError> {
        let query = MembershipListQuery {
            page: params.page.unwrap_or(1),
            count: params.count.unwrap_or(50),
            brand_id: params.brand_id,
            store_id: params.store_id,
        };
        let resp = self.client.membership_list(&query).await.map_err(map_err)?;
        json_result(&resp)
    }

    #[tool(
        description = "Get details of a membership card including points, coupons, and tier progress"
    )]
    async fn nidin_membership_detail(
        &self,
        Parameters(params): Parameters<MembershipDetailParams>,
    ) -> Result<CallToolResult, McpError> {
        let resp = self
            .client
            .membership_detail(params.membership_group_id)
            .await
            .map_err(map_err)?;
        json_result(&resp)
    }

    #[tool(description = "List logged-in user's point balances across brands")]
    async fn nidin_points(
        &self,
        Parameters(params): Parameters<PointListParams>,
    ) -> Result<CallToolResult, McpError> {
        let query = PointListQuery {
            page: params.page.unwrap_or(1),
            count: params.count.unwrap_or(20),
            brand_id: params.brand_id,
            store_id: params.store_id,
        };
        let resp = self.client.point_list(&query).await.map_err(map_err)?;
        json_result(&resp)
    }

    #[tool(description = "Get point transaction history and upcoming expirations for a point_id")]
    async fn nidin_point_history(
        &self,
        Parameters(params): Parameters<PointHistoryParams>,
    ) -> Result<CallToolResult, McpError> {
        let query = PointHistoryQuery {
            history_type: 0,
            page: params.page.unwrap_or(1),
            count: params.count.unwrap_or(20),
        };
        let history = self
            .client
            .point_history(params.point_id, &query)
            .await
            .map_err(map_err)?;
        let expiration = self
            .client
            .point_expiration(params.point_id)
            .await
            .map_err(map_err)?;
        json_result(&json!({
            "history": history.point,
            "expiration": expiration,
        }))
    }

    #[tool(description = "Get logged-in user's coupon summary and coupon list")]
    async fn nidin_coupons(
        &self,
        Parameters(params): Parameters<CouponsParams>,
    ) -> Result<CallToolResult, McpError> {
        let state = params.state.unwrap_or_else(|| "avail".to_string());
        let summary = self
            .client
            .coupon_summary(Some(&state))
            .await
            .map_err(map_err)?;
        let query = CouponListQuery {
            page: params.page.unwrap_or(1),
            size: params.size.unwrap_or(20),
            state,
            brand_id: params.brand_id,
            ..Default::default()
        };
        let list = self.client.coupon_list(&query).await.map_err(map_err)?;
        json_result(&json!({
            "summary": summary.coupon_summary,
            "coupons": list.coupon_list,
            "meta": list.meta,
        }))
    }

    #[tool(description = "Claim a virtual promo/gift code for coupons or points")]
    async fn nidin_claim_code(
        &self,
        Parameters(params): Parameters<ClaimCodeParams>,
    ) -> Result<CallToolResult, McpError> {
        let resp = self
            .client
            .claim_code(params.claim_code)
            .await
            .map_err(map_err)?;
        json_result(&resp)
    }

    #[tool(description = "List current shopping carts")]
    async fn nidin_cart_list(
        &self,
        Parameters(params): Parameters<CartListParams>,
    ) -> Result<CallToolResult, McpError> {
        let req = CartListRequest {
            page: params.page.unwrap_or(1),
            count: params.count.unwrap_or(20),
            order_way: 99,
        };
        let resp = self.client.cart_list(&req).await.map_err(map_err)?;
        json_result(&resp)
    }

    #[tool(description = "Create a new shopping cart with initial product items; returns order_id")]
    async fn nidin_create_cart(
        &self,
        Parameters(params): Parameters<CreateCartParams>,
    ) -> Result<CallToolResult, McpError> {
        let payload = CartProductPayload {
            items: params.items.into_iter().map(Into::into).collect(),
        };
        let req = CreateCartRequest::new(
            params.brand_id,
            params.store_id,
            params.menu_id,
            params.menu_ver_stamp,
            params.total_money,
            params.delivery_type,
            &payload,
        )
        .map_err(|e| McpError::internal_error(e.to_string(), None))?;
        let resp = self.client.create_cart(&req).await.map_err(map_err)?;
        json_result(&resp)
    }

    #[tool(
        description = "Start a group buy as the leader and get the share link for members; give the link to the user to share"
    )]
    async fn nidin_start_group_buy(
        &self,
        Parameters(params): Parameters<StartGroupBuyParams>,
    ) -> Result<CallToolResult, McpError> {
        let (order_id, share_code) = match params.order_id {
            Some(order_id) => {
                let resp = self
                    .client
                    .convert_to_group_buy(order_id)
                    .await
                    .map_err(map_err)?;
                (order_id, resp.share_code().map(ToString::to_string))
            }
            None => {
                let (store, menu) = tokio::try_join!(
                    self.client.store_info(params.store_id),
                    self.client.menu_version(params.store_id),
                )
                .map_err(map_err)?;
                let brand_id = store
                    .brand_id
                    .ok_or_else(|| McpError::internal_error("store has no brand_id", None))?;
                let req = CreateCartRequest::group_buy(
                    brand_id,
                    params.store_id,
                    menu.menu_id,
                    menu.version.stamp,
                    params.delivery_type.unwrap_or(1),
                );
                let resp = self.client.create_cart(&req).await.map_err(map_err)?;
                (resp.order_id, resp.sharing_code)
            }
        };
        let share_code = share_code.ok_or_else(|| {
            McpError::internal_error(format!("order {order_id} has no share code"), None)
        })?;
        json_result(&json!({
            "order_id": order_id,
            "share_code": share_code,
            "share_url": group_buy_url(params.store_id, &share_code),
        }))
    }

    #[tool(description = "Show what the leader and each member ordered in a group buy")]
    async fn nidin_group_buy_orders(
        &self,
        Parameters(params): Parameters<OrderIdParams>,
    ) -> Result<CallToolResult, McpError> {
        let info = self
            .client
            .order_info(params.order_id)
            .await
            .map_err(map_err)?;
        let basic = &info.order_info["basic"];
        let members: Vec<Value> = info
            .group_buy_follower_order_list
            .iter()
            .flatten()
            .map(|order| member_json(order, &order["product_simple"]))
            .collect();
        json_result(&json!({
            "order_type": basic["order_type"],
            "group_buying_status": basic["group_buying_status"],
            "total_money": basic["total_money"],
            "leader": member_json(basic, &info.order_info["product_simple"]),
            "members": members,
        }))
    }

    #[tool(description = "Open or close a group buy; close it before submitting the group order")]
    async fn nidin_set_group_buy_status(
        &self,
        Parameters(params): Parameters<SetGroupBuyStatusParams>,
    ) -> Result<CallToolResult, McpError> {
        let status = if params.open {
            GroupBuyingStatus::Open
        } else {
            GroupBuyingStatus::Closed
        };
        let resp = self
            .client
            .update_group_buying_status(params.order_id, status)
            .await
            .map_err(map_err)?;
        json_result(&resp)
    }

    #[tool(description = "Add product items to an existing shopping cart (order_id)")]
    async fn nidin_add_cart_product(
        &self,
        Parameters(params): Parameters<AddCartProductParams>,
    ) -> Result<CallToolResult, McpError> {
        let payload = CartProductPayload {
            items: params.items.into_iter().map(Into::into).collect(),
        };
        let req = AddCartProductRequest::new(
            params.store_id,
            params.menu_id,
            params.menu_ver_stamp,
            params.total_money,
            &payload,
        )
        .map_err(|e| McpError::internal_error(e.to_string(), None))?;
        let resp = self
            .client
            .add_cart_product(params.order_id, &req)
            .await
            .map_err(map_err)?;
        json_result(&resp)
    }

    #[tool(description = "Delete a shopping cart by order_id")]
    async fn nidin_delete_cart(
        &self,
        Parameters(params): Parameters<OrderIdParams>,
    ) -> Result<CallToolResult, McpError> {
        let resp = self
            .client
            .delete_cart(params.order_id)
            .await
            .map_err(map_err)?;
        json_result(&resp)
    }

    #[tool(description = "List logged-in user's orders")]
    async fn nidin_order_list(
        &self,
        Parameters(params): Parameters<OrderListParams>,
    ) -> Result<CallToolResult, McpError> {
        let query = OrderListQuery {
            page: params.page.unwrap_or(1),
            count: params.count.unwrap_or(20),
            statuses: params
                .statuses
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| DEFAULT_ORDER_STATUSES.to_vec()),
            ..Default::default()
        };
        let resp = self.client.order_list(&query).await.map_err(map_err)?;
        json_result(&resp)
    }

    #[tool(description = "Get detailed information for a specific order_id")]
    async fn nidin_order_info(
        &self,
        Parameters(params): Parameters<OrderIdParams>,
    ) -> Result<CallToolResult, McpError> {
        let resp = self
            .client
            .order_info(params.order_id)
            .await
            .map_err(map_err)?;
        json_result(&resp)
    }

    #[tool(
        description = "Update checkout info (pickup time, delivery type, payment method) for a cart/order"
    )]
    async fn nidin_update_order_info(
        &self,
        Parameters(params): Parameters<UpdateOrderInfoParams>,
    ) -> Result<CallToolResult, McpError> {
        let resp = self
            .client
            .update_order_info(params.order_id, &params.payload)
            .await
            .map_err(map_err)?;
        json_result(&resp)
    }

    #[tool(
        description = "Submit an order; pay-at-store orders complete immediately, online payment orders need nidin_start_payment afterwards"
    )]
    async fn nidin_submit_order(
        &self,
        Parameters(params): Parameters<SubmitOrderParams>,
    ) -> Result<CallToolResult, McpError> {
        let info = self
            .client
            .order_info(params.order_id)
            .await
            .map_err(map_err)?;
        let basic = &info.order_info["basic"];
        let is_group_head = basic["order_type"].as_u64() == Some(ORDER_TYPE_GROUP_HEAD.into());
        if is_group_head
            && basic["group_buying_status"].as_u64() != Some(GroupBuyingStatus::Closed as u64)
        {
            return Err(McpError::invalid_params(
                "close the group buy with nidin_set_group_buy_status before submitting",
                None,
            ));
        }
        let mut req = SubmitOrderRequest::new(
            params.order_id,
            params.name,
            params.phone,
            params.total_money,
        );
        if is_group_head {
            req.order_type = ORDER_TYPE_GROUP_HEAD;
        }
        req.invoice_type = params.invoice_type;
        req.invoice_carrier_id = params.invoice_carrier_id;
        req.invoice_npoban = params.invoice_npoban;
        req.ein = params.ein;
        req.shopper_remark = params.shopper_remark;
        req.need_plastic_bag = params.need_plastic_bag;
        req.plastic_amount = params.plastic_amount;
        req.delivery_type = params.delivery_type;
        req.table_no = params.table_no;
        req.store_memo = params.store_memo;
        req.service_fee_list = params.service_fee_list;
        req.email = params.email;
        req.shipping_item_id = params.shipping_item_id;
        req.shipping_money = params.shipping_money;
        req.discount_money = params.discount_money;
        req.discount_list = params.discount_list;
        req.allowance_money = params.allowance_money;
        req.allowance_list = params.allowance_list;
        req.coupon_codes = params.coupon_codes;
        req.coupon_money = params.coupon_money;
        req.point_application = params.point_application;
        req.point_application_money = params.point_application_money;
        req.membership_discount = params.membership_discount;
        req.membership_discount_money = params.membership_discount_money;
        req.cup_discount_amount = params.cup_discount_amount;
        req.cup_discount_money = params.cup_discount_money;
        req.order_special_item_setting = params.order_special_item_setting;
        req.order_custom_option = params.order_custom_option;
        req.phone_type = params.phone_type;
        let resp = self.client.submit_order(&req).await.map_err(map_err)?;
        json_result(&resp)
    }

    #[tool(
        description = "Start online payment for a submitted, unpaid order such as LINE Pay (trade_type 707); returns the payment URL and QR code. Show the URL and QR code to the user, who completes the payment personally, then call nidin_check_payment"
    )]
    async fn nidin_start_payment(
        &self,
        Parameters(params): Parameters<OrderIdParams>,
    ) -> Result<CallToolResult, McpError> {
        let info = self
            .client
            .order_info(params.order_id)
            .await
            .map_err(map_err)?;
        let basic = &info.order_info["basic"];
        if basic["payment_status"].as_u64() == Some(PAYMENT_STATUS_PAID) {
            return Err(McpError::invalid_params("order is already paid", None));
        }
        if !basic["trade_type"]
            .as_u64()
            .is_some_and(|t| REDIRECT_TRADE_TYPES.contains(&t))
        {
            return Err(McpError::invalid_params(
                format!("trade_type {} has no payment page", basic["trade_type"]),
                None,
            ));
        }
        let trade = self
            .client
            .start_trade(params.order_id, &StartTradeRequest::redirect())
            .await
            .map_err(map_err)?
            .trade_info
            .ok_or_else(|| McpError::internal_error("missing trade_info", None))?;
        let mut contents = vec![ContentBlock::text(
            json!({
                "order_id": params.order_id,
                "total_money": basic["total_money"],
                "trade_no": trade.trade_no,
                "trade_url": trade.trade_url,
                "is_trade_finished": trade.is_trade_finished,
            })
            .to_string(),
        )];
        if let Some(url) = trade.trade_url.filter(|u| !u.is_empty()) {
            contents.extend(
                qr_contents(&LinePayTrade::from_trade_url(&url).map_or(url, |t| t.app_url()))
                    .map_err(|e| McpError::internal_error(e.to_string(), None))?,
            );
        }
        Ok(CallToolResult::success(contents))
    }

    #[tool(
        description = "Check whether an order has been paid and confirm it once LINE Pay authorizes; pass trade_no and trade_url and poll every few seconds after nidin_start_payment until paid, because an authorized LINE Pay payment is only completed by this call"
    )]
    async fn nidin_check_payment(
        &self,
        Parameters(params): Parameters<CheckPaymentParams>,
    ) -> Result<CallToolResult, McpError> {
        let line_pay = match params
            .trade_url
            .as_deref()
            .and_then(LinePayTrade::from_trade_url)
        {
            Some(trade) => confirm_line_pay(&trade)
                .await
                .unwrap_or_else(|e| json!({ "error": e.to_string() })),
            None => Value::Null,
        };
        let trade = match &params.trade_no {
            Some(trade_no) => match self.client.check_trade(params.order_id, trade_no).await {
                Ok(resp) => json!({ "trade_status": resp.trade_status }),
                Err(e) => json!({ "error": e.to_string() }),
            },
            None => Value::Null,
        };
        let info = self
            .client
            .order_info(params.order_id)
            .await
            .map_err(map_err)?;
        let basic = &info.order_info["basic"];
        json_result(&json!({
            "paid": basic["payment_status"].as_u64() == Some(PAYMENT_STATUS_PAID),
            "payment_status": basic["payment_status"],
            "order_status": basic["status"],
            "status_msg": basic["status_msg"],
            "expires_in_secs": basic["online_pay_exp_secs"],
            "trade": trade,
            "line_pay": line_pay,
        }))
    }

    #[tool(description = "Void the pending online payment of an unpaid order with status 1 or 2")]
    async fn nidin_void_payment(
        &self,
        Parameters(params): Parameters<OrderIdParams>,
    ) -> Result<CallToolResult, McpError> {
        let resp = self
            .client
            .void_trade(params.order_id)
            .await
            .map_err(map_err)?;
        json_result(&resp)
    }

    #[tool(
        description = "Cancel a submitted order; use nidin_void_payment while it is awaiting payment"
    )]
    async fn nidin_cancel_order(
        &self,
        Parameters(params): Parameters<OrderIdParams>,
    ) -> Result<CallToolResult, McpError> {
        let resp = self
            .client
            .cancel_order(params.order_id)
            .await
            .map_err(map_err)?;
        json_result(&resp)
    }
}

#[tool_handler(router = self.tool_router)]
impl ServerHandler for NidinMcpServer {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new("nidin-mcp", env!("CARGO_PKG_VERSION")))
            .with_instructions(
                "MCP server for Nidin (order.nidin.shop). Use nidin_login once to persist a 30-day session, then search brands/stores, inspect menus, view memberships/points/coupons, and manage carts/orders.",
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn qr_contents_returns_text_and_png() {
        let url = format!("https://example.com/pay?token={}", "a".repeat(300));
        let value = serde_json::to_value(qr_contents(&url).unwrap()).unwrap();
        assert!(value[0]["text"].as_str().unwrap().lines().count() > 20);
        assert_eq!(value[1]["mimeType"], "image/png");
        let png = BASE64_STANDARD
            .decode(value[1]["data"].as_str().unwrap())
            .unwrap();
        assert!(png.starts_with(b"\x89PNG"));
    }
}
