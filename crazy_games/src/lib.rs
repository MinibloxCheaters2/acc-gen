mod constants;
mod headers;

use crate::headers::{get_browser_headers, get_firebase_headers};
use common::header_builder::HeaderMapBuilder;
use cynic::http::ReqwestExt;
use reqwest::header::HeaderMap;
use reqwest::{Client, Url};
use std::collections::HashMap;
use std::sync::OnceLock;

pub struct AccountTokens {
	pub id_token: String,
	pub refresh_token: String,
	pub id_token_expires_at: i64,
}
pub struct Account {
	pub email: String,
	pub password: String,
	pub tokens: AccountTokens,
}

const PLACEHOLDER: &str = "nig";

static HEADERS: OnceLock<HeaderMap> = OnceLock::new();
static CLIENT: OnceLock<Client> = OnceLock::new();

const KEY: &str = "AIzaSyAkBGn9sKEUBSMQ9CTFyHHxXas0tdcpts8";
const CLIENT_VERSION: &str = "Chrome/JsCore/11.10.0/FirebaseCore-web";

const FIREBASE_GMPID: &str = "1:492838575572:web:423b0be4b4dabba02d0a41";
const LOCALE: &str = "en";
const CLIENT_TYPE: &str = "CLIENT_TYPE_WEB";

fn url_with_key_param(mut u: Url) -> Url {
	u.query_pairs_mut().append_pair("key", "");
	u
}

fn u(u: &str) -> Url {
	url_with_key_param(Url::parse(u).expect(format!("Invalid URL: {}", u).as_str()))
}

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
			.build()
			.expect("Failed to build client for crazy games generator")
	});

	let email = "miniblox-acc-gen-new@gmail.com";

	let r = client
		.post(u(
			"https://identitytoolkit.googleapis.com/v1/accounts:createAuthUri",
		))
		.json(&HashMap::from([
			("continueUri", "https://crazygames.com/"),
			("identifier", email),
		]))
		.send()
		.await
		.expect(
			format!("Failed to create auth URI for {}", username)
				.as_str()
				.into(),
		)
		.json()
		.await
		.expect("Server responded with non-valid JSON");

	// TODO: actually generate account

	Account {
		email: PLACEHOLDER.into(),
		password: PLACEHOLDER.into(),
		tokens: AccountTokens {
			refresh_token: PLACEHOLDER.into(),
			id_token: PLACEHOLDER.into(),
			id_token_expires_at: 1,
		},
	}
}
