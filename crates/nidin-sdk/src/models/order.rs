use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::models::common::deserialize_opt_string;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CartAmountResponse {
    #[serde(default)]
    pub amount: u64,
    #[serde(default)]
    pub voucher_amount: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct CartListRequest {
    pub page: u32,
    pub count: u32,
    pub order_way: u32,
}

impl Default for CartListRequest {
    fn default() -> Self {
        Self {
            page: 1,
            count: 20,
            order_way: 99,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CartListResponse {
    #[serde(default)]
    pub carts: Vec<Value>,
    #[serde(default)]
    pub total: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CartProductPayload {
    pub items: Vec<CartProductItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CartProductItem {
    pub product_id: u64,
    #[serde(rename = "type")]
    pub product_type: u32,
    pub amount: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub combine_id: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub options: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub adjusts: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub blocks: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub items: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cup_amount: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sticker_memo: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remark_memo: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shopper_remark: Option<String>,
}

impl CartProductItem {
    pub fn single(product_id: u64, combine_id: u64, amount: u32) -> Self {
        Self {
            product_id,
            product_type: 1,
            amount,
            combine_id: Some(combine_id),
            options: Some(Value::Array(Vec::new())),
            adjusts: Some(Value::Array(Vec::new())),
            blocks: None,
            items: None,
            cup_amount: None,
            sticker_memo: None,
            remark_memo: None,
            shopper_remark: None,
        }
    }

    pub fn combo(product_id: u64, amount: u32, blocks: Value) -> Self {
        Self {
            product_id,
            product_type: 3,
            amount,
            combine_id: None,
            options: None,
            adjusts: None,
            blocks: Some(blocks),
            items: Some(Value::Array(Vec::new())),
            cup_amount: None,
            sticker_memo: None,
            remark_memo: None,
            shopper_remark: None,
        }
    }
}

pub const ORDER_TYPE_GROUP_HEAD: u32 = 2;

#[derive(Debug, Clone, Serialize)]
pub struct CreateCartRequest {
    pub order_type: u32,
    pub is_empty: u8,
    pub brand_id: u64,
    pub store_id: u64,
    pub menu_id: u64,
    pub menu_ver_stamp: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_money: Option<f64>,
    pub delivery_type: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub products: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_recommended_product: Option<u8>,
}

impl CreateCartRequest {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        brand_id: u64,
        store_id: u64,
        menu_id: u64,
        menu_ver_stamp: u64,
        total_money: f64,
        delivery_type: u32,
        products: &CartProductPayload,
    ) -> serde_json::Result<Self> {
        Ok(Self {
            order_type: 1,
            is_empty: 0,
            brand_id,
            store_id,
            menu_id,
            menu_ver_stamp,
            total_money: Some(total_money),
            delivery_type,
            products: Some(serde_json::to_string(products)?),
            is_recommended_product: None,
        })
    }

    pub fn group_buy(
        brand_id: u64,
        store_id: u64,
        menu_id: u64,
        menu_ver_stamp: u64,
        delivery_type: u32,
    ) -> Self {
        Self {
            order_type: ORDER_TYPE_GROUP_HEAD,
            is_empty: 1,
            brand_id,
            store_id,
            menu_id,
            menu_ver_stamp,
            total_money: None,
            delivery_type,
            products: None,
            is_recommended_product: None,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct AddCartProductRequest {
    pub store_id: u64,
    pub menu_id: u64,
    pub menu_ver_stamp: u64,
    pub total_money: f64,
    pub products: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_recommended_product: Option<u8>,
}

impl AddCartProductRequest {
    pub fn new(
        store_id: u64,
        menu_id: u64,
        menu_ver_stamp: u64,
        total_money: f64,
        products: &CartProductPayload,
    ) -> serde_json::Result<Self> {
        Ok(Self {
            store_id,
            menu_id,
            menu_ver_stamp,
            total_money,
            products: serde_json::to_string(products)?,
            is_recommended_product: None,
        })
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct UpdateCartProductRequest {
    pub store_id: u64,
    pub menu_id: u64,
    pub menu_ver_stamp: u64,
    pub total_money: f64,
    pub product: String,
}

impl UpdateCartProductRequest {
    pub fn new(
        store_id: u64,
        menu_id: u64,
        menu_ver_stamp: u64,
        total_money: f64,
        product: &CartProductItem,
    ) -> serde_json::Result<Self> {
        Ok(Self {
            store_id,
            menu_id,
            menu_ver_stamp,
            total_money,
            product: serde_json::to_string(product)?,
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateCartResponse {
    pub order_id: u64,
    #[serde(default)]
    pub order_sn: Value,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sharing_code: Option<String>,
}

pub const DEFAULT_ORDER_STATUSES: [u32; 12] =
    [100, 110, 99, 120, 121, 122, 130, 140, 31, 35, 39, 38];

#[derive(Debug, Clone)]
pub struct OrderListQuery {
    pub page: u32,
    pub count: u32,
    pub statuses: Vec<u32>,
    pub special_status: Option<u32>,
    pub order_way: Option<u32>,
    pub is_need_pay: Option<u8>,
    pub integrate_order_view: Option<String>,
}

impl Default for OrderListQuery {
    fn default() -> Self {
        Self {
            page: 1,
            count: 20,
            statuses: DEFAULT_ORDER_STATUSES.to_vec(),
            special_status: None,
            order_way: None,
            is_need_pay: None,
            integrate_order_view: None,
        }
    }
}

impl OrderListQuery {
    pub fn new(page: u32, count: u32) -> Self {
        Self {
            page,
            count,
            ..Default::default()
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderListResponse {
    #[serde(default)]
    pub order_list: Vec<Value>,
    #[serde(default)]
    pub meta: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderInfoResponse {
    #[serde(default)]
    pub order_info: Value,
    #[serde(default)]
    pub group_buy_head_order_info: Value,
    #[serde(default)]
    pub group_buy_follower_order_list: Option<Vec<Value>>,
}

#[derive(Debug, Clone, Serialize)]
pub struct SubmitOrderRequest {
    pub order_id: u64,
    pub order_type: u32,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone: Option<String>,
    pub total_money: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub invoice_type: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub invoice_carrier_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub invoice_npoban: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ein: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shopper_remark: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub need_plastic_bag: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub plastic_amount: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shipping_item_id: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shipping_money: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub coupon_codes: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub coupon_money: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub point_application: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub point_application_money: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub membership_discount: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub membership_discount_money: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discount_money: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discount_list: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allowance_money: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allowance_list: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cup_discount_amount: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cup_discount_money: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_custom_option: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member_remark: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contact_method_remark: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub src_vendor_code: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_type: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_special_item_setting: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delivery_type: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub table_no: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub store_memo: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub service_fee_list: Option<Value>,
}

impl SubmitOrderRequest {
    pub fn new(
        order_id: u64,
        name: impl Into<String>,
        phone: impl Into<String>,
        total_money: f64,
    ) -> Self {
        Self {
            order_id,
            order_type: 1,
            name: name.into(),
            phone: Some(phone.into()),
            total_money,
            invoice_type: None,
            invoice_carrier_id: None,
            invoice_npoban: None,
            ein: None,
            email: None,
            shopper_remark: None,
            need_plastic_bag: None,
            plastic_amount: None,
            shipping_item_id: None,
            shipping_money: None,
            coupon_codes: None,
            coupon_money: None,
            point_application: None,
            point_application_money: None,
            membership_discount: None,
            membership_discount_money: None,
            discount_money: None,
            discount_list: None,
            allowance_money: None,
            allowance_list: None,
            cup_discount_amount: None,
            cup_discount_money: None,
            order_custom_option: None,
            member_remark: None,
            contact_method_remark: None,
            src_vendor_code: None,
            phone_type: None,
            order_special_item_setting: None,
            delivery_type: None,
            table_no: None,
            store_memo: None,
            service_fee_list: None,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct StartTradeRequest {
    pub layout: u8,
    pub custom_info: StartTradeCustomInfo,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_id: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pay_phone: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fetdpay_id: Option<u64>,
}

impl StartTradeRequest {
    pub fn redirect() -> Self {
        Self {
            layout: 1,
            custom_info: StartTradeCustomInfo {
                pay_name: Some(String::new()),
                pay_phone: Some(String::new()),
                ..Default::default()
            },
            card_id: None,
            pay_phone: None,
            fetdpay_id: None,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct StartTradeCustomInfo {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prime: Option<String>,
    pub remember: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pay_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pay_phone: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StartTradeResponse {
    #[serde(default)]
    pub trade_info: Option<TradeInfo>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradeInfo {
    #[serde(default)]
    pub trade_url: Option<String>,
    #[serde(default)]
    pub trade_confirm_url: Option<String>,
    #[serde(default, deserialize_with = "deserialize_opt_string")]
    pub trade_no: Option<String>,
    #[serde(default)]
    pub is_trade_finished: Option<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CheckTradeResponse {
    #[serde(default)]
    pub trade_status: Option<i64>,
}
