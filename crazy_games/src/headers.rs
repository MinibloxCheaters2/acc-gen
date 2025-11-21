use crate::constants::{CLIENT_VERSION, FIREBASE_GMPID, LOCALE};
use common::header_builder::HeaderMapBuilder;
use reqwest::header::HeaderMap;
use std::sync::OnceLock;

static FIREBASE_HEADERS: OnceLock<HeaderMap> = OnceLock::new();

pub fn get_firebase_headers() -> HeaderMap {
	FIREBASE_HEADERS
		.get_or_init(|| {
			HeaderMapBuilder::new()
				.add_static("x-client-version", CLIENT_VERSION)
				.add_static("x-firebase-gmpid", FIREBASE_GMPID)
				.add_static("x-firebase-locale", LOCALE)
				.build()
		})
		.clone()
}
