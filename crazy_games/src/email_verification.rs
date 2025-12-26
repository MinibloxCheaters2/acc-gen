use regex::Regex;
use reqwest::Client;
use std::time::Duration;
use serde::Serialize;
use tokio::time::sleep;
use tracing::{error, info};
use mail::{Mailbox, MiniMessage};
use crate::headers::get_firebase_headers;
use crate::shared::u;

pub fn is_verification_email(msg: &MiniMessage) -> bool {
    msg.from == "CrazyGames <no-reply@email.crazygames.com>"
        && msg.subject == "Verify your email"
}

pub async fn wait_for_verification_email(mailbox: &Mailbox, poll_interval_ms: u64) -> Result<MiniMessage, Box<dyn std::error::Error>> {
    loop {
        let messages = mailbox.get_messages().await?;
        if !messages.is_empty() {
            if let Some(x) = messages.iter().find(|m| is_verification_email(m)) {
                return Ok(x.clone());
            }
        }
        println!("Waiting for verification email... (checking every {}ms)", poll_interval_ms);
        sleep(Duration::from_millis(poll_interval_ms)).await;
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct OobCode {
    oob_code: String
}

pub async fn do_verification(mailbox: Mailbox) -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::builder()
        .default_headers(get_firebase_headers())
        .build()?;

    info!("Waiting for CrazyGames verification email...");
    let verification_msg = wait_for_verification_email(&mailbox, 2000).await?;

    info!("Verification email found! Fetching full content...");
    let full = verification_msg.fetch(&client).await?;

    let re = Regex::new(include_str!("./regex.txt"))?;

    let html = &full.body_html;
    if let Some(captures) = re.captures(html) {
        let oob_code = &captures[1];
        // let link_id = &captures[2]; // not needed

        info!("Found oobCode, verifying email with Firebase...");

        let body = OobCode {
            oob_code: oob_code.to_string(),
        };

        let resp = client
            .post(u("https://identitytoolkit.googleapis.com/v1/accounts:update"))
            .headers(get_firebase_headers())
            .json(&body)
            .send()
            .await?
            .text()
            .await?;

        // if resp.get("emailVerified").and_then(|v| v.as_bool()) == Some(true) {
        //     println!("Successfully verified email!");
        // } else {
        //     println!("Failed to verify email.");
        //     println!("Response: {}", resp);
        // }
    } else {
        error!("Could not find verification link in email body.");
        // Optional: print snippet for debugging
        println!("Body preview: {}", &html[..html.len().min(500)]);
    }

    Ok(())
}