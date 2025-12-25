use url::Url;
use common::logging::info;

pub fn log_to_console(name: &String, token: &String) {
    info!("{token} ({name}) generated.");
}

pub fn send_to_webhook(url: Url) {

}