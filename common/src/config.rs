use std::collections::HashMap;
// myapp-config/src/lib.rs
use config::{Config, ConfigError, Environment, File};
use serde::{Deserialize, Serialize}; // ← need Serialize too!

pub trait Configurable: for<'de> Deserialize<'de> + Serialize + Send + Sync + 'static {
	fn name() -> &'static str;
	fn default() -> Self;
}

pub struct ConfigBuilder {
	inner: config::ConfigBuilder<config::builder::DefaultState>,
}

impl Default for ConfigBuilder {
	fn default() -> Self {
		Self {
			inner: Config::builder(),
		}
	}
}
fn json_to_config_value(v: &serde_json::Value) -> config::Value {
	use config::ValueKind::*;
	let kind = match v {
		serde_json::Value::Bool(b) => Boolean(*b),
		serde_json::Value::Number(n) => {
			if let Some(i) = n.as_i64() {
				I64(i)
			} else {
				Float(n.as_f64().unwrap())
			}
		}
		serde_json::Value::String(s) => String(s.clone()),
		serde_json::Value::Array(arr) => {
			let vec: Vec<_> = arr.iter().map(json_to_config_value).collect();
			vec.into()
		}
		serde_json::Value::Object(obj) => {
			let table: HashMap<_, _> = obj
				.iter()
				.map(|(k, v)| (k.clone(), json_to_config_value(v)))
				.collect();
			Table(table)
		}
		serde_json::Value::Null => Nil,
	};
	config::Value::new(None, kind)
}
impl ConfigBuilder {
	pub fn new() -> Self {
		Self::default()
	}

	/// Register a module that implements Configurable
	pub fn with<T>(mut self) -> Self
	where
		T: Configurable + serde::Serialize,
	{
		let section = T::name();
		let defaults = T::default();

		let json_value = serde_json::to_value(&defaults)
			.expect("default config must be serializable");
		let config_value = json_to_config_value(&json_value);

		self.inner = self.inner
			.set_default(section, config_value)
			.expect("failed to set default section");
		self
	}

	/// Add file + env sources exactly once
	pub fn sources(mut self) -> Self {
		self.inner = self.inner
			.add_source(File::with_name("config").required(false))
			.add_source(File::with_name("config.local").required(false))
			// Correct method names in config 0.14
			.add_source(
				Environment::with_prefix("MYAPP")
					.separator("__")          // MYAPP__server__host
					.prefix_separator("__"), // allows MYAPP__server__host (old ignore_prefix behavior)
			);

		self
	}

	pub fn build(self) -> Result<Config, ConfigError> {
		self.inner.build()
	}
}