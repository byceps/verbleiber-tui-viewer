/*
 * Copyright 2026 Jochen Kupperschmidt
 * License: MIT
 */

use std::time::Duration;

use anyhow::{anyhow, Result};
use ureq::tls::TlsConfig;
use ureq::{Agent, Error};

use crate::api_model::Overview;
use crate::config::ApiConfig;

pub(crate) struct ApiClient {
    pub url: String,
    pub api_token: String,
    agent: Agent,
}

impl ApiClient {
    pub(crate) fn new(config: &ApiConfig) -> Self {
        Self {
            url: format!(
                "{}/v1/whereabouts/overview/{}",
                config.base_url, config.party_id
            ),
            api_token: config.api_token.to_string(),
            agent: build_agent(config),
        }
    }

    pub(crate) fn get_overview(&self) -> Result<Option<Overview>> {
        match self
            .agent
            .get(&self.url)
            .header("Authorization", format!("Bearer {}", self.api_token))
            .call()
        {
            Ok(mut response) => response
                .body_mut()
                .read_json::<Overview>()
                .map_err(|e| anyhow!("JSON error: {}", e))
                .map(Some),
            Err(Error::StatusCode(404)) => Ok(None),
            Err(e) => Err(anyhow!("Network error: {}", e)),
        }
    }
}

fn build_agent(config: &ApiConfig) -> Agent {
    let timeout = Duration::from_secs(config.timeout_in_seconds);
    let disable_tls_verification = !config.tls_verify;

    Agent::config_builder()
        .timeout_global(Some(timeout))
        .tls_config(
            TlsConfig::builder()
                .disable_verification(disable_tls_verification)
                .build(),
        )
        .build()
        .into()
}
