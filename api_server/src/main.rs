use axum::{
	routing::get,
	Router, Json,
	response::IntoResponse,
	http::StatusCode,
};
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

async fn generate_miniblox_v1() -> impl IntoResponse {
	let data = create(MB_FMT.into(), CrazyGamesCreationOptions {
		name: format_random(CG_FMT),
		password: generate_password(PASSWORD_GEN_CONFIG),
		email: format_random(EMAIL_FORMAT)
	}).await;
	if let Ok(acc) = data {
		respond(json!({
			"name": acc.name,
			"session": acc.session
		})).await
	} else {
		panic!("idk how to fix the code below but uh it failed making a miniblox account")
		// respond_with_status(StatusCode::INTERNAL_SERVER_ERROR, json!({}))
	}
}

async fn gen_crazy_games() -> Account {
	return generate(
		format_random(CG_FMT),
		format_random(EMAIL_FORMAT),
		generate_password(PASSWORD_GEN_CONFIG),
	).await;
}

async fn generate_crazygames_v1() -> impl IntoResponse {
	let d = gen_crazy_games().await;
	let response = json!({
        "email": d.email,
        "password": d.password,
        "idToken": d.tokens.id_token
    });
	respond(response).await
}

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

#[tokio::main]
async fn main() {
	let app = Router::new()
		.route("/generate", get(generate_miniblox_v1))
		.route("/v1/generate/miniblox", get(generate_miniblox_v1))
		.route("/v1/generate/crazygames", get(generate_crazygames_v1))
		.route("/v2/generate/crazygames", get(generate_crazygames_v2))
		.layer(CorsLayer::permissive());

	println!("🚀 Listening on http://localhost:{PORT}");
	let listener = TcpListener::bind(format!("0.0.0.0:{}", PORT)).await.unwrap();
	axum::serve(listener, app).await.unwrap();
}