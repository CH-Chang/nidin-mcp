use std::path::PathBuf;

use nidin_sdk::models::auth::UpdateUserInfoRequest;
use nidin_sdk::models::member::{
    CouponListQuery, MembershipListQuery, PointHistoryQuery, PointListQuery,
};
use nidin_sdk::models::order::{
    AddCartProductRequest, CartListRequest, CartProductItem, CartProductPayload, CreateCartRequest,
    OrderListQuery, SubmitOrderRequest,
};
use nidin_sdk::models::platform::SearchBrandRequest;
use nidin_sdk::models::store::{StorePositionNewQuery, StorePositionQuery};
use nidin_sdk::{NidinClient, NidinError, Session};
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
    #[schemars(description = "Optional keyword to filter products by name")]
    pub keyword: Option<String>,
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
    pub combine_id: Option<u64>,
    pub options: Option<Value>,
    pub adjusts: Option<Value>,
    pub blocks: Option<Value>,
    pub items: Option<Value>,
    pub cup_amount: Option<u32>,
    pub sticker_memo: Option<String>,
    pub remark_memo: Option<String>,
    pub shopper_remark: Option<String>,
}

impl From<McpCartProductItem> for CartProductItem {
    fn from(v: McpCartProductItem) -> Self {
        Self {
            product_id: v.product_id,
            product_type: v.product_type,
            amount: v.amount,
            combine_id: v.combine_id,
            options: v.options,
            adjusts: v.adjusts,
            blocks: v.blocks,
            items: v.items,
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
    #[schemars(description = "Delivery type (e.g. 1=pickup, 3=delivery, 21=dine-in)")]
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
pub struct OrderListParams {
    pub page: Option<u32>,
    pub count: Option<u32>,
    pub statuses: Option<Vec<u32>>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct UpdateOrderInfoParams {
    pub order_id: u64,
    #[schemars(description = "JSON object matching PUT /order/{order_id}/infoCouponFlow fields")]
    pub payload: Value,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct SubmitOrderParams {
    pub order_id: u64,
    pub name: String,
    pub phone: String,
    pub total_money: f64,
    pub invoice_type: Option<u32>,
    pub invoice_carrier_id: Option<String>,
    pub invoice_npoban: Option<String>,
    pub ein: Option<String>,
    pub shopper_remark: Option<String>,
    pub need_plastic_bag: Option<u8>,
    pub plastic_amount: Option<u32>,
}

#[tool_router]
impl NidinMcpServer {
    pub fn new() -> anyhow::Result<Self> {
        let client = NidinClient::new()?;
        let session_path = default_session_path();

        if let (Ok(uid), Ok(token)) = (
            std::env::var("NIDIN_USER_ID"),
            std::env::var("NIDIN_TOKEN"),
        ) && let Ok(user_id) = uid.parse::<u64>()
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

    #[tool(description = "Check current Nidin authentication status and user_id")]
    async fn nidin_session_status(&self) -> Result<CallToolResult, McpError> {
        let session = self.client.session();
        json_result(&json!({
            "authenticated": session.is_some(),
            "user_id": session.map(|s| s.user_id),
            "session_path": self.session_path.display().to_string(),
        }))
    }

    #[tool(description = "Get logged-in user profile, invoice carriers, and dynamic member barcode")]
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

    #[tool(description = "List all cities and districts with city_code, area_code, and coordinates")]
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

    #[tool(description = "Find nearby stores by coordinates, optional brand_code, and optional distance_km")]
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
            self.client.stores_by_position_new(&q).await.map_err(map_err)?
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
        let info = self.client.store_info(params.store_id).await.map_err(map_err)?;
        json_result(&info)
    }

    #[tool(description = "Get decoded store menu with categories, products, prices, and customization options")]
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
                    })
                    .map(|p| {
                        let adjusts: Vec<Value> = menu
                            .product_adjusts(p)
                            .into_iter()
                            .map(|(adj, opts)| {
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
                            .collect();
                        json!({
                            "product_id": p.product_id,
                            "name": p.name,
                            "price": p.price,
                            "type": p.product_type,
                            "description": p.description,
                            "adjusts": adjusts,
                        })
                    })
                    .collect();

                if products.is_empty() && kw.is_some() {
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

    #[tool(description = "Get details of a membership card including points, coupons, and tier progress")]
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
            count: params.count.unwrap_or(50),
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
            statuses: params.statuses.unwrap_or_default(),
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

    #[tool(description = "Update checkout info (pickup time, delivery type, payment method) for a cart/order")]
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

    #[tool(description = "Submit an order (completes immediately for pay-at-store / cash orders)")]
    async fn nidin_submit_order(
        &self,
        Parameters(params): Parameters<SubmitOrderParams>,
    ) -> Result<CallToolResult, McpError> {
        let mut req = SubmitOrderRequest::new(
            params.order_id,
            params.name,
            params.phone,
            params.total_money,
        );
        req.invoice_type = params.invoice_type;
        req.invoice_carrier_id = params.invoice_carrier_id;
        req.invoice_npoban = params.invoice_npoban;
        req.ein = params.ein;
        req.shopper_remark = params.shopper_remark;
        req.need_plastic_bag = params.need_plastic_bag;
        req.plastic_amount = params.plastic_amount;
        let resp = self.client.submit_order(&req).await.map_err(map_err)?;
        json_result(&resp)
    }

    #[tool(description = "Cancel an order by order_id")]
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
