use super::{db::*, export::*, manager::*, model::*};
use proxy_links_converter::Core;
use serde_json::{Value, json};
use std::{fs, path::Path};

fn record(tags: &[&str], id: &str) -> UserRecord {
    UserRecord {
        inbound_tags: tags.iter().map(|tag| (*tag).to_owned()).collect(),
        id: Some(id.to_owned()),
        ..Default::default()
    }
}

mod database;
mod export;
mod manager;
mod sync;
