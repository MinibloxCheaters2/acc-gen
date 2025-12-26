use crate::common::log_to_console;

pub fn on_account_generated(email: &String, password: &String, refresh_token: &String) {
    log_to_console(email, password);
}
