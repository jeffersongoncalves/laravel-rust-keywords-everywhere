//! Keywords Everywhere API v1 client for Laravel for Rust: keyword data, related and "people
//! also search for" keywords, domain and URL keywords, traffic and backlinks, credits.

use std::fmt;

use laravel::config::{Config, Env};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;
use laravel::http::client::{self, PendingRequest};
use serde_json::{Value, json};

/// Package config, read from `KEYWORDS_EVERYWHERE_*` env vars.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeywordsEverywhereConfig {
    /// `KEYWORDS_EVERYWHERE_API_KEY`, sent as a bearer token.
    pub token: String,
    /// `KEYWORDS_EVERYWHERE_BASE_URL`, default `https://api.keywordseverywhere.com/v1`.
    pub base_url: String,
}

impl Default for KeywordsEverywhereConfig {
    fn default() -> Self {
        Self {
            token: String::new(),
            base_url: "https://api.keywordseverywhere.com/v1".into(),
        }
    }
}

/// A failed call.
#[derive(Debug)]
pub enum KeywordsEverywhereError {
    /// The API refused the call: its `message` (or `error`), the HTTP status and the whole body.
    Api {
        status: u16,
        message: String,
        body: Value,
    },
    Http(client::Error),
}

impl fmt::Display for KeywordsEverywhereError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Api { message, .. } => f.write_str(message),
            Self::Http(error) => write!(f, "Keywords Everywhere request failed: {error}"),
        }
    }
}

impl std::error::Error for KeywordsEverywhereError {}

pub type Result<T> = std::result::Result<T, KeywordsEverywhereError>;

/// Country, currency and data source (`gkp` = Google Keyword Planner, `cli` = clickstream).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Market {
    pub country: String,
    pub currency: String,
    pub data_source: String,
}

impl Default for Market {
    fn default() -> Self {
        Self {
            country: "us".into(),
            currency: "USD".into(),
            data_source: "gkp".into(),
        }
    }
}

/// Keywords Everywhere API v1 client.
#[derive(Debug, Clone, Default)]
pub struct KeywordsEverywhere {
    config: KeywordsEverywhereConfig,
}

#[allow(clippy::missing_errors_doc)]
impl KeywordsEverywhere {
    #[must_use]
    pub fn new(config: KeywordsEverywhereConfig) -> Self {
        Self { config }
    }

    async fn send(&self, request: impl FnOnce(PendingRequest) -> PendingRequest) -> Result<Value> {
        let pending = PendingRequest::new()
            .base_url(self.config.base_url.trim_end_matches('/'))
            .token(&self.config.token)
            .accept_json();
        let response = request(pending)
            .send()
            .await
            .map_err(KeywordsEverywhereError::Http)?;
        let body: Value = response.json().unwrap_or(Value::Null);
        if response.failed() {
            let status = response.status().as_u16();
            let message = body["message"]
                .as_str()
                .or_else(|| body["error"].as_str())
                .map_or_else(
                    || format!("Keywords Everywhere API error (HTTP {status})."),
                    str::to_owned,
                );
            return Err(KeywordsEverywhereError::Api {
                status,
                message,
                body,
            });
        }
        Ok(body)
    }

    pub async fn get(&self, endpoint: &str) -> Result<Value> {
        self.send(|r| r.get(endpoint)).await
    }

    pub async fn post(&self, endpoint: &str, body: Value) -> Result<Value> {
        self.send(|r| r.post(endpoint).json(body)).await
    }

    async fn keywords(&self, endpoint: &str, keywords: &[&str], market: &Market) -> Result<Value> {
        self.post(
            endpoint,
            json!({
                "country": market.country,
                "currency": market.currency,
                "dataSource": market.data_source,
                "kw": keywords,
            }),
        )
        .await
    }

    /// Volume, CPC and competition.
    pub async fn keyword_data(&self, keywords: &[&str], market: &Market) -> Result<Value> {
        self.keywords("/get_keyword_data", keywords, market).await
    }

    pub async fn related_keywords(&self, keywords: &[&str], market: &Market) -> Result<Value> {
        self.keywords("/get_related_keywords", keywords, market)
            .await
    }

    /// "People also search for" keywords.
    pub async fn pasf_keywords(&self, keywords: &[&str], market: &Market) -> Result<Value> {
        self.keywords("/get_pasf_keywords", keywords, market).await
    }

    pub async fn domain_keywords(&self, domain: &str, market: &Market) -> Result<Value> {
        self.post(
            "/get_domain_keywords",
            json!({ "country": market.country, "currency": market.currency, "domain": domain }),
        )
        .await
    }

    pub async fn domain_traffic(&self, domain: &str, market: &Market) -> Result<Value> {
        self.post(
            "/get_domain_traffic",
            json!({ "country": market.country, "domain": domain }),
        )
        .await
    }

    pub async fn domain_backlinks(&self, domain: &str) -> Result<Value> {
        self.post("/get_domain_backlinks", json!({ "domain": domain }))
            .await
    }

    pub async fn domain_unique_backlinks(&self, domain: &str) -> Result<Value> {
        self.post("/get_unique_domain_backlinks", json!({ "domain": domain }))
            .await
    }

    pub async fn url_keywords(&self, url: &str, market: &Market) -> Result<Value> {
        self.post(
            "/get_url_keywords",
            json!({ "country": market.country, "currency": market.currency, "url": url }),
        )
        .await
    }

    pub async fn url_traffic(&self, url: &str, market: &Market) -> Result<Value> {
        self.post(
            "/get_url_traffic",
            json!({ "country": market.country, "url": url }),
        )
        .await
    }

    pub async fn url_backlinks(&self, url: &str) -> Result<Value> {
        self.post("/get_page_backlinks", json!({ "url": url }))
            .await
    }

    pub async fn url_unique_backlinks(&self, url: &str) -> Result<Value> {
        self.post("/get_unique_page_backlinks", json!({ "url": url }))
            .await
    }

    pub async fn credits(&self) -> Result<Value> {
        self.get("/get_credits").await
    }

    pub async fn countries(&self) -> Result<Value> {
        self.get("/get_countries").await
    }

    pub async fn currencies(&self) -> Result<Value> {
        self.get("/get_currencies").await
    }
}

/// Reads `KEYWORDS_EVERYWHERE_*` and registers a shared [`KeywordsEverywhere`]
/// (`Inject<KeywordsEverywhere>`).
pub struct KeywordsEverywhereServiceProvider;

impl ServiceProvider for KeywordsEverywhereServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        let defaults = KeywordsEverywhereConfig::default();
        config.set(KeywordsEverywhereConfig {
            token: env.get("KEYWORDS_EVERYWHERE_API_KEY").unwrap_or_default(),
            base_url: env
                .get::<String>("KEYWORDS_EVERYWHERE_BASE_URL")
                .filter(|v| !v.is_empty())
                .unwrap_or(defaults.base_url),
        });
    }

    fn register(&self, app: &mut Registrar) {
        let config = app.config().section::<KeywordsEverywhereConfig>().clone();
        app.instance(KeywordsEverywhere::new(config));
    }
}
