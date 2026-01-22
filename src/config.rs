use anyhow::{Context, Result};
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::env;
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Config {
    pub api_token: String,
    pub base_url: String,
}

impl Config {
    pub fn config_path() -> Result<PathBuf> {
        let proj_dirs = ProjectDirs::from("", "", "canvas-cli")
            .context("Could not determine config directory")?;
        let config_dir = proj_dirs.config_dir();
        Ok(config_dir.join("config.toml"))
    }

    /// Load config with priority: env vars > config file
    /// Loads .env file if present in current directory
    pub fn load() -> Result<Self> {
        // Load .env file if it exists (ignore errors if not found)
        let _ = dotenvy::dotenv();

        // Try environment variables first
        let api_token = env::var("ACCESS_TOKEN").ok();
        let base_url = env::var("CANVAS_URL").ok();

        // If both env vars are set, use them
        if let (Some(token), Some(url)) = (api_token.clone(), base_url.clone()) {
            return Ok(Config {
                api_token: token,
                base_url: url,
            });
        }

        // Otherwise, try to load from config file
        let path = Self::config_path()?;
        let file_config = fs::read_to_string(&path)
            .ok()
            .and_then(|contents| toml::from_str::<Config>(&contents).ok());

        match file_config {
            Some(mut config) => {
                // Override with env vars if set
                if let Some(token) = api_token {
                    config.api_token = token;
                }
                if let Some(url) = base_url {
                    config.base_url = url;
                }
                Ok(config)
            }
            None => {
                // No config file, check if we have at least the token
                if api_token.is_some() {
                    anyhow::bail!(
                        "ACCESS_TOKEN is set but CANVAS_URL is missing. \
                         Set CANVAS_URL or run 'canvas-cli config'"
                    );
                }
                anyhow::bail!(
                    "No configuration found. Either:\n  \
                     1. Set ACCESS_TOKEN and CANVAS_URL environment variables\n  \
                     2. Create a .env file with ACCESS_TOKEN and CANVAS_URL\n  \
                     3. Run 'canvas-cli config' to set up interactively"
                )
            }
        }
    }

    pub fn save(&self) -> Result<()> {
        let path = Self::config_path()?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .context("Could not create config directory")?;
        }
        let contents = toml::to_string_pretty(self)
            .context("Could not serialize config")?;
        fs::write(&path, contents)
            .with_context(|| format!("Could not write config file to {:?}", path))?;
        Ok(())
    }
}
