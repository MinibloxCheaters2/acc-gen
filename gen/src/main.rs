use colored::Colorize;
use common::logging::*;
use miniblox::{create, CrazyGamesCreationOptions};
use tokio::signal::ctrl_c;
use tokio::time::interval;
use common::format_random::format_random;
use common::password::generate_password;
use config::{miniblox::USERNAME_FORMAT as MB_FMT, crazy_games::USERNAME_FORMAT as CG_FMT};
use config::crazy_games::{EMAIL_FORMAT, PASSWORD_GEN_CONFIG};
use config::r#gen::INTERVAL;

/// the color is grabbed from the color of the theme-color meta from the miniblox page
const MINIBLOX_COLOR: (u8, u8, u8) = (96, 69, 160);

async fn run() {
	let r = format_random(MB_FMT);
	let acc = create(r, CrazyGamesCreationOptions {
		name: format_random(CG_FMT),
		email: format_random(EMAIL_FORMAT),
		password: generate_password(PASSWORD_GEN_CONFIG).into()
	}).await;
	if let Ok(a) = acc {
		info!("{} ({}) generated.", a.session, a.name);
	} else {
		error!("Failed to generate account.");
	}
}

#[tokio::main]
async fn main() {
	init_logger().expect("Failed to initialize logger");
	info!(
		"{} account {} REWRITE!",
		"Miniblox".custom_color(MINIBLOX_COLOR).bold(),
		"generator".green().bold()
	);
	let mut int = interval(INTERVAL);
	loop {
		tokio::select! {
			_ = int.tick() => { run().await; }
			_ = ctrl_c() => break,
		}
	}
}
