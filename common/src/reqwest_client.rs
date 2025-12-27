pub use reqwest::Client;
use reqwest::{ClientBuilder, Proxy};
use crate::debugging::DEBUG;

/// Gets a client that is optionally routed
/// through a local proxy and ignores invalid TLS certificates
/// if [DEBUG] is enabled.
pub fn get_client() -> Client {
    get_client_builder().build().unwrap()
}

/// Gets a client builder that is optionally routed
/// through a local proxy and ignores invalid TLS certificates
/// if [DEBUG] is enabled.
pub fn get_client_builder() -> ClientBuilder {
    let b = Client::builder();
    if DEBUG {
        return b
            .proxy(Proxy::all("http://localhost:8080").unwrap())
            .danger_accept_invalid_certs(true)
    }
    b
}