//! # Mail
//!
//! A temp-mail.org "API" wrapper (they don't really have documentation of their API)
//! I ported this to Rust using CatGPT https://codeberg.org/ForMiniblox/old-acc-gen/src/branch/main/src/utils/mail.ts

use reqwest::{header, Client};
use serde::Deserialize;
use std::error::Error;
use chrono::{DateTime, Utc};
use common::headers::get_browser_headers;

const MAILBOX_ENDPOINT: &str = "https://web2.temp-mail.org/mailbox";
const MESSAGES_ENDPOINT: &str = "https://web2.temp-mail.org/messages";

#[derive(Debug, Deserialize)]
struct GetMailboxResponse {
    mailbox: String,
    token: String,
}

#[derive(Debug, Deserialize)]
struct GetMessagesResponse {
    #[allow(unused)]
    mailbox: String,
    messages: Vec<RawMiniMessage>,
}

#[derive(Debug, Deserialize)]
struct RawMiniMessage {
    #[serde(rename = "_id")]
    id: String,
    #[serde(rename = "receivedAt")]
    received_at: String,  // ISO 8601 string
    from: String,
    subject: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawFullMessage {
    #[serde(rename = "_id")]
    id: String,
    received_at: i64,  // Unix timestamp in milliseconds
    from: String,
    subject: String,
    #[allow(unused)]
    body_preview: String,
    body_html: String,
    #[allow(unused)]
    attachments_count: u32,
    attachments: Vec<serde_json::Value>,
    created_at: String,  // ISO 8601
}

#[derive(Debug, Clone)]
pub struct MiniMessage {
    pub id: String,
    pub received_at: DateTime<Utc>,
    pub from: String,
    pub subject: String,
    auth: Option<String>,
}

#[derive(Debug)]
pub struct FullMessage {
    pub id: String,
    pub received_at: DateTime<Utc>,
    pub from: String,
    pub subject: String,
    pub body_html: String,
    pub attachments: Vec<serde_json::Value>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct Mailbox {
    pub email: String,
    token: String,
    client: Client,
}

impl Mailbox {
    pub async fn get_messages(&self) -> Result<Vec<MiniMessage>, Box<dyn Error>> {
        let resp: GetMessagesResponse = self.client
            .get(MESSAGES_ENDPOINT)
            .header(header::AUTHORIZATION, format!("Bearer {}", self.token))
            .send()
            .await?
            .json()
            .await?;

        let messages = resp.messages.into_iter()
            .map(|raw| MiniMessage::from_raw(raw, Some(self.token.clone())))
            .collect();

        Ok(messages)
    }
}

impl From<RawMiniMessage> for MiniMessage {
    fn from(raw: RawMiniMessage) -> Self {
        let received_at = DateTime::parse_from_rfc3339(&raw.received_at)
            .map(|dt| dt.with_timezone(&Utc))
            .unwrap_or_else(|_| Utc::now());

        Self {
            id: raw.id,
            received_at,
            from: raw.from,
            subject: raw.subject,
            auth: None,
        }
    }
}

impl From<(RawMiniMessage, &String)> for MiniMessage {
    fn from(v: (RawMiniMessage, &String)) -> Self {
        let raw = v.0;
        let auth = v.1;
        let received_at = DateTime::parse_from_rfc3339(&raw.received_at)
            .map(|dt| dt.with_timezone(&Utc))
            .unwrap_or_else(|_| Utc::now());

        Self {
            id: raw.id,
            received_at,
            from: raw.from,
            subject: raw.subject,
            auth: Some(auth.clone()),
        }
    }
}

impl MiniMessage {
    fn from_raw(raw: RawMiniMessage, auth: Option<String>) -> Self {
        match auth {
            None => raw.into(),
            Some(x) => (raw, &x).into()
        }
    }

    pub async fn fetch(&self, client: &Client) -> Result<FullMessage, Box<dyn Error>> {
        let auth = self.auth.as_ref()
            .ok_or("Tried to fetch mini message without an auth token")?;

        let url = format!("{}/{}", MESSAGES_ENDPOINT, self.id);
        let raw: RawFullMessage = client
            .get(&url)
            .header(header::AUTHORIZATION, format!("Bearer {auth}"))
            .send()
            .await?
            .json()
            .await?;

        Ok(FullMessage::from_raw(raw))
    }

    pub async fn source(&self, client: &Client) -> Result<String, Box<dyn Error>> {
        let auth = self.auth.as_ref()
            .ok_or("Tried to get raw email source without an auth token")?;

        let url = format!("{}/{}/source", MESSAGES_ENDPOINT, self.id);
        let text = client
            .get(&url)
            .header(header::AUTHORIZATION, format!("Bearer {auth}"))
            .send()
            .await?
            .text()
            .await?;

        Ok(text)
    }
}

impl FullMessage {
    fn from_raw(raw: RawFullMessage) -> Self {
        Self {
            id: raw.id,
            received_at: DateTime::from_timestamp_millis(raw.received_at).unwrap_or(Utc::now()),
            from: raw.from,
            subject: raw.subject,
            body_html: raw.body_html,
            attachments: raw.attachments,
            created_at: DateTime::parse_from_rfc3339(&raw.created_at)
                .map(|dt| dt.with_timezone(&Utc))
                .unwrap_or(Utc::now()),
        }
    }
}

pub struct MailAPI;

impl MailAPI {
    pub async fn get_mailbox_with_client(client: Client) -> Result<Mailbox, Box<dyn Error>> {
        let resp: GetMailboxResponse = client
            .post(MAILBOX_ENDPOINT)
            .send()
            .await?
            .json()
            .await?;

        Ok(Mailbox {
            email: resp.mailbox,
            token: resp.token,
            client,
        })
    }
    pub async fn get_mailbox() -> Result<Mailbox, Box<dyn Error>> {
        Self::get_mailbox_with_client(
            Client::builder()
                .default_headers(get_browser_headers())
                .build()?
        ).await
    }
}