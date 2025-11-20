use common::logging::{init_logger, info};
use miniblox::create;
use colored::Colorize;

#[tokio::main]
async fn main() {
    init_logger().expect("Failed to initialize logger");
    info!("{} account {} REWRITE!", "Miniblox".custom_color(
        (96, 71, 159)
    ).bold(), "generator".green().bold());
    create("TestAccount".into()).await.expect("aaaaa");
}
