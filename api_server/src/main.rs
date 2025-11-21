use axum::{
	routing::get,
	Router, Json,
	response::IntoResponse,
	http::StatusCode,
};
// use serde_json::json;
use tokio::net::TcpListener;
use tower_http::cors::CorsLayer;
// use crazy_games::generate;
// use miniblox::create;

async fn respond(json_body: serde_json::Value) -> impl IntoResponse {
	(StatusCode::CREATED, Json(json_body))
}

async fn generate_miniblox_v1() -> impl IntoResponse {
	todo!("Implement (GenerateMinibloxV1)");
	()
	// let data = create().await;
	// respond(data).await
}

async fn generate_crazygames_v1() -> impl IntoResponse {
	todo!("Implement (GenerateCrazyGamesV1)");
	()
	// let d = generate().await;
	// let response = json!({
    //     "email": d["email"],
    //     "password": d["password"],
    //     "idToken": d["tokens"]["idToken"]
    // });
	// respond(response).await
}

async fn generate_crazygames_v2() -> impl IntoResponse {
	todo!("Implement (GenerateCrazyGamesV2)");
	()
	// let d = create_account().await;
	// respond(d).await
}

#[tokio::main]
async fn main() {
	let app = Router::new()
		.route("/generate", get(generate_miniblox_v1))
		.route("/v1/generate/miniblox", get(generate_miniblox_v1))
		.route("/v1/generate/crazygames", get(generate_crazygames_v1))
		.route("/v2/generate/crazygames", get(generate_crazygames_v2))
		.layer(CorsLayer::permissive()); // exact equivalent of oakCors({ origin: true })

	println!("🚀 Listening on http://localhost:8000");
	let listener = TcpListener::bind("0.0.0.0:8000").await.unwrap();
	axum::serve(listener, app).await.unwrap();
}