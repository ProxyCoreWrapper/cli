use super::{Result, UserError, UserRecord, remove_entries};
use serde_json::{Value, json};

pub(super) fn update_inbound(
    inbound: &mut Value,
    user_name: &str,
    record: &UserRecord,
    remove: bool,
) -> Result<()> {
    let protocol = inbound
        .get("protocol")
        .and_then(Value::as_str)
        .ok_or(UserError::MissingInboundField {
            manager: "xray",
            field: "protocol",
        })?
        .to_owned();
    let id = record
        .id
        .as_deref()
        .ok_or_else(|| UserError::MissingUserId(user_name.to_owned()))?;
    let settings = inbound
        .as_object_mut()
        .ok_or(UserError::InvalidInbound("xray"))?
        .entry("settings")
        .or_insert_with(|| json!({}))
        .as_object_mut()
        .ok_or(UserError::InvalidInboundObject {
            manager: "xray",
            field: "settings",
        })?;

    let (list_key, id_key) = match protocol.as_str() {
        "vless" => ("clients", "id"),
        "socks" | "http" => ("accounts", "user"),
        other => {
            return Err(UserError::UnsupportedProtocol {
                manager: "xray",
                kind: "protocol",
                protocol: other.to_owned(),
            });
        }
    };
    let entries = settings
        .entry(list_key)
        .or_insert_with(|| json!([]))
        .as_array_mut()
        .ok_or_else(|| UserError::InvalidInboundArray {
            manager: "xray",
            field: list_key.to_owned(),
        })?;

    if remove {
        return remove_entries(entries, id_key, id, user_name);
    }
    if entries
        .iter()
        .any(|entry| entry.get(id_key).and_then(Value::as_str) == Some(id))
    {
        return Err(UserError::DuplicateCredential(id.to_owned()));
    }

    let entry = if protocol == "vless" {
        let mut entry = json!({ "id": id });
        if let Some(email) = record.email.as_deref() {
            entry["email"] = json!(email);
        }
        if let Some(flow) = record.flow.as_deref() {
            entry["flow"] = json!(flow);
        }
        entry
    } else {
        let password = record
            .password
            .as_deref()
            .ok_or_else(|| UserError::MissingPassword {
                user: user_name.to_owned(),
                protocol: protocol.clone(),
            })?;
        json!({ "user": id, "pass": password })
    };
    entries.push(entry);
    Ok(())
}
