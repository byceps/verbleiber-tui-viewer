/*
 * Copyright 2026 Jochen Kupperschmidt
 * License: MIT
 */

use std::fs::read_to_string;
use std::path::Path;

use anyhow::Result;
use serde::Deserialize;

#[derive(Deserialize)]
pub(crate) struct Config {
    pub api: ApiConfig,
}

#[derive(Deserialize)]
pub(crate) struct ApiConfig {
    pub base_url: String,
    pub party_id: String,
    pub api_token: String,
    pub tls_verify: bool,
    pub timeout_in_seconds: u64,
}

pub(crate) fn load_config(path: &Path) -> Result<Config> {
    let text = read_to_string(path)?;
    let config: Config = toml::from_str(&text)?;
    Ok(config)
}
