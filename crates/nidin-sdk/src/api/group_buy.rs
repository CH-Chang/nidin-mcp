use serde_json::{Value, json};

use crate::client::NidinClient;
use crate::error::Result;
use crate::models::group_buy::{GroupBuyBriefResponse, GroupBuyInfoResponse, GroupBuyingStatus};

impl NidinClient {
    pub async fn convert_to_group_buy(&self, order_id: u64) -> Result<GroupBuyInfoResponse> {
        let _ = self.require_session()?;
        self.post_empty(&format!("/carts/{order_id}/toGroupBuy"))
            .await
    }

    pub async fn group_buy_brief(&self, share_code: &str) -> Result<GroupBuyBriefResponse> {
        self.get(&format!("/groupBuy/{share_code}/brief")).await
    }

    pub async fn group_buy_info(&self, share_code: &str) -> Result<GroupBuyInfoResponse> {
        let _ = self.require_session()?;
        self.get(&format!("/groupBuy/{share_code}/info")).await
    }

    pub async fn update_group_buying_status(
        &self,
        order_id: u64,
        status: GroupBuyingStatus,
    ) -> Result<Value> {
        let _ = self.require_session()?;
        self.put_json(
            &format!("/order/{order_id}/groupBuyingStatus"),
            &json!({ "group_buying_status": status as u8 }),
        )
        .await
    }
}
