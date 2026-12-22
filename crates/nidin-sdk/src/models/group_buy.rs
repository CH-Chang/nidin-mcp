use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum GroupBuyingStatus {
    Open = 10,
    Closed = 20,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GroupBuyBriefResponse {
    #[serde(default)]
    pub group_buy_brief: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GroupBuyInfoResponse {
    pub group_buy_info: GroupBuyInfo,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GroupBuyInfo {
    #[serde(default)]
    pub role: Option<u8>,
    #[serde(default)]
    pub group_buy_list: Vec<Value>,
}

impl GroupBuyInfoResponse {
    pub fn share_code(&self) -> Option<&str> {
        self.group_buy_info.group_buy_list.first()?["share_code"].as_str()
    }
}

pub fn group_buy_url(store_id: u64, share_code: &str) -> String {
    format!("https://order.nidin.shop/gb/menu/{store_id}/{share_code}")
}
