mod constants;
mod headers;

use std::sync::OnceLock;
use reqwest::Client;
use reqwest::header::HeaderMap;
use common::header_builder::HeaderMapBuilder;
use crate::headers::{get_browser_headers, get_firebase_headers};

pub struct AccountTokens {
    id_token: String,
    refresh_token: String,
    id_token_expires_at: i64
}
pub struct Account {
    email: String,
    password: String,
    tokens: AccountTokens
}

const PLACEHOLDER: &str = "nig";

static HEADERS: OnceLock<HeaderMap> = OnceLock::new();
static CLIENT: OnceLock<Client> = OnceLock::new();

pub async fn generate(username: String, password: String) -> Account {
    let headers = HEADERS.get_or_init(|| {
        HeaderMapBuilder::new()
            .extend(get_browser_headers())
            .add_static("cache-control", "no-cache")
            .add_static("pragma", "no-cache")
            .add_static("content-type", "application/json")
            .extend(get_firebase_headers())
            .clone()
            .build()
    });
    // TODO: use temp mail API so we can do email verifications like before
    let client = CLIENT.get_or_init(|| {
        Client::builder()
            .default_headers(headers.clone())
            .build().expect("Failed to build client for crazy games generator")
    });

    // TODO: actually generate account

    Account {
        email: PLACEHOLDER.into(),
        password: PLACEHOLDER.into(),
        tokens: AccountTokens {
            refresh_token: PLACEHOLDER.into(),
            id_token: PLACEHOLDER.into(),
            id_token_expires_at: 1
        }
    }
}