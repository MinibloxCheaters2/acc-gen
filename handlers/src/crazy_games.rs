use tracing::info;

#[allow(unused_variables)]
pub fn on_account_generated(
	username: &String,
	email: &String,
	password: &String,
	refresh_token: &str,
) {
	info!("Generated CRAZY GAMES account: {username} ({email}:{password})")
}
