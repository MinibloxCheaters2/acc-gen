mod constants;
mod headers;
pub mod queries;
#[cfg(feature = "email_verification")]
mod email_verification;
mod shared;

use crate::headers::{get_firebase_headers};
use common::header_builder::HeaderMapBuilder;
use reqwest::header::HeaderMap;
use reqwest::Client;
use std::collections::HashMap;
use std::fmt::{Display, Formatter};
use std::sync::OnceLock;
use graphql_client::GraphQLQuery;
use serde::{Deserialize, Serialize};
use tracing::{error, info};
use common::format_random::format_random;
use common::headers::get_browser_headers;
use crate::queries::update_user_profile::{UpdateUserInput};
use crate::queries::{send_email_verification, update_user_profile, user_data, user_token, SendEmailVerification, UpdateUserProfile, UserData, UserToken};
use crate::queries::send_email_verification::SendEmailVerificationInput;
use crate::queries::user_data::ClusterInput;
use crate::constants::CLIENT_TYPE;
use crate::shared::u;
use config::crazy_games::{DO_EMAIL_VERIFICATION, EMAIL_FORMAT};
use mail::MailAPI;
use crate::email_verification::do_verification;
use handlers::crazy_games::on_account_generated;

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

impl Display for Account {
	fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
		Ok(f.write_str(format!("{}:{}", self.email, self.password).as_str())?)
	}
}

static HEADERS: OnceLock<HeaderMap> = OnceLock::new();
static CLIENT: OnceLock<Client> = OnceLock::new();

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
	let headers = get_headers();
	let client = CLIENT.get_or_init(|| {
		Client::builder()
			// .proxy(Proxy::https("https://localhost:8080").unwrap())
			// .danger_accept_invalid_certs(true)
			.default_headers(headers.clone())
			.build()
			.expect("Failed to build client for crazy games generator")
	});

	let j = &UserToken::build_query(user_token::Variables {
		game_id,
		iframe_url
	});
	client.post(GQL_ENDPOINT)
		.header("Authorization", format!("Bearer {}", id_token))
		.json(j)
		.send()
		.await
		.expect("Failed sending GraphQL request to get user token")
		.json::<Data<user_token::ResponseData>>()
		.await
		.expect("Failed to parse GraphQL response to get user token")
		.data
}

pub async fn get_user_token(id_token: String, game_id: String, iframe_url: Option<String>) -> (String, u64) {
	let a = get_user_tok(id_token, game_id, iframe_url).await.user_token;
	(a.token, a.expires_in as u64)
}

pub async fn generate<U: Into<String>, P: Into<String>>(
	uname: U,
	p: P
) -> Account {
	let username = &uname.into();
	let password = &p.into();
	let mailbox = if DO_EMAIL_VERIFICATION {
		Some(MailAPI::get_mailbox().await.expect("Failed to get mailbox"))
	} else { None };
	let email = &format_random(EMAIL_FORMAT);
	let headers = get_headers();
	// TODO: use temp mail API so we can do email verifications like before
	let client = CLIENT.get_or_init(|| {
		Client::builder()
			// .proxy(Proxy::https("https://localhost:8080").unwrap())
			// .danger_accept_invalid_certs(true)
			.default_headers(headers.clone())
			.build()
			.expect("Failed to build client for crazy games generator")
	});

	client
		.post(u(
			"https://identitytoolkit.googleapis.com/v1/accounts:createAuthUri",
		))
		.json(&HashMap::from([
			("continueUri", "https://crazygames.com/"),
			("identifier", email.as_str()),
		]))
		.send()
		.await
		.expect(
			format!("Failed to create auth URI for {}", username)
				.as_str()
				.into(),
		);

	let res = client.post(u("https://identitytoolkit.googleapis.com/v1/accounts:signUp"))
		.json(&AccountsSignUpRequest {
			return_secure_token: true,
			client_type: CLIENT_TYPE.into(),
			email: email.clone().into(),
			password: password.clone()
		})
		.send()
		.await
		.expect(format!("Failed to sign up account for {}", username).as_str())
		.json::<SignUpResponse>()
		.await
		.expect(format!("Failed to parse JSON response for {}", username).as_str());

	let bearer_auth = format!("Bearer {}", res.id_token);

	client.post(u("https://identitytoolkit.googleapis.com/v1/accounts:lookup"))
		.json(&HashMap::from([
			("idToken", &res.id_token)
		]))
		.send()
		.await
		.expect(format!("Failed to send lookup account response for {}", username).as_str());

	client.post(GQL_ENDPOINT)
		.header("Authorization", &bearer_auth)
		.json(&UserData::build_query(user_data::Variables {
			input: ClusterInput {
				device: "desktop".into()
			}
		}))
		.send()
		.await
		.expect(format!("Failed to send user data query for {}", username).as_str());

	client.post(GQL_ENDPOINT)
		.header("Authorization", &bearer_auth)
		.json(&UpdateUserProfile::build_query(update_user_profile::Variables {
			input: UpdateUserInput {
				country_code: Some("US".into()),
				birthday: None,
				gender: None
			}
		}))
		.send()
		.await
		.expect(format!("Failed setting country code to US for {}", username).as_str());


	client.post(GQL_ENDPOINT)
		.header("Authorization", &bearer_auth)
		.json(&SendEmailVerification::build_query(send_email_verification::Variables {
			input: SendEmailVerificationInput {
				redirect_url: "https://www.crazygames.com/?crazyOriginLogic=verifyEmail".into()
			}
		}))
		.send()
		.await
		.expect(format!("Failed sending email verification for {}", username).as_str());
	
	if let Some(mailbox) = mailbox && DO_EMAIL_VERIFICATION {
		tokio::spawn((async || {
			if let Err(e) = do_verification(mailbox).await {
				error!("Failed email verification: {e}");
			} else {
				info!("Verified email!");
			}
		})());
	}

	on_account_generated(&username, email, password, &res.refresh_token);

	Account {
		email: email.clone(),
		password: password.clone(),
		tokens: AccountTokens {
			refresh_token: res.refresh_token,
			id_token: res.id_token,
			id_token_expires_at: res.expires_in.parse::<i64>().expect(format!("Failed to parse {}", res.expires_in).as_str()),
		},
	}
}
