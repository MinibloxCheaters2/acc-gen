mod constants;
mod headers;
pub mod queries;
#[cfg(feature = "email_verification")]
mod email_verification;
mod shared;
mod proxy_client;

use crate::headers::{get_firebase_headers};
use common::header_builder::HeaderMapBuilder;
use reqwest::header::HeaderMap;
use reqwest::{Client, Proxy, StatusCode, Url};
use std::collections::HashMap;
use std::fmt::{Display, Formatter};
use std::sync::OnceLock;
use graphql_client::GraphQLQuery;
use serde::{Deserialize, Serialize};
use common::format_random::format_random;
use common::headers::get_browser_headers;
use common::proxy::random_proxy;
use common::reqwest_client::get_client_builder;
use crate::queries::update_user_profile::{UpdateUserInput};
use crate::queries::{send_email_verification, update_user_profile, user_data, user_token, SendEmailVerification, UpdateUserProfile, UserData, UserToken};
use crate::queries::send_email_verification::SendEmailVerificationInput;
use crate::queries::user_data::ClusterInput;
use crate::constants::CLIENT_TYPE;
use crate::shared::u;
use config::crazy_games::EMAIL_FORMAT;
#[cfg(feature = "email_verification")]
use config::crazy_games::DO_EMAIL_VERIFICATION;
#[cfg(feature = "email_verification")]
use mail::MailAPI;
#[cfg(feature = "email_verification")]
use crate::email_verification::do_verification;
use handlers::crazy_games::on_account_generated;
use crate::proxy_client::proxy_client_builder;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct AccountTokens {
	pub id_token: String,
	pub refresh_token: String,
	pub id_token_expires_at: i64,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Account {
	pub email: String,
	pub password: String,
	pub tokens: AccountTokens,
}

impl From<Account> for AccountTokens {
	fn from(value: Account) -> Self { value.tokens }
}

impl Display for Account {
	fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
		f.write_str(format!("{}:{}", self.email, self.password).as_str())
	}
}

static HEADERS: OnceLock<HeaderMap> = OnceLock::new();

const GQL_ENDPOINT: &str = "https://userportal.crazygames.com/en_US/graph";

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
#[derive(Deserialize)]
pub struct AccountsSignUpRequest {
	client_type: String,
	email: String,
	password: String,
	return_secure_token: bool
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SignUpResponse {
	kind: String,
	id_token: String,
	email: String,
	refresh_token: String,
	expires_in: String,
	local_id: String
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Data<T> {
	data: T
}

fn get_headers<'a>() -> &'a HeaderMap {
	HEADERS.get_or_init(|| {
		HeaderMapBuilder::new()
			.extend(get_browser_headers())
			.add_static("cache-control", "no-cache")
			.add_static("pragma", "no-cache")
			.add_static("content-type", "application/json")
			.extend(get_firebase_headers())
			.clone()
			.build()
	})
}

async fn get_user_tok(id_token: String, game_id: String, iframe_url: Option<String>)
	-> user_token::ResponseData {
	let client = get_cl_no_proxy().await;

	let variables = user_token::Variables {
		game_id,
		iframe_url
	};
	let j = UserToken::build_query(variables);
	client.post(GQL_ENDPOINT)
		.header("Authorization", format!("Bearer {}", id_token))
		.json(&j)
		.send()
		.await
		.expect("Failed sending GraphQL request to get user token")
		.json::<Data<user_token::ResponseData>>()
		.await
		.expect("Failed to parse GraphQL response to get user token")
		.data
}

/// Gets a user token from the options
/// and returns a tuple (token, expires_in)
pub async fn get_user_token(id_token: String, game_id: String, iframe_url: Option<String>) -> (String, u64) {
	let a = get_user_tok(id_token, game_id, iframe_url).await.user_token;
	(a.token, a.expires_in as u64)
}

#[derive(Debug)]
pub enum GenerateError {
	ReqwestError(reqwest::Error),
	BadStatus(StatusCode)
}

impl From<reqwest::Error> for GenerateError {
	fn from(err: reqwest::Error) -> Self { GenerateError::ReqwestError(err) }
}

#[derive(Deserialize)]
pub struct V1TokenResponse {
	pub expires_in: String,
	pub token_type: String,
	pub refresh_token: String,
	pub id_token: String,
	pub user_id: String,
	pub project_id: String
}

#[derive(Serialize)]
struct V1TokenRequest {
	grant_type: String,
	refresh_token: String
}

const REFRESH_TOKEN_GRANT_TYPE: &str = "refresh_token";

pub async fn refresh_id_token(refresh_token: String) -> Result<V1TokenResponse, GenerateError> {
	Ok(send_with_proxy_retry(async |cl| {
		proxy_client_builder().await?
			.default_headers(get_firebase_headers())
			.build()
			.unwrap()
			.post(u("https://identitytoolkit.googleapis.com/v1/token"))
			.header("Content-Type", "application/json")
			.json(&V1TokenRequest {
				grant_type: REFRESH_TOKEN_GRANT_TYPE.into(),
				refresh_token: refresh_token.clone()
			})
			.send()
			.await?
			.json::<V1TokenResponse>()
			.await
	}, 4).await?)
}
#[allow(unused_variables)]
pub async fn get_id_token(tokens: &AccountTokens) -> String {
	// if SystemTime::now() + Duration::from_secs(token) {
	//
	// }
	todo!("am lazy")
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct AccountsLookupRequest {
	id_token: String
}

async fn get_cl() -> Client {
	let headers = get_headers();
	proxy_client_builder().await.expect("Failed to get proxy client builder")
		.default_headers(headers.clone())
		.build()
		.expect("Failed to build client for crazy games generator")
}

async fn get_cl_no_proxy() -> Client {
	let headers = get_headers();
	get_client_builder()
		.default_headers(headers.clone())
		.build()
		.expect("Failed to build client for crazy games generator")
}

fn is_proxy_tunnel_error(err: &reqwest::Error) -> bool {
	let msg = format!("{err:?}").to_lowercase();
	msg.contains("establishing tunnel")
		|| msg.contains("proxy")
		|| msg.contains("connection closed")
		|| msg.contains("unexpected eof")
		|| msg.contains("connection reset by peer")
		|| msg.contains("connection timed out")
}

async fn send_with_proxy_retry<F, Fut, T>(
	mut f: F,
	max_retries: usize,
) -> Result<T, GenerateError>
where
	F: FnMut(Url) -> Fut,
	Fut: Future<Output = Result<T, reqwest::Error>>,
{
	let mut last_err = None;

	for attempt in 0..max_retries {
		let px = random_proxy().await;
		match f(px.into()).await {
			Ok(v) => return Ok(v),
			Err(e) if is_proxy_tunnel_error(&e) => {
				eprintln!(
					"proxy failed (attempt {}): {e:?} — rotating proxy",
					attempt + 1
				);
				last_err = Some(e);
				continue;
			}
			Err(e) => return Err(e.into()),
		}
	}

	Err(GenerateError::ReqwestError(
		last_err.expect("retry loop ended without error"),
	))
}

pub async fn generate<U: Into<String>, P: Into<String>>(
	uname: U,
	p: P
) -> Result<Account, GenerateError> {
	let username = &uname.into();
	let password = &p.into();
	#[cfg(feature = "email_verification")]
	let mailbox = if DO_EMAIL_VERIFICATION {
		Some(MailAPI::get_mailbox().await.expect("Failed to get mailbox"))
	} else { None };
	#[cfg(feature = "email_verification")]
	let email = &format_random(EMAIL_FORMAT);
	#[cfg(not(feature = "email_verification"))]
	let email = format_random(EMAIL_FORMAT);
	let client = get_cl().await;
	let client_no_proxy = get_cl_no_proxy().await;

	client_no_proxy
		.post(u(
			"https://identitytoolkit.googleapis.com/v1/accounts:createAuthUri",
		))
		.json(&HashMap::from([
			("continueUri", "https://crazygames.com/"),
			("identifier", email.as_str()),
		]))
		.send()
		.await?;

	let j = AccountsSignUpRequest {
		return_secure_token: true,
		client_type: CLIENT_TYPE.into(),
		email: email.clone(),
		password: password.clone()
	};

	let res = send_with_proxy_retry(async |cl| {
		eprintln!("Proxy: {cl}");
		let cl = get_client_builder()
			.default_headers(get_headers().clone())
			.proxy(Proxy::all(cl).unwrap())
			.build()
			.unwrap();
		cl.post(u("https://identitytoolkit.googleapis.com/v1/accounts:signUp"))
			.json(&j)
			.send()
			.await
	}, 4).await?;

	let stat = res.status();
	if !stat.is_success() {
		let text = res.text().await?;
		eprintln!("err = {text}");
		return Err(GenerateError::BadStatus(stat));
	}
	let res = res.json::<SignUpResponse>()
		.await?;

	let bearer_auth = format!("Bearer {}", res.id_token);

	let v = AccountsLookupRequest {
		id_token: res.id_token.clone(),
	};

	client_no_proxy.post(u("https://identitytoolkit.googleapis.com/v1/accounts:lookup"))
		.json(&v)
		.send()
		.await?;

	let q = user_data::Variables {
		input: ClusterInput {
			device: "desktop".into()
		}
	};
	let q = UserData::build_query(q);

	client_no_proxy.post(GQL_ENDPOINT)
		.header("Authorization", &bearer_auth)
		.json(&q)
		.send()
		.await?;

	let q = update_user_profile::Variables {
		input: UpdateUserInput {
			country_code: Some("US".into()),
			birthday: None,
			gender: None
		}
	};
	let q = UpdateUserProfile::build_query(q);

	client_no_proxy.post(GQL_ENDPOINT)
		.header("Authorization", &bearer_auth)
		.json(&q)
		.send()
		.await?;

	let q = send_email_verification::Variables {
		input: SendEmailVerificationInput {
			redirect_url: "https://www.crazygames.com/?crazyOriginLogic=verifyEmail".into()
		}
	};
	let q = SendEmailVerification::build_query(q);

	client_no_proxy.post(GQL_ENDPOINT)
		.header("Authorization", &bearer_auth)
		.json(&q)
		.send()
		.await?;

	#[cfg(feature = "email_verification")]
	{
		if let Some(mailbox) = mailbox && DO_EMAIL_VERIFICATION {
			tokio::spawn(async {
				if let Err(e) = do_verification(mailbox).await {
					eprintln!("Failed email verification: {e}");
				} else {
					println!("Verified email!");
				}
			});
		}
	}

	on_account_generated(username, &email, password, &res.refresh_token);

	Ok(Account {
		email: email.clone(),
		password: password.clone(),
		tokens: AccountTokens {
			refresh_token: res.refresh_token,
			id_token: res.id_token,
			id_token_expires_at: res.expires_in.parse::<i64>().unwrap_or_else(|_| panic!("Failed to parse {}", res.expires_in)),
		},
	})
}
