/*
 * Copyright 2026 Jochen Kupperschmidt
 * License: MIT
 */

use anyhow::Result;

mod api_client;
mod api_model;
mod cli;
mod config;
mod time;
mod ui;

use crate::api_client::ApiClient;
use crate::ui::UiApp;

fn main() -> Result<()> {
    let cli = cli::parse_cli();

    let config = config::load_config(&cli.config_filename)?;

    let api_client = ApiClient::new(&config.api);

    let overview = api_client.get_overview()?;

    let mut ui_app = UiApp::new(overview.unwrap());

    ratatui::run(|terminal| ui_app.run(terminal))
}
