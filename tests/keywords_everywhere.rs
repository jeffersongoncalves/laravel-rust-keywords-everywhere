use laravel::config::Env;
use laravel::http::client;
use laravel::testing::prelude::*;
use laravel_rust_keywords_everywhere::{
    KeywordsEverywhere, KeywordsEverywhereConfig, KeywordsEverywhereError, Market,
};
use serde_json::{Value, json};

fn ke() -> KeywordsEverywhere {
    KeywordsEverywhere::new(KeywordsEverywhereConfig {
        token: "key".into(),
        ..KeywordsEverywhereConfig::default()
    })
}

fn app() -> Application {
    Application::configure()
        .replace_env(Env::default())
        .create()
}

#[tokio::test]
async fn calls_the_api() {
    app()
        .scope(async || {
            let http = client::fake().with("*", json!({ "data": [{ "keyword": "laravel", "vol": 74000 }] }));
            let ke = ke();
            let data = ke.keyword_data(&["laravel", "rust"], &Market::default()).await?;
            assert_eq!(data["data"][0]["vol"], 74000);
            ke.domain_traffic("laravel.com", &Market { country: "br".into(), ..Market::default() })
                .await?;
            ke.credits().await?;

            let sent = http.sent();
            assert_eq!(sent[0].url(), "https://api.keywordseverywhere.com/v1/get_keyword_data");
            assert_eq!(sent[0].header("authorization"), Some("Bearer key"));
            assert_eq!(
                sent[0].json::<Value>().unwrap(),
                json!({ "country": "us", "currency": "USD", "dataSource": "gkp", "kw": ["laravel", "rust"] })
            );
            assert_eq!(sent[1].json::<Value>().unwrap(), json!({ "country": "br", "domain": "laravel.com" }));
            assert_eq!(sent[2].method(), "GET");
            Ok::<(), laravel::Error>(())
        })
        .await
        .unwrap();
}

#[tokio::test]
async fn reports_errors() {
    app()
        .scope(async || {
            let _http = client::fake().with(
                "*",
                client::response()
                    .status(402)
                    .json(json!({ "message": "Insufficient credits" })),
            );
            match ke().url_backlinks("https://laravel.com/docs").await {
                Err(KeywordsEverywhereError::Api {
                    status, message, ..
                }) => {
                    assert_eq!((status, message.as_str()), (402, "Insufficient credits"));
                }
                other => panic!("{other:?}"),
            }
            Ok::<(), laravel::Error>(())
        })
        .await
        .unwrap();
}
