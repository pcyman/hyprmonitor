use std::path::PathBuf;

use anyhow::{Context, Result};

#[derive(Debug, Clone)]
pub struct Paths {
    pub profiles_file: PathBuf,
    pub monitors_file: PathBuf,
}

impl Paths {
    pub fn new(profiles_file: Option<PathBuf>, monitors_file: Option<PathBuf>) -> Result<Self> {
        Ok(Self {
            profiles_file: profiles_file.unwrap_or(default_profiles_file()?),
            monitors_file: monitors_file.unwrap_or(default_monitors_file()?),
        })
    }
}

fn config_dir() -> Result<PathBuf> {
    dirs::config_dir().context("could not determine the user config directory")
}

fn default_profiles_file() -> Result<PathBuf> {
    Ok(config_dir()?.join("hyprmonitor").join("profiles.toml"))
}

fn default_monitors_file() -> Result<PathBuf> {
    Ok(config_dir()?.join("hypr").join("monitors.lua"))
}
