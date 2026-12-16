use super::{Result, UserError, UserRecord, remove_entries};
use serde_json::{Value, json};

pub(super) fn update_inbound(
    inbound: &mut Value,
    user_name: &str,
    record: &UserRecord,
    remove: bool,
) -> Result<()> {
    let protocol = inbound
        .get("type")
        .and_then(Value::as_str)
        .ok_or(UserError::MissingInboundField {
            manager: "sing-box",
            field: "type",
        })?
        .to_owned();
    let id = record
        .id
        .as_deref()
        .ok_or_else(|| UserError::MissingUserId(user_name.to_owned()))?;
    let entries = inbound
        .as_object_mut()
        .ok_or(UserError::InvalidInbound("sing-box"))?
        .entry("users")
        .or_insert_with(|| json!([]))
        .as_array_mut()
        .ok_or_else(|| UserError::InvalidInboundArray {
            manager: "sing-box",
            field: "users".to_owned(),
        })?;

    let (id_key, entry) = match protocol.as_str() {
        "vless" => {
            let mut entry = json!({ "uuid": id });
            if let Some(flow) = record.flow.as_deref() {
                entry["flow"] = json!(flow);
            }
            ("uuid", entry)
        }
        "socks" | "http" => {
            let password =
                record
                    .password
                    .as_deref()
                    .ok_or_else(|| UserError::MissingPassword {
                        user: user_name.to_owned(),
                        protocol: protocol.clone(),
                    })?;
            ("username", json!({ "username": id, "password": password }))
        }
        other => {
            return Err(UserError::UnsupportedProtocol {
                manager: "sing-box",
                kind: "type",
                protocol: other.to_owned(),
            });
        }
    };

    if remove {
        return remove_entries(entries, id_key, id, user_name);
    }
    if entries
        .iter()
        .any(|entry| entry.get(id_key).and_then(Value::as_str) == Some(id))
    {
        return Err(UserError::DuplicateCredential(id.to_owned()));
    }
    entries.push(entry);
    Ok(())
}
