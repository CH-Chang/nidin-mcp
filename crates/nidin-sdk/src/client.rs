use std::sync::{Arc, RwLock};

use reqwest::header::{ACCEPT, HeaderMap, HeaderValue, REFERER, USER_AGENT};
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::error::{NidinError, Result};
use crate::models::common::ApiStatus;

pub const DEFAULT_BASE_URL: &str = "https://loctw-service-api.nidin.shop/shopper/v2";
const DEFAULT_REFERER: &str = "https://order.nidin.shop/";
const DEFAULT_USER_AGENT: &str =
    "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Session {
    pub user_id: u64,
    pub token: String,
}

#[derive(Debug, Clone)]
pub struct NidinClient {
    http: reqwest::Client,
    base_url: String,
    session: Arc<RwLock<Option<Session>>>,
}

impl NidinClient {
    pub fn new() -> Result<Self> {
        Self::with_base_url(DEFAULT_BASE_URL)
    }

    pub fn with_base_url(base_url: impl Into<String>) -> Result<Self> {
        let mut headers = HeaderMap::new();
        headers.insert(
            ACCEPT,
            HeaderValue::from_static("application/json, text/plain, */*"),
        );
        headers.insert(REFERER, HeaderValue::from_static(DEFAULT_REFERER));
        headers.insert(USER_AGENT, HeaderValue::from_static(DEFAULT_USER_AGENT));

        let http = reqwest::Client::builder()
            .default_headers(headers)
            .build()?;

        Ok(Self {
            http,
            base_url: base_url.into().trim_end_matches('/').to_string(),
            session: Arc::new(RwLock::new(None)),
        })
    }

    pub fn set_session(&self, user_id: u64, token: impl Into<String>) {
        let mut guard = self.session.write().expect("session lock poisoned");
        *guard = Some(Session {
            user_id,
            token: token.into(),
        });
    }

    pub fn clear_session(&self) {
        let mut guard = self.session.write().expect("session lock poisoned");
        *guard = None;
    }

    pub fn session(&self) -> Option<Session> {
        self.session.read().expect("session lock poisoned").clone()
    }

    pub(crate) fn require_session(&self) -> Result<Session> {
        self.session().ok_or(NidinError::Unauthenticated)
    }

    fn url(&self, path: &str) -> String {
        let path = path.trim_start_matches('/');
        format!("{}/{}", self.base_url, path)
    }

    fn apply_auth(&self, req: reqwest::RequestBuilder) -> reqwest::RequestBuilder {
        if let Some(session) = self.session() {
            req.header("MC-API-Token", session.token)
                .header("MC-API-User", session.user_id.to_string())
        } else {
            req
        }
    }

    pub(crate) async fn get<T: DeserializeOwned>(&self, path: &str) -> Result<T> {
        let req = self.apply_auth(self.http.get(self.url(path)));
        self.execute(req).await
    }

    pub(crate) async fn get_with_query<T: DeserializeOwned, Q: Serialize + ?Sized>(
        &self,
        path: &str,
        query: &Q,
    ) -> Result<T> {
        let req = self.apply_auth(self.http.get(self.url(path)).query(query));
        self.execute(req).await
    }

    pub(crate) async fn post_json<T: DeserializeOwned, B: Serialize + ?Sized>(
        &self,
        path: &str,
        body: &B,
    ) -> Result<T> {
        let req = self.apply_auth(self.http.post(self.url(path)).json(body));
        self.execute(req).await
    }

    pub(crate) async fn post_empty<T: DeserializeOwned>(&self, path: &str) -> Result<T> {
        let req = self.apply_auth(self.http.post(self.url(path)));
        self.execute(req).await
    }

    pub(crate) async fn put_json<T: DeserializeOwned, B: Serialize + ?Sized>(
        &self,
        path: &str,
        body: &B,
    ) -> Result<T> {
        let req = self.apply_auth(self.http.put(self.url(path)).json(body));
        self.execute(req).await
    }

    pub(crate) async fn put_empty<T: DeserializeOwned>(&self, path: &str) -> Result<T> {
        let req = self.apply_auth(self.http.put(self.url(path)));
        self.execute(req).await
    }

    pub(crate) async fn delete<T: DeserializeOwned>(&self, path: &str) -> Result<T> {
        let req = self.apply_auth(self.http.delete(self.url(path)));
        self.execute(req).await
    }

    async fn execute<T: DeserializeOwned>(&self, req: reqwest::RequestBuilder) -> Result<T> {
        let resp = req.send().await?;
        let text = resp.text().await?;
        let status_check: ApiStatus = serde_json::from_str(&text)?;
        if status_check.status != 200 {
            return Err(NidinError::Api {
                status: status_check.status,
                message: status_check.message.unwrap_or_default(),
                description: status_check.description.unwrap_or_default(),
            });
        }
        Ok(serde_json::from_str(&text)?)
    }
}
