use serde::{Deserialize, Serialize};

use crate::models::common::{MealTag, deserialize_opt_f64};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrandsResponse {
    #[serde(default)]
    pub brands: Vec<BrandSummary>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrandSummary {
    pub id: u64,
    pub brand_code: String,
    pub name: String,
    #[serde(default)]
    pub name_short: Option<String>,
    #[serde(default)]
    pub image: Option<String>,
    #[serde(default)]
    pub logo: Option<String>,
    #[serde(default)]
    pub photo: Option<String>,
    #[serde(default)]
    pub slogan: Option<String>,
    #[serde(default)]
    pub is_open: Option<u8>,
    #[serde(default)]
    pub rating_average_star: Option<f64>,
    #[serde(default)]
    pub rating_order_count: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrandInfo {
    pub id: u64,
    pub brand_code: String,
    pub name: String,
    #[serde(default)]
    pub name_short: Option<String>,
    #[serde(default)]
    pub slogan: Option<String>,
    #[serde(default)]
    pub brand_desc: Option<String>,
    #[serde(default)]
    pub introduction: Option<String>,
    #[serde(default)]
    pub main_color_code: Option<String>,
    #[serde(default)]
    pub sub_color_code: Option<String>,
    #[serde(default)]
    pub image: Option<String>,
    #[serde(default)]
    pub logo: Option<String>,
    #[serde(default)]
    pub photo: Option<String>,
    #[serde(default)]
    pub is_open: Option<u8>,
    #[serde(default)]
    pub rating_average_star: Option<f64>,
    #[serde(default)]
    pub rating_order_count: Option<u64>,
    #[serde(default)]
    pub meal_tag_info: Vec<MealTag>,
    #[serde(default)]
    pub websites: Vec<BrandWebsite>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrandWebsite {
    #[serde(rename = "type", default)]
    pub website_type: Option<u32>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CityAreaListResponse {
    #[serde(default)]
    pub list: Vec<CityInfo>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CityInfo {
    pub city_code: u32,
    pub name: String,
    #[serde(default, deserialize_with = "deserialize_opt_f64")]
    pub latitude: Option<f64>,
    #[serde(default, deserialize_with = "deserialize_opt_f64")]
    pub longitude: Option<f64>,
    #[serde(default)]
    pub area_list: Vec<AreaInfo>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AreaInfo {
    pub area_code: u32,
    pub name: String,
    #[serde(default, deserialize_with = "deserialize_opt_f64")]
    pub latitude: Option<f64>,
    #[serde(default, deserialize_with = "deserialize_opt_f64")]
    pub longitude: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BannerListResponse {
    #[serde(default)]
    pub banner: Vec<BannerItem>,
    #[serde(default)]
    pub banner_b: Vec<BannerItem>,
    #[serde(default)]
    pub banner_c: Vec<BannerItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BannerItem {
    pub id: u64,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub url: Option<String>,
    #[serde(default)]
    pub image: Option<String>,
    #[serde(default)]
    pub image_web: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct SearchBrandRequest {
    pub area_code: Option<u32>,
    pub city_code: Option<u32>,
    pub latitude: f64,
    pub longitude: f64,
    pub shopper_id: u64,
    pub keyword: String,
    pub src_type: u32,
}

impl SearchBrandRequest {
    pub fn new(keyword: impl Into<String>) -> Self {
        Self {
            keyword: keyword.into(),
            src_type: 1,
            ..Default::default()
        }
    }

    pub fn with_location(mut self, latitude: f64, longitude: f64) -> Self {
        self.latitude = latitude;
        self.longitude = longitude;
        self
    }

    pub fn with_city_area(mut self, city_code: u32, area_code: Option<u32>) -> Self {
        self.city_code = Some(city_code);
        self.area_code = area_code;
        self
    }

    pub fn with_shopper_id(mut self, shopper_id: u64) -> Self {
        self.shopper_id = shopper_id;
        self
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeoAddressListResponse {
    #[serde(default)]
    pub list: Vec<GeoAddress>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeoAddress {
    pub id: u64,
    #[serde(default)]
    pub src_type: Option<u32>,
    pub address: String,
    #[serde(default, deserialize_with = "deserialize_opt_f64")]
    pub longitude: Option<f64>,
    #[serde(default, deserialize_with = "deserialize_opt_f64")]
    pub latitude: Option<f64>,
    #[serde(default)]
    pub is_expired: Option<u8>,
}

#[derive(Debug, Clone, Serialize)]
pub struct CheckAddressDistanceRequest {
    pub src_address: String,
    pub dest_address: String,
    pub distance_service_model: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchBrandResponse {
    #[serde(default)]
    pub brand: SearchBrandBucket,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SearchBrandBucket {
    #[serde(default)]
    pub list: Vec<BrandSummary>,
}
