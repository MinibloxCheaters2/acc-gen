mod password;
use std::time::Duration;
use colored::Colorize;
use rand::{rng, Rng};
use rand::distr::Alphanumeric;
use common::logging::{info, init_logger};
use miniblox::{create, CrazyGamesCreationOptions};
use common::config::{ConfigBuilder, Configurable};
use serde::{Deserialize, Serialize};
use tokio::signal::ctrl_c;
use tokio::time::interval;
use crate::password::{generate_password};

#[derive(Serialize, Deserialize)]
struct GeneratorConfig {
	interval: Duration
}

impl Configurable for GeneratorConfig {
	fn name() -> &'static str {
		"generator"
	}
	fn default() -> Self {
		Self {
			interval: Duration::from_secs(5)
		}
	}
}

/// Blazing-fast version — no regex, no allocations during parsing
fn format_random(input: &str) -> String {
	let mut result = String::with_capacity(input.len() * 2); // rough upper bound
	let mut chars = input.chars().peekable();
	let mut rng = rng();

	while let Some(c) = chars.next() {
		if c == 'R' && chars.peek() == Some(&'$') {
			// Consume the '$'
			chars.next();

			// Parse the number manually
			let mut len: usize = 0;
			let mut has_digits = false;

			while let Some(&d) = chars.peek() {
				if let Some(digit) = d.to_digit(10) {
					chars.next();
					has_digits = true;
					len = len * 10 + digit as usize;
					// Optional: protect against insane values
					if len > 4096 { len = 4096; }
				} else {
					break;
				}
			}

			if has_digits && len > 0 {
				// Generate exactly `len` random alphanumeric chars
				result.extend(
					(&mut rng)
						.sample_iter(Alphanumeric)
						.take(len)
						.map(char::from),
				);
			} else {
				// Invalid format like "R$" or "R$abc" → keep literal
				result.push('R');
				result.push('$');
			}
		} else {
			result.push(c);
		}
	}

	result
}

async fn run() {
	let r = format_random("Vector.R$4");
	let acc = create(r, CrazyGamesCreationOptions {
		name: format_random("AccountGenerator.R$4"),
		email: format_random("miniblox-acc-gen-new+R$67@gmail.com"),
		password: generate_password(None).into()
	}).await;
	if let Ok(a) = acc {
		info!("{} ({}) generated.", a.session, a.name);
	} else {
		info!("Failed to generate account.");
	}
}

#[tokio::main]
async fn main() {
	let cfg = ConfigBuilder::new()
		.with::<GeneratorConfig>()
		.sources()
		.build()
		.expect("Failed to build config");
	let gen_config = cfg
		.get::<GeneratorConfig>("generator")
		.expect("Failed to get generator config");
	init_logger().expect("Failed to initialize logger");
	info!(
		"{} account {} REWRITE!",
		// the color is grabbed from the color of the theme-color meta from the miniblox page
		"Miniblox".custom_color((96, 69, 160)).bold(),
		"generator".green().bold()
	);
	let mut int = interval(gen_config.interval);
	loop {
		tokio::select! {
			_ = int.tick() => { run().await; }
			_ = ctrl_c() => break,
		}
	}
}
