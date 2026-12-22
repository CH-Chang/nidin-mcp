use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Serialize)]
pub struct MembershipListQuery {
    pub page: u32,
    pub count: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub brand_id: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub store_id: Option<u64>,
}

impl Default for MembershipListQuery {
    fn default() -> Self {
        Self {
            page: 1,
            count: 50,
            brand_id: None,
            store_id: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MembershipCardSummary {
    pub membership_group_id: u64,
    #[serde(default)]
    pub brand_id: Option<u64>,
    #[serde(default)]
    pub brand_name: Option<String>,
    #[serde(default)]
    pub store_id: Option<u64>,
    #[serde(default)]
    pub store_name: Option<String>,
    #[serde(default)]
    pub membership_name: Option<String>,
    #[serde(default)]
    pub membership_card_img_location: Option<String>,
    #[serde(default)]
    pub usage_type: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MembershipListResponse {
    #[serde(default)]
    pub list: Vec<MembershipCardSummary>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MembershipDetailResponse {
    #[serde(default)]
    pub user: Value,
    #[serde(default)]
    pub point: Value,
    #[serde(default)]
    pub coupon: Value,
    #[serde(default)]
    pub voucher: Value,
    #[serde(default)]
    pub next: Value,
    #[serde(default)]
    pub extend: Value,
    #[serde(default)]
    pub group: Value,
}

#[derive(Debug, Clone, Serialize)]
pub struct MembershipScoreQuery {
    pub page: u32,
    pub size: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_time: Option<String>,
}

impl Default for MembershipScoreQuery {
    fn default() -> Self {
        Self {
            page: 1,
            size: 20,
            start_time: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MembershipScoreListResponse {
    #[serde(default)]
    pub list: Vec<Value>,
    #[serde(default)]
    pub meta: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MembershipBrandListResponse {
    #[serde(default)]
    pub list: Vec<Value>,
    #[serde(default)]
    pub nidin_membership_group_id: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MembershipGroupDetailResponse {
    #[serde(default)]
    pub info: Value,
    #[serde(default)]
    pub membership_level: Vec<Value>,
}

#[derive(Debug, Clone, Serialize)]
pub struct PointListQuery {
    pub page: u32,
    pub count: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub brand_id: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub store_id: Option<u64>,
}

impl Default for PointListQuery {
    fn default() -> Self {
        Self {
            page: 1,
            count: 20,
            brand_id: None,
            store_id: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PointSummary {
    pub point_id: u64,
    #[serde(default)]
    pub brand_id: Option<u64>,
    #[serde(default)]
    pub store_id: Option<u64>,
    #[serde(default)]
    pub amount: f64,
    #[serde(default)]
    pub is_visible: Option<u8>,
    #[serde(default)]
    pub is_transferable: Option<u8>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PointListResponse {
    #[serde(default)]
    pub list: Vec<PointSummary>,
}

#[derive(Debug, Clone, Serialize)]
pub struct PointHistoryQuery {
    #[serde(rename = "type")]
    pub history_type: u32,
    pub page: u32,
    pub count: u32,
}

impl Default for PointHistoryQuery {
    fn default() -> Self {
        Self {
            history_type: 0,
            page: 1,
            count: 20,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PointHistoryResponse {
    #[serde(default)]
    pub point: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PointExpirationItem {
    #[serde(default)]
    pub amount: f64,
    #[serde(default)]
    pub is_permanent: Option<u8>,
    #[serde(default)]
    pub expire_time: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PointExpirationResponse {
    #[serde(default)]
    pub total: f64,
    #[serde(default)]
    pub monthly_total: f64,
    #[serde(default)]
    pub expiring_in_30_days: f64,
    #[serde(default)]
    pub list: Vec<PointExpirationItem>,
}

#[derive(Debug, Clone, Serialize)]
pub struct TransferPointsRequest {
    pub amount: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_no: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CouponSummaryResponse {
    #[serde(default)]
    pub coupon_summary: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VoucherSummaryResponse {
    #[serde(default)]
    pub voucher_summary: Value,
}

#[derive(Debug, Clone, Serialize)]
pub struct CouponListQuery {
    pub page: u32,
    pub size: u32,
    pub state: String,
    pub version: u32,
    pub is_transfer: u8,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub brand_id: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_id: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub usage_channel: Option<u32>,
}

impl Default for CouponListQuery {
    fn default() -> Self {
        Self {
            page: 1,
            size: 20,
            state: "avail".to_string(),
            version: 2,
            is_transfer: 0,
            brand_id: None,
            order_id: None,
            usage_channel: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CouponListResponse {
    #[serde(default)]
    pub coupon_list: Vec<Value>,
    #[serde(default)]
    pub meta: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VoucherListResponse {
    #[serde(default)]
    pub voucher_list: Vec<Value>,
    #[serde(default)]
    pub order_list: Vec<Value>,
    #[serde(default)]
    pub meta: Value,
}

#[derive(Debug, Clone, Serialize)]
pub struct ClaimCodeRequest {
    pub claim_code: String,
}
