use std::fmt::Display;
use tracing::info;

pub fn log_to_console<N: Display, T: Display>(name: N, token: T) {
    info!("{token} ({name}) generated.");
}
