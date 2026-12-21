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

    pub async fn stores_by_default(
        &self,
        page: u32,
        count: u32,
        brand_code: Option<&str>,
    ) -> Result<StoreListResponse> {
        let mut params = vec![
            ("page", page.to_string()),
            ("count", count.to_string()),
        ];
        if let Some(code) = brand_code {
            params.push(("brand_code", code.to_string()));
        }
        self.get_with_query("/store/listByDefault", &params).await
    }

    pub async fn pinned_stores(&self, brand_code: Option<&str>) -> Result<StoreListResponse> {
        match brand_code {
            Some(code) => {
                self.get_with_query("/store/listByPin", &[("brand_code", code)])
                    .await
            }
            None => self.get("/store/listByPin").await,
        }
    }

    pub async fn store_info(&self, store_id: u64) -> Result<StoreInfo> {
        self.get(&format!("/store/{store_id}/info")).await
    }
}
