use reqwest::{Client, ClientBuilder, Proxy, Url};
use common::proxy::random_proxy;
use common::reqwest_client::get_client_builder;

pub async fn proxy_client_builder() -> Result<ClientBuilder, reqwest::Error> {
    let u: Url = random_proxy().await.into();
    let px = Proxy::all(u)?;
    Ok(get_client_builder().proxy(px))
}

pub async fn proxy_client() -> Result<Client, reqwest::Error> {
    proxy_client_builder().await?.build()
}