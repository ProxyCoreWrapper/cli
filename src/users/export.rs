use super::UserError;
use super::{db::load_db, manager::validate_record, model::UserRecord};
use proxy_links_converter::{Core, ExportResult, UserData};
use serde_json::{Value, to_string};
use std::path::Path;

type Result<T> = std::result::Result<T, UserError>;

pub fn export_user_links(
    config_json: &str,
    database_path: &Path,
    config_id: &str,
    user_name: &str,
    core: Core,
    host: Option<&str>,
) -> Result<ExportResult> {
    let db = load_db(database_path)?;
    let record = db
        .get(config_id)
        .and_then(|users| users.get(user_name))
        .ok_or_else(|| UserError::UserNotFound {
            user: user_name.to_owned(),
            config: config_id.to_owned(),
        })?;
    export_record_links(config_json, user_name, record, core, host)
}

pub(super) fn export_record_links(
    config_json: &str,
    user_name: &str,
    record: &UserRecord,
    core: Core,
    host: Option<&str>,
) -> Result<ExportResult> {
    validate_record(user_name, record)?;
    let mut document: Value =
        serde_json::from_str(config_json).map_err(|source| UserError::JsonParse {
            context: "proxy-core config for user export",
            source,
        })?;
    let inbounds = document
        .as_object_mut()
        .ok_or(UserError::InvalidConfigRoot)?
        .get_mut("inbounds")
        .and_then(Value::as_array_mut)
        .ok_or(UserError::InvalidConfigInbounds)?;
    for tag in &record.inbound_tags {
        let matches = inbounds
            .iter()
            .filter(|inbound| inbound.get("tag").and_then(Value::as_str) == Some(tag))
            .count();
        match matches {
            0 => {
                return Err(UserError::UserInboundNotFound {
                    user: user_name.to_owned(),
                    tag: tag.clone(),
                });
            }
            1 => {}
            _ => {
                return Err(UserError::UserInboundAmbiguous {
                    user: user_name.to_owned(),
                    tag: tag.clone(),
                });
            }
        }
    }
    inbounds.retain(|inbound| {
        inbound
            .get("tag")
            .and_then(Value::as_str)
            .is_some_and(|tag| record.inbound_tags.iter().any(|selected| selected == tag))
    });
    document
        .as_object_mut()
        .ok_or(UserError::InvalidConfigRoot)?
        .remove("outbounds");
    let config_json = to_string(&document).map_err(|source| UserError::JsonSerialize {
        context: "filtered proxy-core config",
        source,
    })?;
    core.export_with_user_data(
        &config_json,
        host,
        UserData {
            name: Some(user_name),
            email: record.email.as_deref(),
            fragment_pattern: record.fragment_pattern.as_deref(),
            short_id: record.short_id.as_deref(),
            id: record.id.as_deref(),
            password: record.password.as_deref(),
            flow: record.flow.as_deref(),
        },
    )
    .map_err(|error| UserError::LinkConversion(error.to_string()))
}
