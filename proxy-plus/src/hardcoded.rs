use std::sync::LazyLock;
use proxy_types::Proxy;


pub const EXTRA_HTTP_PROXIES: [&str; 5] = [
    // 1VPN
    "https://a2epfq5ugq0u:ptkx3fqg6v7n@netherlands-free-https-1.weathercloudapp.com:443",
    // "https://a2epfq5ugq0u:ptkx3fqg6v7n@usa-west-free-https-2.cloudquickcdn.com:443",
    "https://a2epfq5ugq0u:ptkx3fqg6v7n@netherlands-free-https-2.cloudquickcdn.com:443",
    // "https://a2epfq5ugq0u:ptkx3fqg6v7n@singapore-free-https-1.weathercloudapp.com:443",
    // "https://a2epfq5ugq0u:ptkx3fqg6v7n@usa-west-free-https-1.weathercloudapp.com:443",
    // VPNly
    "https://openproxy:685ce62bfdf0d359@us-hub.freeruproxy.ink:443",
    // "https://openproxy:7a379d234cd89887@de-hub.freeruproxy.ink:443",
    "https://openproxy:abc21f3a79de33dc@fr-hub.freeruproxy.ink:443",
    "https://openproxy:2ad5c3cece9f19f6@nl-hub.freeruproxy.ink:443",
];

pub static EXTRA_PROXIES: LazyLock<Vec<Proxy>> = LazyLock::new(|| {
    EXTRA_HTTP_PROXIES
        .map(|a| a.parse::<Proxy>().expect("EXTRA_HTTP_PROXIES should parse into Proxy"))
        .to_vec()
});
