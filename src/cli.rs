/*
 * Copyright 2026 Jochen Kupperschmidt
 * License: MIT
 */

use std::path::PathBuf;

use clap::Parser;

#[derive(Parser, Debug)]
#[clap(about, version)]
pub(crate) struct Cli {
    /// Specify configuration filename (e.g. `config.toml`)
    #[clap(short = 'c', long = "config")]
    pub config_filename: PathBuf,
}

pub(crate) fn parse_cli() -> Cli {
    Cli::parse()
}
