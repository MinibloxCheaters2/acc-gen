use common::logging::info;

pub fn on_account_generated(email: &String, password: &String, refresh_token: &String) {
    info!("Generated: {email}:{password} (email:password), refresh token: {refresh_token}");
}
