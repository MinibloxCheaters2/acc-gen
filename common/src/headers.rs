use std::sync::OnceLock;
use reqwest::header::HeaderMap;
use crate::header_builder::HeaderMapBuilder;

static FIREBASE_HEADERS: OnceLock<HeaderMap> = OnceLock::new();
static SEC_HEADERS: OnceLock<HeaderMap> = OnceLock::new();
static BROWSER_HEADERS: OnceLock<HeaderMap> = OnceLock::new();

pub fn get_sec_headers() -> HeaderMap {
	SEC_HEADERS
		.get_or_init(|| {
			HeaderMapBuilder::new()
				.add_static("sec-ch-ua", r#""Not=A?Brand";v="24", "Chromium";v="140""#)
				.add_static("sec-ch-ua-mobile", "?0")
				.add_static("sec-ch-ua-platform", r#""Linux""#)
				.add_static("sec-fetch-dest", "empty")
				.add_static("sec-fetch-mode", "cors")
				.add_static("sec-fetch-site", "cross-site")
				.build()
		})
		.clone()
}

pub fn get_browser_headers() -> HeaderMap {
	BROWSER_HEADERS
		.get_or_init(|| {
			HeaderMapBuilder::new()
				.extend(get_sec_headers())
				.add_static("accept", "*/*")
				.add_static("accept-language", "en-US,en;q=0.9")
				.add_static("priority", "u=1, i")
				.build()
		})
		.clone()
}
