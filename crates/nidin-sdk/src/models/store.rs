use serde::{Deserialize, Serialize};

use crate::models::common::{MealTag, deserialize_opt_f64, deserialize_opt_string};

#[derive(Debug, Clone, Default, Serialize)]
pub struct StorePositionQuery {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub longitude: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub latitude: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub brand_code: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_average_star: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meal_tag_ids: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_shipping_fee: Option<u8>,
}

impl StorePositionQuery {
    pub fn nearby(latitude: f64, longitude: f64) -> Self {
        Self {
            latitude: Some(latitude),
            longitude: Some(longitude),
            page: Some(1),
            count: Some(20),
            ..Default::default()
        }
    }

    pub fn with_brand_code(mut self, brand_code: impl Into<String>) -> Self {
        self.brand_code = Some(brand_code.into());
        self
    }

    pub fn with_pagination(mut self, page: u32, count: u32) -> Self {
        self.page = Some(page);
        self.count = Some(count);
        self
    }
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct StorePositionNewQuery {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub brand_code: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub latitude: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub longitude: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub distance_km: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub src_type: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<u32>,
}

impl StorePositionNewQuery {
    pub fn nearby(latitude: f64, longitude: f64) -> Self {
        Self {
            latitude: Some(latitude),
            longitude: Some(longitude),
            page: Some(1),
            count: Some(20),
            ..Default::default()
        }
    }

    pub fn with_address(mut self, address: impl Into<String>, src_type: Option<u32>) -> Self {
        self.address = Some(address.into());
        if self.latitude.is_some() && self.longitude.is_some() {
            self.src_type = src_type.or(Some(3));
        } else {
            self.src_type = src_type;
        }
        self
    }

    pub fn with_brand_code(mut self, brand_code: impl Into<String>) -> Self {
        self.brand_code = Some(brand_code.into());
        self
    }

    pub fn with_distance_km(mut self, distance_km: u32) -> Self {
        self.distance_km = Some(distance_km);
        self
    }

    pub fn with_pagination(mut self, page: u32, count: u32) -> Self {
        self.page = Some(page);
        self.count = Some(count);
        self
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoreListMeta {
    #[serde(default)]
    pub brand_code: Option<String>,
    #[serde(default, deserialize_with = "deserialize_opt_f64")]
    pub latitude: Option<f64>,
    #[serde(default, deserialize_with = "deserialize_opt_f64")]
    pub longitude: Option<f64>,
    #[serde(default)]
    pub page: Option<u32>,
    #[serde(default)]
    pub count: Option<u32>,
    #[serde(default)]
    pub amount: Option<u64>,
    #[serde(default)]
    pub total_amount: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoreListResponse {
    #[serde(default)]
    pub meta: Option<StoreListMeta>,
    #[serde(default)]
    pub list: Vec<StoreSummary>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoreSummary {
    pub id: u64,
    #[serde(default)]
    pub brand_id: Option<u64>,
    #[serde(default)]
    pub brand_code: Option<String>,
    #[serde(default)]
    pub brand_name: Option<String>,
    #[serde(default)]
    pub brand_photo: Option<String>,
    pub name: String,
    #[serde(default)]
    pub name_short: Option<String>,
    #[serde(default)]
    pub image: Option<String>,
    #[serde(default)]
    pub photo: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default, deserialize_with = "deserialize_opt_f64")]
    pub longitude: Option<f64>,
    #[serde(default, deserialize_with = "deserialize_opt_f64")]
    pub latitude: Option<f64>,
    #[serde(default)]
    pub address: Option<String>,
    #[serde(default)]
    pub address_remark: Option<String>,
    #[serde(default)]
    pub tel: Option<String>,
    #[serde(default)]
    pub order_status: Option<u32>,
    #[serde(default)]
    pub rating_average_star: Option<f64>,
    #[serde(default)]
    pub rating_order_count: Option<u64>,
    #[serde(default)]
    pub is_favorite: Option<u8>,
    #[serde(default)]
    pub start_time: Option<String>,
    #[serde(default)]
    pub end_time: Option<String>,
    #[serde(default)]
    pub is_preparing: Option<u8>,
    #[serde(default)]
    pub is_open: Option<u8>,
    #[serde(default)]
    pub is_close: Option<u8>,
    #[serde(default)]
    pub is_off_day: Option<u8>,
    #[serde(default)]
    pub order_start_time: Option<String>,
    #[serde(default)]
    pub order_end_time: Option<String>,
    #[serde(default)]
    pub store_allow_order: Option<u8>,
    #[serde(default)]
    pub distance: Option<f64>,
    #[serde(default)]
    pub meal_tag_info: Vec<MealTag>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoreInfo {
    pub id: u64,
    #[serde(default, deserialize_with = "deserialize_opt_string")]
    pub store_key: Option<String>,
    #[serde(default)]
    pub brand_id: Option<u64>,
    #[serde(default)]
    pub brand_code: Option<String>,
    #[serde(default)]
    pub brand_name: Option<String>,
    #[serde(default)]
    pub brand_name_short: Option<String>,
    #[serde(default)]
    pub brand_logo: Option<String>,
    #[serde(default)]
    pub brand_photo: Option<String>,
    pub name: String,
    #[serde(default)]
    pub name_short: Option<String>,
    #[serde(default)]
    pub image: Option<String>,
    #[serde(default)]
    pub bg_image: Option<String>,
    #[serde(default)]
    pub photo: Option<String>,
    #[serde(default)]
    pub store_description: Option<String>,
    #[serde(default)]
    pub comment: Option<String>,
    #[serde(default, deserialize_with = "deserialize_opt_f64")]
    pub longitude: Option<f64>,
    #[serde(default, deserialize_with = "deserialize_opt_f64")]
    pub latitude: Option<f64>,
    #[serde(default)]
    pub city_code: Option<u32>,
    #[serde(default)]
    pub area_code: Option<u32>,
    #[serde(default)]
    pub address: Option<String>,
    #[serde(default)]
    pub address_remark: Option<String>,
    #[serde(default)]
    pub tel: Option<String>,
    #[serde(default)]
    pub order_status: Option<u32>,
    #[serde(default)]
    pub order_status_reason: Option<String>,
    #[serde(default)]
    pub is_open: Option<u8>,
    #[serde(default)]
    pub is_close: Option<u8>,
    #[serde(default)]
    pub is_preparing: Option<u8>,
    #[serde(default)]
    pub is_off_day: Option<u8>,
    #[serde(default)]
    pub is_favorite: Option<u8>,
    #[serde(default)]
    pub store_allow_order: Option<u8>,
    #[serde(default)]
    pub rating_average_star: Option<f64>,
    #[serde(default)]
    pub rating_order_count: Option<u64>,
    #[serde(default)]
    pub start_time: Option<String>,
    #[serde(default)]
    pub end_time: Option<String>,
    #[serde(default)]
    pub order_start_time: Option<String>,
    #[serde(default)]
    pub order_end_time: Option<String>,
    #[serde(default)]
    pub max_delivery_distance_m: Option<u64>,
    #[serde(default)]
    pub has_shipping_fee: Option<u8>,
    #[serde(default)]
    pub shipping_description: Option<String>,
    #[serde(default)]
    pub delivery_info: Vec<serde_json::Value>,
    #[serde(default)]
    pub delivery_time_info: serde_json::Value,
    #[serde(default)]
    pub trade_types: serde_json::Value,
    #[serde(default)]
    pub trade_categories: serde_json::Value,
    #[serde(default)]
    pub shipping_fee_info: serde_json::Value,
    #[serde(default)]
    pub store_special_item_setting: serde_json::Value,
    #[serde(default)]
    pub store_mode: serde_json::Value,
    #[serde(default)]
    pub is_invoice_exception: serde_json::Value,
    #[serde(default)]
    pub has_invoice_paper: serde_json::Value,
    #[serde(default)]
    pub has_invoice_carrier: serde_json::Value,
    #[serde(default)]
    pub has_invoice_npoban: serde_json::Value,
    #[serde(default)]
    pub distance_service_model: serde_json::Value,
    #[serde(default)]
    pub meal_tag_info: Vec<MealTag>,
}
