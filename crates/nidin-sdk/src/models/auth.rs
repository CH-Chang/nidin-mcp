use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize)]
pub struct LoginWebRequest {
    #[serde(rename = "type")]
    pub login_type: u32,
    pub account: String,
    pub password: String,
    pub device_id: String,
    pub identity: String,
}

fn random_device_id() -> String {
    let suffix: String = std::iter::repeat_with(fastrand::alphanumeric)
        .take(14)
        .collect();
    format!("NIDINShopperWeb_{suffix}")
}

impl LoginWebRequest {
    pub fn phone_password(account: impl Into<String>, password: impl Into<String>) -> Self {
        Self {
            login_type: 1,
            account: account.into(),
            password: password.into(),
            device_id: random_device_id(),
            identity: "nidinphone".to_string(),
        }
    }

    pub fn with_device_id(mut self, device_id: impl Into<String>) -> Self {
        self.device_id = device_id.into();
        self
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginWebResponse {
    pub user_id: u64,
    #[serde(default)]
    pub merchant_user_link_id: u64,
    #[serde(default)]
    pub nickname: Option<String>,
    #[serde(default)]
    pub email: Option<String>,
    #[serde(default)]
    pub mugshot_url: Option<String>,
    #[serde(default)]
    pub account_need_verify: u8,
    #[serde(default)]
    pub phone_need_verify: u8,
    #[serde(default)]
    pub is_profile_completed: u8,
    #[serde(default)]
    pub is_new_user: u8,
    #[serde(default)]
    pub need_change_password: u8,
    pub token: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserInfo {
    pub user_id: u64,
    #[serde(default)]
    pub user_no: Option<String>,
    #[serde(default)]
    pub dynamic_user_no: Option<String>,
    #[serde(default)]
    pub dynamic_user_no_expire_time: Option<String>,
    #[serde(default)]
    pub is_guest: u8,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub nickname: Option<String>,
    #[serde(default)]
    pub phone: Option<String>,
    #[serde(default)]
    pub email: Option<String>,
    #[serde(default)]
    pub birth: Option<String>,
    #[serde(default)]
    pub sex: Option<u8>,
    #[serde(default)]
    pub city_code: Option<u32>,
    #[serde(default)]
    pub area_code: Option<u32>,
    #[serde(default)]
    pub address_short: Option<String>,
    #[serde(default)]
    pub mugshot_url: Option<String>,
    #[serde(default)]
    pub account_type: Option<u32>,
    #[serde(default)]
    pub account_need_verify: Option<u8>,
    #[serde(default)]
    pub phone_need_verify: Option<u8>,
    #[serde(default)]
    pub is_profile_completed: Option<u8>,
    #[serde(default)]
    pub is_mandatory_profile_completed: Option<u8>,
    #[serde(default)]
    pub has_binding_notify: Option<u8>,
    #[serde(default)]
    pub is_phone_mismatch: Option<u8>,
    #[serde(default)]
    pub is_account_occupied: Option<u8>,
    #[serde(default)]
    pub carrier_list: Vec<InvoiceCarrier>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct UpdateUserInfoRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nickname: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sex: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub birth: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub city_code: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub area_code: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address_short: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ReplaceTokenResponse {
    #[serde(default)]
    pub token: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CarrierListResponse {
    #[serde(default)]
    pub list: Vec<InvoiceCarrier>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UnreadTotalResponse {
    #[serde(default)]
    pub total: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InvoiceCarrier {
    pub id: u64,
    pub carrier_id: String,
    #[serde(default)]
    pub create_type: u8,
    #[serde(default)]
    pub is_default: u8,
    #[serde(default)]
    pub is_valid: u8,
    #[serde(default)]
    pub expire_date: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FavoriteStoreListResponse {
    #[serde(default)]
    pub list: Vec<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AddressListResponse {
    #[serde(default)]
    pub list: Vec<serde_json::Value>,
}
