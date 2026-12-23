use proxy_plus::{Proxy, get_or_init_proxies};
use std::sync::atomic::{AtomicUsize, Ordering};

static PROXY_INDEX: AtomicUsize = AtomicUsize::new(0);

pub async fn random_proxy() -> Proxy {
	let proxies = get_or_init_proxies().await;
	let len = proxies.len();

	if len <= 1 {
		return proxies[0].clone();
	}

	// Atomically increment and get the previous value
	let index = PROXY_INDEX.fetch_add(1, Ordering::Relaxed);

	if index >= (len - 1) {
		PROXY_INDEX.store(0, Ordering::SeqCst);
	}

	proxies[index % len].clone()
}
