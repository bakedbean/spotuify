use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Config {
    pub client_id: String,
    pub client_secret: String,
    pub redirect_uri: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct TokenCache {
    pub access_token: String,
    pub refresh_token: Option<String>,
    pub expires_at: Option<i64>,
}

impl Config {
    pub fn load() -> Result<Self> {
        let config_path = Self::config_path()?;

        if !config_path.exists() {
            return Self::create_default_config(&config_path);
        }

        let content = fs::read_to_string(&config_path)
            .context("Failed to read config file")?;

        toml::from_str(&content).context("Failed to parse config file")
    }

    fn create_default_config(path: &PathBuf) -> Result<Self> {
        let default_config = Self {
            client_id: "YOUR_CLIENT_ID".to_string(),
            client_secret: "YOUR_CLIENT_SECRET".to_string(),
            redirect_uri: "http://localhost:8888/callback".to_string(),
        };

        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }

        let content = toml::to_string_pretty(&default_config)?;
        fs::write(path, content)?;

        anyhow::bail!(
            "Created default config at {}. Please update with your Spotify app credentials.",
            path.display()
        )
    }

    fn config_path() -> Result<PathBuf> {
        let config_dir = dirs::config_dir()
            .context("Failed to find config directory")?;
        Ok(config_dir.join("spotify_tui").join("config.toml"))
    }
}

impl TokenCache {
    pub fn load() -> Result<Option<Self>> {
        let token_path = Self::token_path()?;

        if !token_path.exists() {
            return Ok(None);
        }

        let content = fs::read_to_string(&token_path)
            .context("Failed to read token cache")?;

        let cache: TokenCache = serde_json::from_str(&content)
            .context("Failed to parse token cache")?;

        Ok(Some(cache))
    }

    pub fn save(&self) -> Result<()> {
        let token_path = Self::token_path()?;

        if let Some(parent) = token_path.parent() {
            fs::create_dir_all(parent)?;
        }

        let content = serde_json::to_string_pretty(self)?;
        fs::write(&token_path, content)?;

        Ok(())
    }

    fn token_path() -> Result<PathBuf> {
        let config_dir = dirs::config_dir()
            .context("Failed to find config directory")?;
        Ok(config_dir.join("spotify_tui").join("tokens.json"))
    }
}
