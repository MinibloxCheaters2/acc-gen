use colored::Colorize;
use common::logging::init_logger;
use miniblox::{create, create_with_token, CrazyGamesCreationOptions};
use tokio::signal::ctrl_c;
use tokio::time::interval;
use tracing::error;
use common::format_random::format_random;
use common::password::generate_password;
use config::miniblox::USERNAME_FORMAT as MB_FMT;
use config::crazy_games::PASSWORD_GEN_CONFIG;
use config::generator::INTERVAL;
use cg_token_pool::TokenPool;

/// the color is grabbed from the color of the theme-color meta from the miniblox page
const MINIBLOX_COLOR: (u8, u8, u8) = (96, 69, 160);

async fn run(tp: &TokenPool) {
	let r = format_random(MB_FMT);
	let token = tp.get_token().await;
	let acc = create_with_token(r, token).await;
	if let Err(_) = acc {
		error!("Failed to generate account!");
	}
}

#[tokio::main]
async fn main() {
	init_logger();
	eprintln!(
		"{} account {} REWRITE!",
		"Miniblox".custom_color(MINIBLOX_COLOR).bold(),
		"generator".green().bold()
	);
	let mut int = interval(INTERVAL);
	let tp = TokenPool::new();
	loop {
		tokio::select! {
			_ = int.tick() => { run(&tp).await; }
			_ = ctrl_c() => break,
		}
	}
}
