use std::fmt::Display;
use reqwest::{Client, IntoUrl};
use tracing::{error, info};
use serde_json::json;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::Path;

pub fn log_to_console<N: Display, T: Display>(name: N, token: T) {
    info!("{token} ({name}) generated.");
}

/// Writes account tokens to a text file in the format of `token` (`name`)
pub fn write_to_text_file<N: Display, T: Display>(path: impl AsRef<Path>, name: N, token: T) -> std::io::Result<()> {
    let mut file = OpenOptions::new()
        .write(true)
        .append(true)
        .create(true)
        .open(path)?;

    writeln!(file, "{} ({})", token, name)
}

const A: &str = "{";
const B: &str = "}";

pub async fn send_to_webhook<U: IntoUrl>(token: &String, name: &String, url: U) {
    let mut url = url.into_url().expect("Failed to convert something to URL");
    url.query_pairs_mut().append_pair("with_components", "true");
    let j = json!({
            "username": name,
            "flags": 4096,
            "avatar_url": "https://miniblox.io/favicon.png",
            "embeds": [
                {
                    "author": {
                        "name": "Miniblox account generator",
                        "icon_url": "https://miniblox.io/favicon.png",
                    },
                    "title": "New account generated",
                    "color": 1752220, // green
                    "fields": [
                        {
                            "name": "Session token",
                            "value": format!("`{token}`"),
                        },
                        {
                            "inline": true,
                            "name": "Code to switch from and to this account:",
                            "value": format!(r#"
Use the code below in the devtools tab (CTRL + SHIFT + I, and in the console tab).
If the console says that you need to type `allow pasting` into the console and press enter to allow pasting,
do that. Otherwise you will have to copy the script manually.
What the scripts are doing is obvious and is explained by the comments
(`// this is a comment`, `/* this is a comment that can span multiple lines */`)

**To** this account:
```js
// backup our current session token
localStorage.backup_session_v1 = localStorage.session_v1;
// switch!
localStorage.session_v1 = "{token}";
```
**From** this account:

```js
{A}
    // store the current backup entry in a variable so we don't switch to our current account.
    const beforeSet = localStorage.backup_session_v1;
    // set the backup session to our current session token
    localStorage.backup_session_v1 = localStorage.session_v1;
    // swap back
    localStorage.session_v1 = beforeSet;
{B}
```
"#),
                        },
                    ]
            },
        ],

        "components": [
                {
                    "type": 1,
                    "components": [
                        {
                            "type": 2,
                            "style": 5,
                            "label": "Repo on Codeberg",
                            "emoji": {
                                "name": "📖",
                                "id": null
                            },
                            "disabled": false,
                            "url": "https://codeberg.org/Miniblox/acc-gen"
                        },
                        {
                            "type": 2,
                            "style": 5,
                            "label": "Issues (features, bugs, etc.)",
                            "emoji": {
                                "name": "🐛",
                                "id": null
                            },
                            "disabled": false,
                            "url": "https://codeberg.org/Miniblox/acc-gen/issues"
                        }
                    ]
                }
            ]
        });
    let res = Client::new().post(url)
        .header("Content-Type", "application/json")
        .json(&j)
        .send().await;

    match res {
        Ok(r) => {
            info!("j = {j}");
            info!("Why not work: {} {}", r.status(), r.text().await.unwrap());
        },
        Err(e) => {
            error!("Failed sending request to webhook: {e}");
        }
    }
}

pub async fn on_acc_generated<T: Into<String>, N: Into<String>>(token: T, name: N) {
    let token = token.into();
    let name = name.into();
    log_to_console(&name, &token);
    let _ = write_to_text_file("./tokens.txt", &name, &token);
    let webhook_url = std::env::var("WEBHOOK_URL").ok();
    if let Some(url) = webhook_url {
        send_to_webhook(&token, &name, url).await;
    }
}