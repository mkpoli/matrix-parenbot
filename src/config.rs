//! TOML configuration for `matrix-parenbot`.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};

use crate::faces::FaceConfig;
use crate::paren::MatchOptions;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub matrix: MatrixConfig,
    #[serde(default)]
    pub bot: BotConfig,
    #[serde(default)]
    pub matching: MatchOptions,
    #[serde(default)]
    pub faces: FaceConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatrixConfig {
    pub homeserver: String,
    pub username: Option<String>,
    pub password: Option<String>,
    pub access_token: Option<String>,
    #[serde(default = "default_data_dir")]
    pub data_dir: PathBuf,
    pub display_name: Option<String>,
    #[serde(default = "default_sync_timeout_ms")]
    pub sync_timeout_ms: u64,
}

fn default_data_dir() -> PathBuf {
    PathBuf::from("/data")
}

fn default_sync_timeout_ms() -> u64 {
    30_000
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct BotConfig {
    pub auto_join: bool,
    pub join_public_rooms: bool,
    pub reply_to_event: bool,
    pub reply_msgtype: ReplyMsgType,
    pub ignore_notices: bool,
    pub ignore_edits: bool,
    pub allowed_rooms: HashSet<String>,
    pub ignored_rooms: HashSet<String>,
    pub ignored_users: HashSet<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReplyMsgType {
    #[serde(rename = "m.text")]
    Text,
    #[serde(rename = "m.notice")]
    Notice,
}

impl ReplyMsgType {
    pub fn as_str(self) -> &'static str {
        match self {
            ReplyMsgType::Text => "m.text",
            ReplyMsgType::Notice => "m.notice",
        }
    }
}

impl Default for BotConfig {
    fn default() -> Self {
        Self {
            auto_join: true,
            join_public_rooms: false,
            reply_to_event: true,
            reply_msgtype: ReplyMsgType::Text,
            ignore_notices: true,
            ignore_edits: true,
            allowed_rooms: HashSet::new(),
            ignored_rooms: HashSet::new(),
            ignored_users: HashSet::new(),
        }
    }
}

impl Config {
    pub fn load(path: &Path) -> Result<Self> {
        let raw = std::fs::read_to_string(path)
            .with_context(|| format!("failed to read config file {}", path.display()))?;
        let cfg: Config = toml::from_str(&raw)
            .with_context(|| format!("failed to parse config file {}", path.display()))?;
        cfg.validate()?;
        Ok(cfg)
    }

    pub fn validate(&self) -> Result<()> {
        if self.matrix.homeserver.trim().is_empty() {
            bail!("matrix.homeserver must not be empty");
        }
        let has_token = self.matrix.access_token.is_some();
        let has_password = self.matrix.username.is_some() && self.matrix.password.is_some();
        if !has_token && !has_password {
            bail!(
                "configure either matrix.access_token or matrix.username + matrix.password"
            );
        }
        if self.matching.max_close_len == 0 {
            bail!("matching.max_close_len must be at least 1");
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_example_config() {
        let raw = include_str!("../config.example.toml");
        let cfg: Config = toml::from_str(raw).expect("example config should parse");
        cfg.validate().expect("example config should validate");
        assert_eq!(cfg.bot.reply_msgtype, ReplyMsgType::Text);
        assert!(cfg.bot.auto_join);
        assert!(!cfg.matching.include_angle_brackets);
    }

    #[test]
    fn rejects_missing_credentials() {
        let raw = r#"
[matrix]
homeserver = "https://matrix.example.org"
"#;
        let cfg: Config = toml::from_str(raw).unwrap();
        assert!(cfg.validate().is_err());
    }
}
