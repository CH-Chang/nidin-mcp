use serde_json::Value;

use crate::client::NidinClient;
use crate::error::Result;
use crate::models::auth::{
    AddressListResponse, CarrierListResponse, FavoriteStoreListResponse, InvoiceCarrier,
    LoginWebRequest, LoginWebResponse, ReplaceTokenResponse, UnreadTotalResponse,
    UpdateUserInfoRequest, UserInfo,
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

    pub async fn logout_web(&self) -> Result<Value> {
        let session = self.require_session()?;
        let result = self
            .post_empty(&format!("/user/{}/logoutWeb", session.user_id))
            .await;
        self.clear_session();
        result
    }

    pub async fn replace_token(&self) -> Result<String> {
        let session = self.require_session()?;
        let resp: ReplaceTokenResponse = self
            .get_no_refresh(&format!("/user/{}/replaceToken", session.user_id))
            .await?;
        if !resp.token.is_empty() {
            self.set_session(session.user_id, resp.token.clone());
        }
        Ok(resp.token)
    }

    pub async fn user_info(&self) -> Result<UserInfo> {
        let session = self.require_session()?;
        self.user_info_by_id(session.user_id).await
    }

    pub async fn user_info_by_id(&self, user_id: u64) -> Result<UserInfo> {
        self.get(&format!("/user/{user_id}/info")).await
    }

    pub async fn update_user_info(&self, req: &UpdateUserInfoRequest) -> Result<Value> {
        let session = self.require_session()?;
        self.put_json(&format!("/user/{}/info", session.user_id), req)
            .await
    }

    pub async fn favorite_carriers(&self) -> Result<Vec<InvoiceCarrier>> {
        let session = self.require_session()?;
        let resp: CarrierListResponse = self
            .get(&format!("/user/{}/favorite/carrier", session.user_id))
            .await?;
        Ok(resp.list)
    }

    pub async fn unread_notification_total(&self) -> Result<u64> {
        let _ = self.require_session()?;
        let resp: UnreadTotalResponse = self.get("/notification/unReadTotal").await?;
        Ok(resp.total)
    }

    pub async fn favorite_stores(&self) -> Result<FavoriteStoreListResponse> {
        let session = self.require_session()?;
        self.get(&format!("/user/{}/favorite/store", session.user_id))
            .await
    }

    pub async fn add_favorite_store(&self, store_id: u64) -> Result<Value> {
        let session = self.require_session()?;
        self.put_empty(&format!(
            "/user/{}/favorite/store/{store_id}",
            session.user_id
        ))
        .await
    }

    pub async fn remove_favorite_store(&self, store_id: u64) -> Result<Value> {
        let session = self.require_session()?;
        self.delete(&format!(
            "/user/{}/favorite/store/{store_id}",
            session.user_id
        ))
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
