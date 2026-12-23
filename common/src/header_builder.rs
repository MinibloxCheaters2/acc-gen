use reqwest::header::{HeaderMap, HeaderName, HeaderValue};

#[derive(Clone)]
pub struct HeaderMapBuilder {
	headers: HeaderMap,
}

impl From<HeaderMapBuilder> for HeaderMap {
	fn from(value: HeaderMapBuilder) -> Self {
		value.headers
	}
}

impl HeaderMapBuilder {
	pub fn new() -> Self {
		Self {
			headers: HeaderMap::new(),
		}
	}

	// Most common case: static keys and values
	pub fn add_static(self, key: &'static str, value: &'static str) -> Self {
		self.add(key, HeaderValue::from_static(value))
	}

	// General case
	pub fn add<K, V>(mut self, key: K, value: V) -> Self
	where
		HeaderName: TryFrom<K>,
		HeaderValue: TryFrom<V>,
		K: reqwest::header::IntoHeaderName,
		V: Into<HeaderValue>,
	{
		let _ = self.headers.try_append(key, value.into());
		self
	}

	// Import another HeaderMap (by value = move, very efficient)
	pub fn extend(mut self, other: HeaderMap) -> Self {
		self.headers.extend(other);
		self
	}

	// Import by reference (if you want to reuse the source)
	pub fn extend_ref(mut self, other: &HeaderMap) -> Self {
		self.headers.extend(other.clone());
		self
	}

	pub fn build(self) -> HeaderMap {
		self.headers
	}
}
impl Default for HeaderMapBuilder {
	fn default() -> Self {
		Self::new()
	}
}
