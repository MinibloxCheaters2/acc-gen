use tracing::info;

pub fn on_account_generated(username: &String, email: &String, password: &String, refresh_token: &String) {
    info!("Generated CRAZY GAMES account: {username} ({email}:{password})")
}
