use std::fmt::Display;
use url::Url;
use crate::common::log_to_console;

pub fn send_to_webhook(token: String, name: String, url: Url) {
}

pub fn on_acc_generated<T: Display, N: Display>(token: T, name: N) {
    log_to_console(&name, &token);
}