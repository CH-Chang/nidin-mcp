use crate::client::NidinClient;
use crate::error::Result;
use crate::models::auth::{
    AddressListResponse, FavoriteStoreListResponse, LoginWebRequest, LoginWebResponse, UserInfo,
};

impl NidinClient {
    pub async fn login_web(&self, req: &LoginWebRequest) -> Result<LoginWebResponse> {
        let resp: LoginWebResponse = self.post_json("/user/loginWeb", req).await?;
        self.set_session(resp.user_id, resp.token.clone());
        Ok(resp)
    }

    pub async fn login_with_phone(
        &self,
        phone: impl Into<String>,
        password: impl Into<String>,
    ) -> Result<LoginWebResponse> {
        let req = LoginWebRequest::phone_password(phone, password);
        self.login_web(&req).await
    }

    pub async fn user_info(&self) -> Result<UserInfo> {
        let session = self.require_session()?;
        self.user_info_by_id(session.user_id).await
    }

    pub async fn user_info_by_id(&self, user_id: u64) -> Result<UserInfo> {
        self.get(&format!("/user/{user_id}/info")).await
    }

    pub async fn favorite_stores(&self) -> Result<FavoriteStoreListResponse> {
        let session = self.require_session()?;
        self.get(&format!("/user/{}/favorite/store", session.user_id))
            .await
    }

    pub async fn favorite_addresses(&self) -> Result<AddressListResponse> {
        let session = self.require_session()?;
        self.get(&format!("/user/{}/favorite/address", session.user_id))
            .await
    }

    pub async fn ordered_addresses(&self) -> Result<AddressListResponse> {
        let _ = self.require_session()?;
        self.get("/user/listOrderedAddress").await
    }
}
