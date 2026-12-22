use crate::client::NidinClient;
use crate::error::Result;
use crate::models::menu::{
    MenuVersionResponse, OnShelfMenu, ProductImagesResponse, ProductSettingsResponse,
    RawOnShelfMenuResponse,
};

impl NidinClient {
    pub async fn menu_version(&self, store_id: u64) -> Result<MenuVersionResponse> {
        self.get(&format!("/store/{store_id}/onShelfMenuVer")).await
    }

    pub async fn on_shelf_menu(&self, store_id: u64) -> Result<OnShelfMenu> {
        let raw: RawOnShelfMenuResponse =
            self.get(&format!("/store/{store_id}/onShelfMenu")).await?;
        OnShelfMenu::try_from(raw.menu)
    }

    pub async fn product_images(&self, store_id: u64) -> Result<ProductImagesResponse> {
        self.get(&format!("/store/{store_id}/productImages")).await
    }

    pub async fn product_settings(&self, store_id: u64) -> Result<ProductSettingsResponse> {
        self.get(&format!("/store/{store_id}/productSetting")).await
    }
}
