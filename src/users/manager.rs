mod singbox;
mod xray;

use super::UserError;
use super::model::{UserChange, UserRecord};
use crate::client::PCWClient;
use async_trait::async_trait;
use proxy_links_converter::Core;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

type Result<T> = std::result::Result<T, UserError>;

#[async_trait]
pub(super) trait ConfigManager: Sync {
    fn update_config(&self, config: &str, change: UserChange<'_>) -> Result<String>;

    fn requires_restart(&self) -> bool {
        true
    }

    async fn apply_change(
        &self,
        client: &mut PCWClient,
        config_id: &str,
        config: &str,
        change: UserChange<'_>,
    ) -> Result<()> {
        let updated = self.update_config(config, change)?;
        client
            .configs
            .edit(config_id.to_owned(), Some(updated), None, None)
            .await
            .map_err(|source| UserError::Backend {
                operation: "updating backend config",
                source,
            })?;
        Ok(())
    }
}

pub(super) struct XrayManager;
pub(super) struct SingBoxManager;

#[async_trait]
impl ConfigManager for XrayManager {
    fn update_config(&self, config: &str, change: UserChange<'_>) -> Result<String> {
        let mut document: Value =
            serde_json::from_str(config).map_err(|source| UserError::JsonParse {
                context: "xray config",
                source,
            })?;
        let inbounds = inbounds_mut(&mut document)?;
        apply_change(inbounds, change, xray::update_inbound)?;
        serde_json::to_string_pretty(&document).map_err(|source| UserError::JsonSerialize {
            context: "xray config",
            source,
        })
    }
}

#[async_trait]
impl ConfigManager for SingBoxManager {
    fn update_config(&self, config: &str, change: UserChange<'_>) -> Result<String> {
        let mut document: Value =
            serde_json::from_str(config).map_err(|source| UserError::JsonParse {
                context: "sing-box config",
                source,
            })?;
        let inbounds = inbounds_mut(&mut document)?;
        apply_change(inbounds, change, singbox::update_inbound)?;
        serde_json::to_string_pretty(&document).map_err(|source| UserError::JsonSerialize {
            context: "sing-box config",
            source,
        })
    }
}

pub(super) fn manager_for_core_tag(core_tag: &str) -> Result<&'static dyn ConfigManager> {
    match Core::by_name(core_tag) {
        Some(Core::Xray) => Ok(&XrayManager),
        Some(Core::SingBox) => Ok(&SingBoxManager),
        None => Err(UserError::UnsupportedCore(core_tag.to_owned())),
    }
}

pub(super) fn reconcile_users(
    config: &str,
    core_tag: &str,
    users: &BTreeMap<String, UserRecord>,
) -> Result<String> {
    let manager = manager_for_core_tag(core_tag)?;
    let mut credentials = BTreeSet::new();
    for (user_name, record) in users {
        validate_record(user_name, record)?;
        let id = record
            .id
            .as_deref()
            .ok_or_else(|| UserError::MissingUserId(user_name.clone()))?;
        for tag in &record.inbound_tags {
            if !credentials.insert((tag, id)) {
                return Err(UserError::DuplicateCredential(id.to_owned()));
            }
        }
    }

    let mut updated = config.to_owned();
    for (user_name, record) in users {
        updated = manager.update_config(&updated, UserChange::Reconcile { user_name, record })?;
    }
    Ok(updated)
}

fn inbounds_mut(document: &mut Value) -> Result<&mut Vec<Value>> {
    document
        .as_object_mut()
        .ok_or(UserError::InvalidConfigRoot)?
        .entry("inbounds")
        .or_insert_with(|| json!([]))
        .as_array_mut()
        .ok_or(UserError::InvalidConfigInbounds)
}

fn apply_change(
    inbounds: &mut [Value],
    change: UserChange<'_>,
    update_inbound: fn(&mut Value, &str, &UserRecord, bool) -> Result<()>,
) -> Result<()> {
    match change {
        UserChange::Add { user_name, record } => {
            validate_record(user_name, record)?;
            for tag in &record.inbound_tags {
                let inbound = find_inbound_mut(inbounds, tag)?;
                update_inbound(inbound, user_name, record, false)?;
            }
        }
        UserChange::Edit {
            user_name,
            old,
            new,
        } => {
            validate_record(user_name, old)?;
            validate_record(user_name, new)?;
            for tag in &old.inbound_tags {
                let inbound = find_inbound_mut(inbounds, tag)?;
                update_inbound(inbound, user_name, old, true)?;
            }
            for tag in &new.inbound_tags {
                let inbound = find_inbound_mut(inbounds, tag)?;
                update_inbound(inbound, user_name, new, false)?;
            }
        }
        UserChange::Reconcile { user_name, record } => {
            validate_record(user_name, record)?;
            for tag in &record.inbound_tags {
                let inbound = find_inbound_mut(inbounds, tag)?;
                match update_inbound(inbound, user_name, record, true) {
                    Ok(()) | Err(UserError::CredentialNotFound { .. }) => {}
                    Err(error) => return Err(error),
                }
                update_inbound(inbound, user_name, record, false)?;
            }
        }
        UserChange::Delete { user_name, record } => {
            validate_record(user_name, record)?;
            for tag in &record.inbound_tags {
                let inbound = find_inbound_mut(inbounds, tag)?;
                update_inbound(inbound, user_name, record, true)?;
            }
        }
    }
    Ok(())
}

fn validate_tags(tags: &[String]) -> Result<()> {
    if tags.is_empty() {
        return Err(UserError::EmptyInboundTags);
    }
    let unique = tags.iter().collect::<BTreeSet<_>>();
    if unique.len() != tags.len() {
        return Err(UserError::DuplicateInboundTags);
    }
    if tags.iter().any(|tag| tag.trim().is_empty()) {
        return Err(UserError::EmptyInboundTag);
    }
    Ok(())
}

pub(super) fn validate_record(user_name: &str, record: &UserRecord) -> Result<()> {
    if user_name.trim().is_empty() {
        return Err(UserError::EmptyUserName);
    }
    validate_tags(&record.inbound_tags)?;
    let id = record
        .id
        .as_deref()
        .ok_or_else(|| UserError::MissingUserId(user_name.to_owned()))?;
    if id.trim().is_empty() {
        return Err(UserError::EmptyUserId(user_name.to_owned()));
    }
    if record
        .password
        .as_deref()
        .is_some_and(|password| password.is_empty())
    {
        return Err(UserError::EmptyPassword(user_name.to_owned()));
    }
    Ok(())
}

fn find_inbound_mut<'a>(inbounds: &'a mut [Value], tag: &str) -> Result<&'a mut Value> {
    let mut matching = inbounds
        .iter_mut()
        .filter(|inbound| inbound.get("tag").and_then(Value::as_str) == Some(tag));
    let inbound = matching
        .next()
        .ok_or_else(|| UserError::InboundNotFound(tag.to_owned()))?;
    if matching.next().is_some() {
        return Err(UserError::AmbiguousInbound(tag.to_owned()));
    }
    Ok(inbound)
}

pub(super) fn remove_entries(
    entries: &mut Vec<Value>,
    field: &str,
    id: &str,
    user_name: &str,
) -> Result<()> {
    let matches = entries
        .iter()
        .enumerate()
        .filter(|(_, entry)| entry.get(field).and_then(Value::as_str) == Some(id))
        .map(|(index, _)| index)
        .collect::<Vec<_>>();
    match matches.as_slice() {
        [index] => {
            entries.remove(*index);
            Ok(())
        }
        [] => Err(UserError::CredentialNotFound {
            user: user_name.to_owned(),
        }),
        _ => Err(UserError::AmbiguousCredential {
            user: user_name.to_owned(),
        }),
    }
}
