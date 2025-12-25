//! Miniblox Account Gen (API Server)
//! An API server that users can self-host which will run on a port defined by the user.
//! (which defaults to 8000)
//! the API routes each get their own version.
use axum::{
	routing::get,
	Router, Json,
	response::IntoResponse,
	http::StatusCode,
};
use axum::routing::head;
use serde_json::{json, Value};
use tokio::net::TcpListener;
use tower_http::cors::CorsLayer;
use config::{
	crazy_games::USERNAME_FORMAT as CG_FMT, miniblox::USERNAME_FORMAT as MB_FMT,
	crazy_games::PASSWORD_GEN_CONFIG, api_server::PORT
};
use common::format_random::format_random;
use common::password::generate_password;
use config::crazy_games::EMAIL_FORMAT;
use crazy_games::{generate, Account};
use miniblox::{create, CrazyGamesCreationOptions};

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
async fn generate_miniblox_v1() -> impl IntoResponse {
	let data = create(format_random(MB_FMT), CrazyGamesCreationOptions {
		name: format_random(CG_FMT),
		password: generate_password(PASSWORD_GEN_CONFIG),
		email: format_random(EMAIL_FORMAT)
	}).await;

	let response = if let Ok(acc) = data {
		let body = json!({
        "name": acc.name,
        "session": acc.session
    });
		(StatusCode::CREATED, Json(body))
	} else {
		(StatusCode::INTERNAL_SERVER_ERROR, Json(json!({})))
	};

	response
}

async fn gen_crazy_games() -> Account {
	generate(
		format_random(CG_FMT),
		format_random(EMAIL_FORMAT),
		generate_password(PASSWORD_GEN_CONFIG),
	).await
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
	let d = gen_crazy_games().await;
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
	let d = gen_crazy_games().await;
	respond(json!({
		"email": d.email,
		"password": d.password,
		"tokens": {
			"id_token": d.tokens.id_token,
			"id_token_expires_at": d.tokens.id_token_expires_at,
			"refresh_token": d.tokens.refresh_token,
		}
	})).await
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
/// > Do NOT use this for detecting if the API server is running,
/// > use /v1/test.
/// > This WILL change without incrementing the version number,
/// > as it is currently a stub endpoint.
///
/// An endpoint which gives data about this account gen instance (it currently just returns **204 NO_CONTENT**).
/// TODO: what should this return? please tell me in the discussions
async fn meta_v1() -> impl IntoResponse {
	StatusCode::NO_CONTENT
}

#[tokio::main]
async fn main() {
	let app = Router::new()
		// old alias for supporting the REALLY legacy (pre-Rust rewrite) account generator
		.route("/generate", get(generate_miniblox_v1))
		.route("/v1/generate/miniblox", get(generate_miniblox_v1))
		.route("/v1/generate/crazygames", get(generate_crazygames_v1))
		.route("/v2/generate/crazygames", get(generate_crazygames_v2))
		// .route("/v2/generate/miniblox", get(generate_miniblox_v2))
		// .route("/v3/generate/crazygames", get(generate_crazygames_v3))
		// "meta" routes that don't do or modify anything
		.route("/v1/test", head(test_v1))
		// .route("/v1/meta", get(meta_v1))
		.layer(CorsLayer::permissive());

	println!("🚀 Listening on http://localhost:{PORT}");
	let listener = TcpListener::bind(format!("0.0.0.0:{}", PORT)).await.unwrap();
	axum::serve(listener, app).await.unwrap();
}