use std::fs;
use std::path::Path;
use std::sync::{Arc, RwLock};

use reqwest::header::{
    ACCEPT, ACCEPT_LANGUAGE, CONTENT_LENGTH, CONTENT_TYPE, HeaderMap, HeaderName, HeaderValue,
    ORIGIN, REFERER, USER_AGENT,
};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::error::{NidinError, Result};
use crate::models::auth::ReplaceTokenResponse;
use crate::models::common::ApiStatus;

pub const DEFAULT_BASE_URL: &str = "https://loctw-service-api.nidin.shop/shopper/v2";
const DEFAULT_ORIGIN: &str = "https://order.nidin.shop";
const DEFAULT_REFERER: &str = "https://order.nidin.shop/";
const DEFAULT_USER_AGENT: &str = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Session {
    pub user_id: u64,
    pub token: String,
}

impl Session {
    pub fn load_from_file(path: impl AsRef<Path>) -> Result<Self> {
        let content = fs::read_to_string(path)?;
        Ok(serde_json::from_str(&content)?)
    }

    pub fn save_to_file(&self, path: impl AsRef<Path>) -> Result<()> {
        let path = path.as_ref();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let content = serde_json::to_string_pretty(self)?;
        fs::write(path, content)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(path, fs::Permissions::from_mode(0o600))?;
        }
        Ok(())
    }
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
        headers.insert(
            ACCEPT_LANGUAGE,
            HeaderValue::from_static("zh-TW,zh;q=0.9,en-US;q=0.8,en;q=0.7"),
        );
        headers.insert(ORIGIN, HeaderValue::from_static(DEFAULT_ORIGIN));
        headers.insert(REFERER, HeaderValue::from_static(DEFAULT_REFERER));
        headers.insert(USER_AGENT, HeaderValue::from_static(DEFAULT_USER_AGENT));
        headers.insert(
            HeaderName::from_static("sec-ch-ua"),
            HeaderValue::from_static(
                "\"Google Chrome\";v=\"131\", \"Chromium\";v=\"131\", \"Not_A Brand\";v=\"24\"",
            ),
        );
        headers.insert(
            HeaderName::from_static("sec-ch-ua-mobile"),
            HeaderValue::from_static("?0"),
        );
        headers.insert(
            HeaderName::from_static("sec-ch-ua-platform"),
            HeaderValue::from_static("\"macOS\""),
        );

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

    pub fn load_session(&self, session: Session) {
        self.set_session(session.user_id, session.token);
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
        self.execute(req, true).await
    }

    pub(crate) async fn get_no_refresh<T: DeserializeOwned>(&self, path: &str) -> Result<T> {
        let req = self.apply_auth(self.http.get(self.url(path)));
        let (value, _) = self.execute_once(req).await?;
        Ok(value)
    }

    pub(crate) async fn get_with_query<T: DeserializeOwned, Q: Serialize + ?Sized>(
        &self,
        path: &str,
        query: &Q,
    ) -> Result<T> {
        let req = self.apply_auth(self.http.get(self.url(path)).query(query));
        self.execute(req, true).await
    }

    pub(crate) async fn post_json<T: DeserializeOwned, B: Serialize + ?Sized>(
        &self,
        path: &str,
        body: &B,
    ) -> Result<T> {
        let req = self.apply_auth(self.http.post(self.url(path)).json(body));
        self.execute(req, true).await
    }

    pub(crate) async fn post_empty<T: DeserializeOwned>(&self, path: &str) -> Result<T> {
        let req = self.apply_auth(
            self.http
                .post(self.url(path))
                .header(CONTENT_TYPE, "application/json")
                .header(CONTENT_LENGTH, 0),
        );
        self.execute(req, true).await
    }

    pub(crate) async fn put_json<T: DeserializeOwned, B: Serialize + ?Sized>(
        &self,
        path: &str,
        body: &B,
    ) -> Result<T> {
        let req = self.apply_auth(self.http.put(self.url(path)).json(body));
        self.execute(req, true).await
    }

    pub(crate) async fn put_empty<T: DeserializeOwned>(&self, path: &str) -> Result<T> {
        let req = self.apply_auth(
            self.http
                .put(self.url(path))
                .header(CONTENT_TYPE, "application/json")
                .header(CONTENT_LENGTH, 0),
        );
        self.execute(req, true).await
    }

    pub(crate) async fn delete<T: DeserializeOwned>(&self, path: &str) -> Result<T> {
        let req = self.apply_auth(self.http.delete(self.url(path)));
        self.execute(req, true).await
    }

    async fn execute_once<T: DeserializeOwned>(
        &self,
        req: reqwest::RequestBuilder,
    ) -> Result<(T, bool)> {
        let resp = req.send().await?;
        let http_status = resp.status();
        let text = resp.text().await?;
        let text = text.trim_start_matches('\u{feff}');
        if !http_status.is_success() {
            if let Ok(api_err) = serde_json::from_str::<ApiStatus>(text) {
                return Err(NidinError::Api {
                    status: api_err.status,
                    message: api_err.message.unwrap_or_default(),
                    description: api_err.description.unwrap_or_default(),
                });
            }
            return Err(NidinError::HttpStatus {
                status: http_status.as_u16(),
                body: text.chars().take(500).collect(),
            });
        }

        let Ok(status_check) = serde_json::from_str::<ApiStatus>(text) else {
            return Err(NidinError::HttpStatus {
                status: http_status.as_u16(),
                body: text.chars().take(500).collect(),
            });
        };
        if status_check.status != 200 {
            return Err(NidinError::Api {
                status: status_check.status,
                message: status_check.message.unwrap_or_default(),
                description: status_check.description.unwrap_or_default(),
            });
        }

        let needs_replace = status_check.needs_token_replace();
        Ok((serde_json::from_str(text)?, needs_replace))
    }

    async fn execute<T: DeserializeOwned>(
        &self,
        req: reqwest::RequestBuilder,
        allow_token_replace: bool,
    ) -> Result<T> {
        let (value, needs_replace) = self.execute_once(req).await?;

        if allow_token_replace
            && needs_replace
            && let Some(session) = self.session()
        {
            let refresh_req = self.apply_auth(
                self.http
                    .get(self.url(&format!("/user/{}/replaceToken", session.user_id))),
            );
            if let Ok((replaced, _)) = self.execute_once::<ReplaceTokenResponse>(refresh_req).await
                && !replaced.token.is_empty()
            {
                self.set_session(session.user_id, replaced.token);
            }
        }

        Ok(value)
    }
}
