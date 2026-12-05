//! Lightweight Matrix Client-Server API bot loop using `reqwest` + `tokio`.

use std::collections::HashMap;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result, bail};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tracing::{debug, info, warn};

use crate::config::Config;
use crate::paren::{MatchOutcome, match_parens};

static TXN_COUNTER: AtomicU64 = AtomicU64::new(1);

#[derive(Debug, Serialize, Deserialize)]
struct StoredSession {
    user_id: String,
    access_token: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct StoredState {
    next_batch: String,
}

#[derive(Debug, Deserialize)]
struct WhoAmIResponse {
    user_id: String,
}

#[derive(Debug, Deserialize)]
struct LoginResponse {
    user_id: String,
    access_token: String,
}

#[derive(Debug, Deserialize)]
struct SyncResponse {
    next_batch: String,
    #[serde(default)]
    rooms: SyncRooms,
}

#[derive(Debug, Default, Deserialize)]
struct SyncRooms {
    #[serde(default)]
    join: HashMap<String, JoinedRoom>,
    #[serde(default)]
    invite: HashMap<String, Value>,
}

#[derive(Debug, Default, Deserialize)]
struct JoinedRoom {
    #[serde(default)]
    timeline: Timeline,
}

#[derive(Debug, Default, Deserialize)]
struct Timeline {
    #[serde(default)]
    events: Vec<RoomEvent>,
}

#[derive(Debug, Clone, Deserialize)]
struct RoomEvent {
    #[serde(rename = "type")]
    event_type: String,
    #[serde(default)]
    event_id: Option<String>,
    #[serde(default)]
    sender: Option<String>,
    #[serde(default)]
    content: Value,
}

struct MatrixClient {
    http: Client,
    homeserver: String,
    access_token: String,
    user_id: String,
}

impl MatrixClient {
    fn url(&self, path: &str) -> String {
        format!("{}{}", self.homeserver.trim_end_matches('/'), path)
    }

    async fn set_display_name(&self, display_name: &str) -> Result<()> {
        let uid = urlencoding::encode(&self.user_id);
        let url = self.url(&format!("/_matrix/client/v3/profile/{uid}/displayname"));
        let resp = self
            .http
            .put(&url)
            .bearer_auth(&self.access_token)
            .json(&json!({ "displayname": display_name }))
            .send()
            .await?;
        if !resp.status().is_success() {
            let status = resp.status();
            let text = resp.text().await.unwrap_or_default();
            bail!("set_display_name failed ({status}): {text}");
        }
        Ok(())
    }

    async fn sync(&self, since: Option<&str>, timeout_ms: u64) -> Result<SyncResponse> {
        let mut url = self.url("/_matrix/client/v3/sync");
        let mut params = vec![format!("timeout={timeout_ms}")];
        if let Some(token) = since {
            params.push(format!("since={}", urlencoding::encode(token)));
        } else {
            params.push("full_state=false".to_string());
        }
        url.push('?');
        url.push_str(&params.join("&"));

        let resp = self
            .http
            .get(&url)
            .bearer_auth(&self.access_token)
            .timeout(Duration::from_millis(timeout_ms + 30_000))
            .send()
            .await
            .context("sync request failed")?;

        if !resp.status().is_success() {
            let status = resp.status();
            let text = resp.text().await.unwrap_or_default();
            bail!("sync failed ({status}): {text}");
        }
        resp.json::<SyncResponse>()
            .await
            .context("failed to decode sync response")
    }

    async fn join_room(&self, room_id: &str) -> Result<()> {
        let rid = urlencoding::encode(room_id);
        let url = self.url(&format!("/_matrix/client/v3/join/{rid}"));
        let resp = self
            .http
            .post(&url)
            .bearer_auth(&self.access_token)
            .json(&json!({}))
            .send()
            .await?;
        if !resp.status().is_success() {
            let status = resp.status();
            let text = resp.text().await.unwrap_or_default();
            bail!("join room failed ({status}): {text}");
        }
        Ok(())
    }

    async fn list_public_rooms(&self) -> Result<Vec<String>> {
        let mut rooms = Vec::new();
        let mut since: Option<String> = None;
        loop {
            let mut url = self.url("/_matrix/client/v3/publicRooms?limit=100");
            if let Some(ref token) = since {
                url.push_str(&format!("&since={}", urlencoding::encode(token)));
            }
            let resp = self
                .http
                .get(&url)
                .bearer_auth(&self.access_token)
                .send()
                .await
                .context("publicRooms request failed")?;
            if !resp.status().is_success() {
                let status = resp.status();
                let text = resp.text().await.unwrap_or_default();
                bail!("publicRooms failed ({status}): {text}");
            }
            let body: Value = resp.json().await.context("failed to decode publicRooms")?;
            if let Some(chunk) = body.get("chunk").and_then(Value::as_array) {
                for entry in chunk {
                    if let Some(room_id) = entry.get("room_id").and_then(Value::as_str) {
                        rooms.push(room_id.to_string());
                    }
                }
            }
            match body.get("next_batch").and_then(Value::as_str) {
                Some(next) if !next.is_empty() => since = Some(next.to_string()),
                _ => break,
            }
        }
        Ok(rooms)
    }

    async fn send_message(&self, room_id: &str, body: &Value) -> Result<()> {
        let rid = urlencoding::encode(room_id);
        let txn_id = next_txn_id();
        let url = self.url(&format!(
            "/_matrix/client/v3/rooms/{rid}/send/m.room.message/{txn_id}"
        ));
        let resp = self
            .http
            .put(&url)
            .bearer_auth(&self.access_token)
            .json(body)
            .send()
            .await?;
        if !resp.status().is_success() {
            let status = resp.status();
            let text = resp.text().await.unwrap_or_default();
            bail!("send message failed ({status}): {text}");
        }
        Ok(())
    }
}

fn next_txn_id() -> String {
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis();
    let seq = TXN_COUNTER.fetch_add(1, Ordering::Relaxed);
    format!("parenbot-{ts}-{seq}")
}

/// Authenticate, initialize sync position, and run the Matrix `/sync` loop.
pub async fn run(config: Config) -> Result<()> {
    std::fs::create_dir_all(&config.matrix.data_dir).with_context(|| {
        format!(
            "failed to create data directory {}",
            config.matrix.data_dir.display()
        )
    })?;

    let http = Client::builder()
        .user_agent(concat!("matrix-parenbot/", env!("CARGO_PKG_VERSION")))
        .build()
        .context("failed to build HTTP client")?;

    let client = authenticate(http, &config).await?;

    if let Some(ref name) = config.matrix.display_name
        && let Err(err) = client.set_display_name(name).await
    {
        warn!(error = %err, "failed to set display name");
    }

    if config.bot.join_public_rooms {
        match client.list_public_rooms().await {
            Ok(rooms) => {
                for room_id in rooms {
                    if !room_allowed(&config, &room_id) {
                        continue;
                    }
                    if let Err(err) = client.join_room(&room_id).await {
                        warn!(room_id = %room_id, error = %err, "failed to join public room");
                    }
                }
            }
            Err(err) => warn!(error = %err, "failed to list public rooms"),
        }
    }

    let state_file = config.matrix.data_dir.join("state.json");
    let mut since = if state_file.exists() {
        match load_json::<StoredState>(&state_file) {
            Ok(state) => {
                info!(next_batch = %state.next_batch, "resuming from persisted sync token");
                Some(state.next_batch)
            }
            Err(err) => {
                warn!(error = %err, "failed to load state.json, starting fresh sync");
                None
            }
        }
    } else {
        None
    };

    if since.is_none() {
        info!("performing initial sync to skip backlog");
        let resp = client.sync(None, 0).await.context("initial sync failed")?;
        save_json(&state_file, &StoredState { next_batch: resp.next_batch.clone() })?;
        since = Some(resp.next_batch);
        info!("initial sync complete");
    }

    let mut backoff = Duration::from_secs(1);

    loop {
        let sync_fut = client.sync(since.as_deref(), config.matrix.sync_timeout_ms);
        let resp = tokio::select! {
            res = sync_fut => res,
            _ = shutdown_signal() => {
                info!("shutdown signal received, stopping parenbot");
                break;
            }
        };

        match resp {
            Ok(sync_resp) => {
                backoff = Duration::from_secs(1);

                if config.bot.auto_join {
                    for room_id in sync_resp.rooms.invite.keys() {
                        if !room_allowed(&config, room_id) {
                            continue;
                        }
                        info!(room_id = %room_id, "auto-joining invited room");
                        if let Err(err) = client.join_room(room_id).await {
                            warn!(room_id = %room_id, error = %err, "failed to join invited room");
                        }
                    }
                }

                for (room_id, joined) in &sync_resp.rooms.join {
                    if !room_allowed(&config, room_id) {
                        continue;
                    }
                    for event in &joined.timeline.events {
                        if let Some(payload) =
                            build_reply_payload(&config, &client.user_id, event)
                        {
                            if let Err(err) = client.send_message(room_id, &payload).await {
                                warn!(room_id = %room_id, error = %err, "failed to send parenbot reply");
                            } else {
                                debug!(room_id = %room_id, "sent parenbot reply");
                            }
                        }
                    }
                }

                if since.as_deref() != Some(sync_resp.next_batch.as_str()) {
                    if let Err(err) = save_json(
                        &state_file,
                        &StoredState {
                            next_batch: sync_resp.next_batch.clone(),
                        },
                    ) {
                        warn!(error = %err, "failed to persist sync token");
                    }
                    since = Some(sync_resp.next_batch);
                }
            }
            Err(err) => {
                warn!(error = %err, retry_secs = backoff.as_secs(), "sync error, retrying");
                tokio::select! {
                    _ = tokio::time::sleep(backoff) => {},
                    _ = shutdown_signal() => {
                        info!("shutdown signal received during backoff, stopping parenbot");
                        break;
                    }
                }
                backoff = (backoff * 2).min(Duration::from_secs(60));
            }
        }
    }

    Ok(())
}

async fn authenticate(http: Client, config: &Config) -> Result<MatrixClient> {
    let base = config.matrix.homeserver.trim_end_matches('/').to_string();

    if let Some(ref access_token) = config.matrix.access_token {
        let url = format!("{base}/_matrix/client/v3/account/whoami");
        let resp = http
            .get(&url)
            .bearer_auth(access_token)
            .send()
            .await
            .context("whoami request failed")?;
        if !resp.status().is_success() {
            let status = resp.status();
            let text = resp.text().await.unwrap_or_default();
            bail!("whoami failed ({status}): {text}");
        }
        let whoami: WhoAmIResponse = resp.json().await.context("failed to decode whoami")?;
        info!(user_id = %whoami.user_id, "authenticated with configured access_token");
        return Ok(MatrixClient {
            http,
            homeserver: base,
            access_token: access_token.clone(),
            user_id: whoami.user_id,
        });
    }

    let session_file = config.matrix.data_dir.join("session.json");
    if session_file.exists() {
        let saved: StoredSession = load_json(&session_file)?;
        info!(user_id = %saved.user_id, "restored persisted session.json");
        return Ok(MatrixClient {
            http,
            homeserver: base,
            access_token: saved.access_token,
            user_id: saved.user_id,
        });
    }

    let username = config
        .matrix
        .username
        .as_deref()
        .context("matrix.username missing")?;
    let password = config
        .matrix
        .password
        .as_deref()
        .context("matrix.password missing")?;

    let url = format!("{base}/_matrix/client/v3/login");
    let resp = http
        .post(&url)
        .json(&json!({
            "type": "m.login.password",
            "identifier": {
                "type": "m.id.user",
                "user": username,
            },
            "password": password,
            "initial_device_display_name": "matrix-parenbot",
        }))
        .send()
        .await
        .context("login request failed")?;
    if !resp.status().is_success() {
        let status = resp.status();
        let text = resp.text().await.unwrap_or_default();
        bail!("login failed ({status}): {text}");
    }
    let login: LoginResponse = resp.json().await.context("failed to decode login response")?;
    save_json(
        &session_file,
        &StoredSession {
            user_id: login.user_id.clone(),
            access_token: login.access_token.clone(),
        },
    )?;
    info!(user_id = %login.user_id, "logged in and saved session.json");

    Ok(MatrixClient {
        http,
        homeserver: base,
        access_token: login.access_token,
        user_id: login.user_id,
    })
}

fn room_allowed(config: &Config, room_id: &str) -> bool {
    if config.bot.ignored_rooms.contains(room_id) {
        return false;
    }
    config.bot.allowed_rooms.is_empty() || config.bot.allowed_rooms.contains(room_id)
}

fn build_reply_payload(config: &Config, my_user_id: &str, event: &RoomEvent) -> Option<Value> {
    if event.event_type != "m.room.message" {
        return None;
    }

    let sender = event.sender.as_deref()?;
    if sender == my_user_id || config.bot.ignored_users.contains(sender) {
        return None;
    }

    if config.bot.ignore_edits
        && event
            .content
            .pointer("/m.relates_to/rel_type")
            .and_then(Value::as_str)
            == Some("m.replace")
    {
        return None;
    }

    let msgtype = event.content.get("msgtype").and_then(Value::as_str)?;
    match msgtype {
        "m.text" | "m.emote" => {}
        "m.notice" if !config.bot.ignore_notices => {}
        _ => return None,
    }

    let body = event.content.get("body").and_then(Value::as_str)?;
    let outcome = match_parens(body, &config.matching);
    if outcome == MatchOutcome::Balanced {
        return None;
    }

    let reply_text = config.faces.format_random(&outcome)?;
    let mut payload = json!({
        "msgtype": config.bot.reply_msgtype.as_str(),
        "body": reply_text,
    });

    if config.bot.reply_to_event
        && let Some(ref event_id) = event.event_id
    {
        let thread_root = event
            .content
            .pointer("/m.relates_to/rel_type")
            .and_then(Value::as_str)
            .filter(|&rt| rt == "m.thread")
            .and_then(|_| {
                event
                    .content
                    .pointer("/m.relates_to/event_id")
                    .and_then(Value::as_str)
            });

        let relates_to = if let Some(root_id) = thread_root {
            json!({
                "rel_type": "m.thread",
                "event_id": root_id,
                "is_falling_back": true,
                "m.in_reply_to": { "event_id": event_id },
            })
        } else {
            json!({
                "m.in_reply_to": { "event_id": event_id },
            })
        };
        payload["m.relates_to"] = relates_to;
    }

    Some(payload)
}

fn load_json<T: for<'de> Deserialize<'de>>(path: &Path) -> Result<T> {
    let raw = std::fs::read_to_string(path)
        .with_context(|| format!("failed to read {}", path.display()))?;
    serde_json::from_str(&raw).with_context(|| format!("failed to parse {}", path.display()))
}

fn save_json<T: Serialize>(path: &Path, value: &T) -> Result<()> {
    let json = serde_json::to_string_pretty(value)?;
    std::fs::write(path, json).with_context(|| format!("failed to write {}", path.display()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600));
    }
    Ok(())
}

async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };

    #[cfg(unix)]
    let terminate = async {
        if let Ok(mut sig) =
            tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        {
            sig.recv().await;
        }
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::faces::FaceConfig;

    fn test_config() -> Config {
        let mut cfg: Config = toml::from_str(include_str!("../config.example.toml")).unwrap();
        cfg.faces = FaceConfig {
            unclosed: vec!["{close} (੭ꐦ •̀Д•́ )੭".into()],
            mismatched: vec!["(╯°□°）╯ {close}".into()],
        };
        cfg
    }

    #[test]
    fn builds_reply_for_unclosed_message() {
        let cfg = test_config();
        let event = RoomEvent {
            event_type: "m.room.message".into(),
            event_id: Some("$ev1".into()),
            sender: Some("@alice:example.org".into()),
            content: json!({
                "msgtype": "m.text",
                "body": "补全我啊（"
            }),
        };
        let payload = build_reply_payload(&cfg, "@parenbot:example.org", &event).unwrap();
        assert_eq!(payload["msgtype"], "m.text");
        assert_eq!(payload["body"], "） (੭ꐦ •̀Д•́ )੭");
        assert_eq!(payload["m.relates_to"]["m.in_reply_to"]["event_id"], "$ev1");
    }

    #[test]
    fn ignores_self_notices_and_edits() {
        let cfg = test_config();
        let self_event = RoomEvent {
            event_type: "m.room.message".into(),
            event_id: Some("$ev1".into()),
            sender: Some("@parenbot:example.org".into()),
            content: json!({ "msgtype": "m.text", "body": "(" }),
        };
        assert!(build_reply_payload(&cfg, "@parenbot:example.org", &self_event).is_none());

        let notice_event = RoomEvent {
            event_type: "m.room.message".into(),
            event_id: Some("$ev2".into()),
            sender: Some("@otherbot:example.org".into()),
            content: json!({ "msgtype": "m.notice", "body": "(" }),
        };
        assert!(build_reply_payload(&cfg, "@parenbot:example.org", &notice_event).is_none());

        let edit_event = RoomEvent {
            event_type: "m.room.message".into(),
            event_id: Some("$ev3".into()),
            sender: Some("@alice:example.org".into()),
            content: json!({
                "msgtype": "m.text",
                "body": "* (",
                "m.relates_to": { "rel_type": "m.replace", "event_id": "$old" }
            }),
        };
        assert!(build_reply_payload(&cfg, "@parenbot:example.org", &edit_event).is_none());
    }

    #[test]
    fn forwards_thread_relation_on_reply() {
        let cfg = test_config();
        let event = RoomEvent {
            event_type: "m.room.message".into(),
            event_id: Some("$ev_in_thread".into()),
            sender: Some("@alice:example.org".into()),
            content: json!({
                "msgtype": "m.text",
                "body": "([)",
                "m.relates_to": {
                    "rel_type": "m.thread",
                    "event_id": "$root"
                }
            }),
        };
        let payload = build_reply_payload(&cfg, "@parenbot:example.org", &event).unwrap();
        assert_eq!(payload["body"], "(╯°□°）╯ ]");
        assert_eq!(payload["m.relates_to"]["rel_type"], "m.thread");
        assert_eq!(payload["m.relates_to"]["event_id"], "$root");
        assert_eq!(
            payload["m.relates_to"]["m.in_reply_to"]["event_id"],
            "$ev_in_thread"
        );
    }
}
