mod hardcoded;

use std::sync::OnceLock;
use conglomerate::{get_proxies, Proxy};
use crate::hardcoded::EXTRA_PROXIES;

pub async fn proxies() -> Vec<Proxy> {
    let mut px = get_proxies().await;
    px.extend_from_slice(&EXTRA_PROXIES);
    px
}

static PROXIES: OnceLock<Vec<Proxy>> = OnceLock::new();

async fn get_or_init_proxies<'a>() -> &'a Vec<Proxy> {
    let px_o = PROXIES.get();
    if let None = px_o {
        let v = proxies().await;
        PROXIES.get_or_init(|| v);
    }
    PROXIES.get().expect("We initialized the proxies earlier")
}

use std::sync::atomic::{AtomicUsize, Ordering};

static PROXY_INDEX: AtomicUsize = AtomicUsize::new(0);

pub async fn random_proxy() -> Proxy {
    let proxies = get_or_init_proxies().await;
    let len = proxies.len();

    // If there's only one proxy (or none), just return it without counter overhead
    if len <= 1 {
        return proxies[0].clone();
    }

    // Atomically increment and get the previous value
    let index = PROXY_INDEX.fetch_add(1, Ordering::Relaxed);

    if index > (len - 1) {
        PROXY_INDEX.store(0, Ordering::Relaxed);
    }

    println!("idx: {index}");

    // Wrap around using modulo
    proxies[index].clone()
}