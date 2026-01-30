mod hardcoded;

use std::sync::OnceLock;
use pxscrape_conglomerate::get_proxies;
pub use proxy_types::Proxy;
use crate::hardcoded::EXTRA_PROXIES;

pub async fn proxies() -> Vec<Proxy> {
    let mut px = get_proxies().await;
    px.extend_from_slice(&EXTRA_PROXIES);
    px
}

static PROXIES: OnceLock<Vec<Proxy>> = OnceLock::new();

pub async fn get_or_init_proxies<'a>() -> &'a Vec<Proxy> {
    let px_o = PROXIES.get();
    if px_o.is_none() {
        let v = proxies().await;
        PROXIES.get_or_init(|| v);
    }
    PROXIES.get().expect("We initialized the proxies earlier")
}