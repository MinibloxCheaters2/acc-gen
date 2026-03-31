use reqwest::{Client, ClientBuilder, Proxy, Url};
use common::reqwest_client::get_client_builder;

pub async fn proxy_client_builder(proxy: Url) -> Result<ClientBuilder, reqwest::Error> {
    let px = Proxy::all(proxy)?;
    Ok(get_client_builder().proxy(px))
}

pub async fn proxy_client(proxy: Url) -> Result<Client, reqwest::Error> {
    proxy_client_builder(proxy).await?.build()
}