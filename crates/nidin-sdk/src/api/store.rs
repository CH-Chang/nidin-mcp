use crate::client::NidinClient;
use crate::error::Result;
use crate::models::store::{
    StoreInfo, StoreListResponse, StorePositionNewQuery, StorePositionQuery,
};

impl NidinClient {
    pub async fn stores_by_position(
        &self,
        query: &StorePositionQuery,
    ) -> Result<StoreListResponse> {
        self.get_with_query("/store/listByPosition", query).await
    }

    pub async fn stores_by_position_new(
        &self,
        query: &StorePositionNewQuery,
    ) -> Result<StoreListResponse> {
        self.get_with_query("/store/listByPositionNew", query).await
    }

    pub async fn stores_by_default(&self, page: u32, count: u32) -> Result<StoreListResponse> {
        self.get_with_query("/store/listByDefault", &[("page", page), ("count", count)])
            .await
    }

    pub async fn pinned_stores(&self) -> Result<StoreListResponse> {
        self.get("/store/listByPin").await
    }

    pub async fn store_info(&self, store_id: u64) -> Result<StoreInfo> {
        self.get(&format!("/store/{store_id}/info")).await
    }
}
