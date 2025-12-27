//! # Miniblox
//! This handles generation / creation of Miniblox accounts.

use reqwest::{Client, Proxy, StatusCode, Url};
use crazy_games::{generate, get_user_token, GenerateError};
use serde::{Deserialize, Serialize};
use common::headers::get_browser_headers;
use tracing::info;
use handlers::miniblox::on_acc_generated;
use proxy_plus::random_proxy;

pub const MINIBLOX_GAME_ID: &str = "22556";
pub const MINIBLOX_IFRAME_URL: &str = "https://miniblox.online";
pub const DEFAULT_CRAZY_GAMES_PASSWORD: &str = "";

/// a Miniblox account.
pub struct Account {
	/// The name of this account
	pub name: String,
	/// The session_v1 token of this account.
	pub session: String,
}

pub struct CrazyGamesCreationOptions {
	pub name: String,
	pub password: String
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SignupBody {
	username: String,
	r#type: String,
	token: String,
	password: String,
	invite_code: Option<String>,
	nonce: String,
	ctree: String
}

#[derive(Deserialize)]
struct R {
	session: String
}

#[derive(Debug)]
pub enum CreateError {
	Reqwest(reqwest::Error),
	/// (status code, request body)
	Server((StatusCode, String))
}

impl From<reqwest::Error> for CreateError {
	fn from(e: reqwest::Error) -> Self { CreateError::Reqwest(e) }
}

pub async fn create_with_token<N: Into<String>, T: Into<String>>(
	name: N,
	token: T
) -> Result<Account, CreateError> {
	let name = name.into();
	let token = token.into();
	let u: Url = random_proxy().await.into();
	let px = Proxy::all(u)?;

	let cl = Client::builder()
		.proxy(px)
		.build()
		.expect("Failed to build client");

	let res = cl.post("https://session.coolmathblox.ca/accounts/signup")
		.headers(get_browser_headers())
		.json(&SignupBody {
			username: name.clone(),
			r#type: "crazygames".into(),
			token,
			password: DEFAULT_CRAZY_GAMES_PASSWORD.into(),
			ctree: "0.7".into(),
			invite_code: None,
			nonce: "proof?".into()
		})
		.send()
		.await?;

	// If the response is a success, it's JSON. Otherwise, it's text containing the error message.
	if res.status().is_success() {
		let json = res.json::<R>().await.expect("Failed to read signup response JSON");
		let session = json.session;
		tokio::spawn(on_acc_generated(session.clone(), name.clone()));

		Ok(Account {
			name,
			session,
		})
	} else {
		Err(CreateError::Server((res.status(), res.text().await?)))
	}
}

#[derive(Debug)]
pub enum ExtendedCreateError {
	Normal(CreateError),
	CrazyGamesGenerateFail(GenerateError)
}

impl From<CreateError> for ExtendedCreateError {
	fn from(value: CreateError) -> Self { ExtendedCreateError::Normal(value) }
}
impl From<GenerateError> for ExtendedCreateError {
	fn from(value: GenerateError) -> Self { ExtendedCreateError::CrazyGamesGenerateFail(value) }
}

pub async fn create(
	name: String,
	options: CrazyGamesCreationOptions
) -> Result<Account, ExtendedCreateError> {
	info!("Creating account {name}:");
	let opt = &options;
	let acc = &generate(opt.name.clone(), opt.password.clone()).await?;
	let token = get_user_token(
		acc.tokens.id_token.clone(),
		MINIBLOX_GAME_ID.into(),
		Some(MINIBLOX_IFRAME_URL.into())
	).await;
	create_with_token(name, token.0).await.map_err(Into::into)
}
