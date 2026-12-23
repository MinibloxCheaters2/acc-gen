use cg_token_pool::TokenPool;
use colored::Colorize;
use common::debugging::DEBUG;
use common::format_random::format_random;
use common::logging::init_logger;
use config::generator::INTERVAL;
use config::miniblox::USERNAME_FORMAT as MB_FMT;
use miniblox::create_with_token;
use std::sync::Arc;
use tokio::signal::ctrl_c;
use tokio::sync::Semaphore;
use tokio::time::interval;
use tracing::{error, warn};

/// the color is grabbed from the color of the theme-color meta from the miniblox page
const MINIBLOX_COLOR: (u8, u8, u8) = (96, 69, 160);

async fn run(tp: &TokenPool) {
	let r = format_random(MB_FMT);
	let token = tp.get_token().await;
	let acc = create_with_token(r, token).await;
	if let Err(e) = acc {
		error!("Failed to generate account: {e:#?}");
	}
}

#[tokio::main(flavor = "multi_thread")]
async fn main() {
	init_logger();
	eprintln!(
		"{} account {} REWRITE!",
		"Miniblox".custom_color(MINIBLOX_COLOR).bold(),
		"generator".green().bold()
	);
	if DEBUG {
		warn!("Debug mode is ENABLED!");
		warn!(
			"certificates will be IGNORED and non-miniblox traffic will be proxied via https://localhost:8080"
		);
		warn!("You can disable it in [path to account gen]/common/debugging.rs");
		warn!("and change `const DEBUG: bool = true;` to `const DEBUG: bool = false;`")
	}
	let mut int = interval(INTERVAL);
	let tp = TokenPool::new();
	let semaphore = Arc::new(Semaphore::new(10));
	loop {
		tokio::select! {
			_ = int.tick() => {
				let tp = tp.clone();
				let sem = semaphore.clone();

				tokio::spawn(async move {
					let _permit = sem.acquire().await.unwrap();
					run(&tp).await;
				});
			}
			_ = ctrl_c() => break,
		}
	}
}
