use reqwest::{IntoUrl, Url};
use crate::constants::KEY;

pub fn url_with_key_param(mut u: Url) -> Url {
    u.query_pairs_mut().append_pair("key", KEY);
    u
}

pub fn u<T: IntoUrl>(u: T) -> Url {
    url_with_key_param(u.into_url().expect("Given invalid URL!"))
}