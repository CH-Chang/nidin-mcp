use reqwest::Url;
use serde::Deserialize;
use serde_json::Value;

use crate::error::{NidinError, Result};

const WEB_HOST: &str = "web-pay.line.me";
const APP_PAYMENT_URL: &str = "http://line.me/R/pay/payment";
const WEB_CHECK_URL: &str = "https://web-pay.line.me/web/payment/check";
const AUTHORIZED: &str = "0110";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinePayTrade {
    reserve_id: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LinePayStatus {
    pub return_code: String,
    #[serde(default)]
    pub return_message: Option<String>,
    #[serde(default)]
    pub info: Value,
}

impl LinePayStatus {
    pub fn confirm_url(&self) -> Option<&str> {
        (self.return_code == AUTHORIZED)
            .then(|| self.info["confirmUrl"].as_str())
            .flatten()
    }
}

impl LinePayTrade {
    pub fn from_trade_url(trade_url: &str) -> Option<Self> {
        let url = Url::parse(trade_url).ok()?;
        if url.scheme() != "https" || url.host_str() != Some(WEB_HOST) {
            return None;
        }
        let (_, id) = url
            .query_pairs()
            .find(|(key, _)| key == "transactionReserveId")?;
        (!id.is_empty()).then(|| Self {
            reserve_id: id.into_owned(),
        })
    }

    pub fn app_url(&self) -> String {
        self.join(APP_PAYMENT_URL).into()
    }

    pub async fn status(&self) -> Result<LinePayStatus> {
        let text = fetch(self.join(WEB_CHECK_URL)).await?;
        Ok(serde_json::from_str(&text)?)
    }

    pub async fn confirm(&self, confirm_url: &str) -> Result<()> {
        let url = Url::parse(confirm_url)
            .ok()
            .filter(|url| url.scheme() == "https")
            .ok_or_else(|| NidinError::InvalidConfirmUrl(confirm_url.to_string()))?;
        fetch(url).await.map(drop)
    }

    fn join(&self, base: &str) -> Url {
        let mut url = Url::parse(base).expect("base url is valid");
        url.path_segments_mut()
            .expect("base url has a path")
            .push(&self.reserve_id);
        url
    }
}

async fn fetch(url: Url) -> Result<String> {
    let resp = reqwest::get(url).await?;
    let status = resp.status();
    let text = resp.text().await?;
    if status.is_success() {
        Ok(text)
    } else {
        Err(NidinError::HttpStatus {
            status: status.as_u16(),
            body: text.chars().take(500).collect(),
        })
    }
}
