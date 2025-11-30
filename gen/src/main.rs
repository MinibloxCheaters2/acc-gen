mod password;

use colored::Colorize;
use common::logging::{info, init_logger};
use miniblox::{create, CrazyGamesCreationOptions};
use tokio::signal::ctrl_c;
use tokio::time::interval;
use crate::password::{generate_password};
use config::{miniblox::USERNAME_FORMAT as MB_FMT, crazy_games::USERNAME_FORMAT as CG_FMT};


async fn run() {
	let r = format_random(MB_FMT);
	let acc = create(r, CrazyGamesCreationOptions {
		name: format_random(CG_FMT),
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
