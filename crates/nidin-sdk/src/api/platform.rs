use serde_json::Value;

use crate::client::NidinClient;
use crate::error::Result;
use crate::models::platform::{
    BannerListResponse, BrandInfo, BrandSummary, BrandsResponse, CheckAddressDistanceRequest,
    CityAreaListResponse, CityInfo, GeoAddress, GeoAddressListResponse, SearchBrandRequest,
    SearchBrandResponse,
};

impl NidinClient {
    pub async fn brands(&self) -> Result<Vec<BrandSummary>> {
        let resp: BrandsResponse = self.get("/brands").await?;
        Ok(resp.brands)
    }

    pub async fn brand_info(&self, brand_code: &str, city_code: Option<u32>) -> Result<BrandInfo> {
        let mut params = vec![("brand_code", brand_code.to_string())];
        if let Some(code) = city_code {
            params.push(("city_code", code.to_string()));
        }
        self.get_with_query("/brand/info", &params).await
    }

    pub async fn search_brands(&self, req: &SearchBrandRequest) -> Result<Vec<BrandSummary>> {
        let resp: SearchBrandResponse = self.post_json("/search/brand", req).await?;
        Ok(resp.brand.list)
    }

    pub async fn city_area_list(&self) -> Result<Vec<CityInfo>> {
        let resp: CityAreaListResponse = self.get("/platform/cityAreaList").await?;
        Ok(resp.list)
    }

    pub async fn banner_list(&self, city_code: Option<u32>) -> Result<BannerListResponse> {
        match city_code {
            Some(code) => {
                self.get_with_query("/platform/bannerList", &[("city_code", code)])
                    .await
            }
            None => self.get("/platform/bannerList").await,
        }
    }

    pub async fn geo_address_list(&self, address: &str) -> Result<Vec<GeoAddress>> {
        let resp: GeoAddressListResponse = self
            .get_with_query("/platform/geoAddressList", &[("address", address)])
            .await?;
        Ok(resp.list)
    }

    pub async fn check_address_distance(
        &self,
        req: &CheckAddressDistanceRequest,
    ) -> Result<Value> {
        self.post_json("/platform/checkAddressDistance", req).await
    }
}
