//! # Miniblox Account Gen (API Server)
//!
//! An API server that users can self-host which will run on a port defined by the user.
//! (which defaults to 8000)
//! the /v{x} routes aren't grouped, each route is versioned on its own.

use std::sync::Arc;
use axum::routing::head;
use axum::{Json, Router, http::StatusCode, response::IntoResponse, routing::get};
use axum::extract::State;
use common::{format_random::format_random, logging::init_logger, password::generate_password};
use config::{
	api_server::PORT, crazy_games::PASSWORD_GEN_CONFIG, crazy_games::USERNAME_FORMAT as CG_FMT,
	miniblox::USERNAME_FORMAT as MB_FMT,
};
use crazy_games::{Account, GenerateError, generate};
use miniblox::create_with_token;
use serde_json::{Value, json};
use tokio::net::TcpListener;
use tower_http::cors::CorsLayer;
use tracing::{error, info};
use cg_token_pool::TokenPool;
use config::api_server::REBROADCAST_TO_OLD_PORT;

#[derive(Clone)]
struct AppState {
	token_pool: Arc<TokenPool>,
}

async fn respond(b: Value) -> impl IntoResponse {
	respond_with_status(StatusCode::CREATED, b).await
}

async fn respond_with_status(sc: StatusCode, b: Value) -> impl IntoResponse {
	(sc, Json(b))
}

/// # GET (/generate, /v1/generate/miniblox)
///
/// Generates a Miniblox account and returns it.
/// If an error happens, an internal server error is returned with an empty body.
/// V2 will later on add data so you can show the user what happened.
// #[deprecated(note = "replaced by /v2/generate/miniblox")]
async fn generate_miniblox_v1(State(state): State<AppState>) -> (StatusCode, Json<Value>) {
	let username = format_random(MB_FMT);
	// let cg_name = format_random(CG_FMT);
	// let password = generate_password(PASSWORD_GEN_CONFIG);
	let data = create_with_token(
		username,
		state.token_pool.get_token().await
	)
	.await;

	match data {
		Ok(acc) => {
			let body = json!({
				"name": acc.name,
				"session": acc.session
			});
			(StatusCode::CREATED, Json(body))
		}
		Err(e) => {
			error!("Failed to generate account: {e:#?}");
			(StatusCode::INTERNAL_SERVER_ERROR, Json(json!({})))
		}
	}
}

async fn gen_crazy_games_v1() -> Account {
	generate(
		format_random(CG_FMT),
		generate_password(PASSWORD_GEN_CONFIG),
	)
	.await
	.expect("Failed to generate crazy games account")
}

async fn gen_crazy_games_v2() -> Result<Account, GenerateError> {
	generate(
		format_random(CG_FMT),
		generate_password(PASSWORD_GEN_CONFIG),
	)
	.await
}

/// # GET /v1/generate/crazygames
///
/// > [!IMPORTANT]
/// > Superseded by /v2/generate/crazygames,
/// > which provides a refresh token and the time that the ID token expires at.
///
/// Generates a CrazyGames account in the v1 response format:
/// ```rs
/// struct V1GenerateCrazyGames {
/// 	/// The email of the generated crazy games account
/// 	email: String,
/// 	/// The password of the generated crazy games account
/// 	password: String,
/// 	/// The ID token of the generated crazy games account (Google identity toolkit ID token),
/// 	/// This expires after a ~1 hour.
/// 	#[serde(rename = "idToken")]
/// 	id_token: String,
/// }
/// ```
async fn generate_crazygames_v1() -> impl IntoResponse {
	let d = gen_crazy_games_v1().await;
	let response = json!({
		"email": d.email,
		"password": d.password,
		"idToken": d.tokens.id_token
	});
	respond(response).await
}

/// # GET /v2/generate/crazygames
///
/// Generates a crazygames account in the v2 response format:
/// ```rs
/// pub struct Tokens {
/// 	id_token: String,
/// 	id_token_expires_at: i64,
/// 	refresh_token: String
/// }
/// pub struct V2GenerateCrazyGames {
/// 	email: String,
/// 	password: String,
/// 	tokens: Tokens
/// }
/// ```
async fn generate_crazygames_v2() -> impl IntoResponse {
	let d = gen_crazy_games_v1().await;
	respond(json!({
		"email": d.email,
		"password": d.password,
		"tokens": {
			"idToken": d.tokens.id_token,
			"idTokenExpiresAt": d.tokens.id_token_expires_at,
			"refreshToken": d.tokens.refresh_token,
		}
	}))
	.await
}

async fn generate_crazygames_v3() -> impl IntoResponse {
	let r = gen_crazy_games_v2().await;
	match r {
		Ok(acc) => {
			respond(json!({
				"status": "success",
				"account": {
					"email": acc.email,
					"password": acc.password,
					"tokens": {
						"id_token": acc.tokens.id_token,
						"id_token_expires_at": acc.tokens.id_token_expires_at,
						"refresh_token": acc.tokens.refresh_token,
					}
				},
			}))
			.await
		}
		Err(e) => {
			respond(json!({
				"status": "error",
				"error": format!("{e:#?}")
			})).await
		}
	}
}

/// # HEAD /v1/test
///
/// An endpoint which simply returns HTTP 204 No Content.
/// You can use it for e.g. checking if the API server is running.
async fn test_v1() -> impl IntoResponse {
	StatusCode::NO_CONTENT
}

/// # GET /v1/meta
///
/// > [!IMPORTANT]
/// > Do NOT use this for detecting if the API server is running or etc,
/// > use /v1/test.
/// > This WILL change without incrementing the version number,
/// > as it is currently a stub endpoint.
///
/// An endpoint which gives data about this account generator instance (it currently just returns **204 NO_CONTENT**).
/// TODO: what should this return? please tell me in the discussions
async fn meta_v1() -> impl IntoResponse {
	StatusCode::NO_CONTENT
}

// const OLD_PORT: u16 = 8000;

#[tokio::main]
async fn main() {
	init_logger();

	let state = AppState {
		token_pool: Arc::new(TokenPool::new()),
	};

	let app = Router::new()
		// old alias for supporting the REALLY legacy (pre-Rust rewrite) account generator
		.route("/generate", get(generate_miniblox_v1))
		.route("/v1/generate/miniblox", get(generate_miniblox_v1))
		.route("/v1/generate/crazygames", get(generate_crazygames_v1))
		.route("/v2/generate/crazygames", get(generate_crazygames_v2))
		// .route("/v2/generate/miniblox", get(generate_miniblox_v2))
		.route("/v3/generate/crazygames", get(generate_crazygames_v3))
		// "meta" routes that don't do or modify anything
		.route("/v1/test", head(test_v1))
		// .route("/v1/meta/configs", get(meta_v1))
		.route("/v1/meta", get(meta_v1))
		.layer(CorsLayer::permissive())
		.with_state(state);

	info!("🚀 Listening on http://localhost:{PORT}");

	let listener = TcpListener::bind(format!("0.0.0.0:{}", PORT))
		.await
		.unwrap();

	axum::serve(listener, app.clone()).await.unwrap();
}
