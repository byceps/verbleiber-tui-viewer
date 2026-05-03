/*
 * Copyright 2026 Jochen Kupperschmidt
 * License: MIT
 */

use jiff::Timestamp;
use serde::Deserialize;

#[derive(Clone, Debug, Deserialize)]
pub(crate) struct Overview {
    pub party: Party,
    pub whereabouts_list: Vec<Whereabouts>,
}

#[derive(Clone, Debug, Deserialize)]
pub(crate) struct Party {
    #[allow(dead_code)]
    pub id: String,

    pub title: String,
}

#[derive(Clone, Debug, Deserialize)]
pub(crate) struct Whereabouts {
    pub name: String,

    #[allow(dead_code)]
    pub description: String,

    pub position: u8,
    pub hidden_if_empty: bool,

    #[allow(dead_code)]
    pub secret: bool,

    pub statuses: Vec<Status>,
}

#[derive(Clone, Debug, Deserialize)]
pub(crate) struct Status {
    pub user: User,
    pub set_at: Timestamp,
    pub stale: bool,
}

#[derive(Clone, Debug, Deserialize)]
pub(crate) struct User {
    #[allow(dead_code)]
    pub id: String,

    pub screen_name: Option<String>,

    #[allow(dead_code)]
    pub avatar_url: String,
}
