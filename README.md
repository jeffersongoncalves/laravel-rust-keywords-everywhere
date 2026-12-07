![Laravel Rust Keywords Everywhere](banners/laravel-rust-keywords-everywhere.png)

# Laravel Rust Keywords Everywhere

[![Release](https://img.shields.io/github/v/release/jeffersongoncalves/laravel-rust-keywords-everywhere?style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-keywords-everywhere/releases)
[![Tests](https://img.shields.io/github/actions/workflow/status/jeffersongoncalves/laravel-rust-keywords-everywhere/tests.yml?branch=main&label=tests&style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-keywords-everywhere/actions/workflows/tests.yml)
[![License](https://img.shields.io/github/license/jeffersongoncalves/laravel-rust-keywords-everywhere?style=flat-square)](LICENSE.md)

[Keywords Everywhere](https://keywordseverywhere.com/) API v1 client for [Laravel for Rust](https://laravel.com/rust): keyword data (volume, CPC, competition), related and "people also search for" keywords, domain and URL keywords, traffic and backlinks, credits, countries and currencies.

Rust port of [jeffersongoncalves/laravel-keywords-everywhere](https://github.com/jeffersongoncalves/laravel-keywords-everywhere). Country, currency and data source travel together as a `Market` (default `us` / `USD` / `gkp`). The PHP package throws on a failed call; here it's an `Err`.

> Laravel for Rust is in beta (0.x). This crate follows it and may break with it until 1.0.

## Installation

```toml
[dependencies]
laravel-rust-keywords-everywhere = { git = "https://github.com/jeffersongoncalves/laravel-rust-keywords-everywhere" }
```

```rust
providers.add(laravel_rust_keywords_everywhere::KeywordsEverywhereServiceProvider);
```

| Env | Default | |
|---|---|---|
| `KEYWORDS_EVERYWHERE_API_KEY` | empty | Sent as a bearer token |
| `KEYWORDS_EVERYWHERE_BASE_URL` | `https://api.keywordseverywhere.com/v1` | |

## Usage

```rust
use laravel::container::Inject;
use laravel_rust_keywords_everywhere::{KeywordsEverywhere, Market};

async fn research(ke: Inject<KeywordsEverywhere>) -> laravel::Result<()> {
    let volumes = ke.keyword_data(&["laravel", "laravel rust"], &Market::default()).await?;
    let br = Market { country: "br".into(), currency: "BRL".into(), ..Market::default() };
    let related = ke.related_keywords(&["laravel"], &br).await?;
    let traffic = ke.domain_traffic("laravel.com", &Market::default()).await?;
    let credits = ke.credits().await?;
    Ok(())
}
```

| Call | |
|---|---|
| `keyword_data`, `related_keywords`, `pasf_keywords` | `(keywords, &Market)` |
| `domain_keywords`, `domain_traffic`, `url_keywords`, `url_traffic` | `(domain or url, &Market)` |
| `domain_backlinks`, `domain_unique_backlinks`, `url_backlinks`, `url_unique_backlinks` | `(domain or url)` |
| `credits()`, `countries()`, `currencies()` | |

Every call returns the API's JSON as `serde_json::Value`; `get`/`post` reach any other endpoint.

## Errors

`Result<Value, KeywordsEverywhereError>`: `Api { status, message, body }`, `Http(..)`.

## Testing

```bash
cargo test
```

## License

The MIT License (MIT). See [LICENSE](LICENSE.md).
