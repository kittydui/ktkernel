use std::collections::HashMap;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct Config {
    pub system: System,
}

#[derive(Debug, Deserialize)]
pub struct System {
    pub boot: Boot,

    #[serde(default)]
    pub modules: HashMap<String, String>,

    #[serde(default)]
    pub fonts: HashMap<String, String>,
}

#[derive(Debug, Deserialize)]
pub struct Boot {
    pub font: String,
}

impl Config {
    pub fn load(path: &Path) -> Result<Self> {
        let contents = std::fs::read_to_string(path)
            .with_context(|| format!("Failed to read config: {}", path.display()))?;

        toml::from_str(&contents)
            .with_context(|| format!("Failed to parse config: {}", path.display()))
    }

    pub fn resolve_resource(&self, config_path: &Path, resource: &str) -> PathBuf {
        config_path
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .join(resource)
    }
}