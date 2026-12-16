use super::super::*;

#[test]
fn adds_and_removes_user_for_only_selected_inbound() {
    let original = r#"{"inbounds":[{"tag":"selected","protocol":"vless","settings":{"clients":[]}},{"tag":"other","protocol":"vless","settings":{"clients":[]}}]}"#;
    let user = record(&["selected"], "alice-id");
    let added = XrayManager
        .update_config(
            original,
            UserChange::Add {
                user_name: "alice",
                record: &user,
            },
        )
        .unwrap();
    let document: Value = serde_json::from_str(&added).unwrap();
    assert_eq!(
        document["inbounds"][0]["settings"]["clients"][0]["id"],
        "alice-id"
    );
    assert_eq!(
        document["inbounds"][1]["settings"]["clients"]
            .as_array()
            .unwrap()
            .len(),
        0
    );

    let removed = XrayManager
        .update_config(
            &added,
            UserChange::Delete {
                user_name: "alice",
                record: &user,
            },
        )
        .unwrap();
    let document: Value = serde_json::from_str(&removed).unwrap();
    assert!(
        document["inbounds"][0]["settings"]["clients"]
            .as_array()
            .unwrap()
            .is_empty()
    );
}

#[test]
fn adds_socks_account_credentials() {
    let result = XrayManager
        .update_config(
            r#"{"inbounds":[{"tag":"socks","protocol":"socks","settings":{"accounts":[]}}]}"#,
            UserChange::Add {
                user_name: "alice",
                record: &UserRecord {
                    password: Some("secret".to_owned()),
                    ..record(&["socks"], "alice")
                },
            },
        )
        .unwrap();
    let doc: Value = serde_json::from_str(&result).unwrap();
    assert_eq!(
        doc["inbounds"][0]["settings"]["accounts"][0],
        json!({"user":"alice","pass":"secret"})
    );
}

#[test]
fn edits_credentials_in_place() {
    let old = record(&["in"], "old");
    let new = UserRecord {
        id: Some("new".to_owned()),
        ..old.clone()
    };
    let result = XrayManager
        .update_config(
            r#"{"inbounds":[{"tag":"in","protocol":"vless","settings":{"clients":[{"id":"old"}]}}]}"#,
            UserChange::Edit {
                user_name: "alice",
                old: &old,
                new: &new,
            },
        )
        .unwrap();
    let doc: Value = serde_json::from_str(&result).unwrap();
    assert_eq!(
        doc["inbounds"][0]["settings"]["clients"],
        json!([{"id":"new"}])
    );
}

#[test]
fn reconciles_saved_credentials_over_configured_users() {
    let user = UserRecord {
        password: Some("new-password".to_owned()),
        ..record(&["in"], "alice")
    };
    let result = XrayManager
        .update_config(
            r#"{"inbounds":[{"tag":"in","protocol":"socks","settings":{"accounts":[{"user":"alice","pass":"old-password"}]}}]}"#,
            UserChange::Reconcile {
                user_name: "alice",
                record: &user,
            },
        )
        .unwrap();
    let doc: Value = serde_json::from_str(&result).unwrap();
    assert_eq!(
        doc["inbounds"][0]["settings"]["accounts"],
        json!([{"user":"alice","pass":"new-password"}])
    );
}

#[test]
fn accepts_xray_core_alias() {
    let manager = manager_for_core_tag("xray-core").unwrap();
    let result = manager.update_config(
        r#"{"inbounds":[{"tag":"in","protocol":"vless","settings":{"clients":[]}}]}"#,
        UserChange::Add {
            user_name: "alice",
            record: &record(&["in"], "id"),
        },
    );
    assert!(result.is_ok());
}

#[test]
fn accepts_xray_name() {
    assert!(manager_for_core_tag("xray").is_ok());
}

#[test]
fn rejects_malformed_json() {
    assert!(
        XrayManager
            .update_config(
                "{",
                UserChange::Add {
                    user_name: "alice",
                    record: &record(&["in"], "id"),
                },
            )
            .is_err()
    );
}

#[test]
fn rejects_non_object_root() {
    assert!(
        XrayManager
            .update_config(
                "[]",
                UserChange::Add {
                    user_name: "alice",
                    record: &record(&["in"], "id"),
                },
            )
            .is_err()
    );
}

#[test]
fn rejects_non_array_inbounds() {
    assert!(
        XrayManager
            .update_config(
                r#"{"inbounds":{}}"#,
                UserChange::Add {
                    user_name: "alice",
                    record: &record(&["in"], "id"),
                },
            )
            .is_err()
    );
}

#[test]
fn rejects_add_with_empty_tag_list() {
    let error = XrayManager
        .update_config(
            r#"{"inbounds":[]}"#,
            UserChange::Add {
                user_name: "alice",
                record: &record(&[], "id"),
            },
        )
        .unwrap_err();
    assert!(error.to_string().contains("at least one inbound tag"));
}

#[test]
fn rejects_add_with_duplicate_tags() {
    let error = XrayManager
        .update_config(
            r#"{"inbounds":[]}"#,
            UserChange::Add {
                user_name: "alice",
                record: &record(&["in", "in"], "id"),
            },
        )
        .unwrap_err();
    assert!(error.to_string().contains("duplicates"));
}

#[test]
fn rejects_add_with_blank_tag() {
    let error = XrayManager
        .update_config(
            r#"{"inbounds":[]}"#,
            UserChange::Add {
                user_name: "alice",
                record: &record(&[" "], "id"),
            },
        )
        .unwrap_err();
    assert!(error.to_string().contains("must not be empty"));
}

#[test]
fn rejects_add_with_missing_id() {
    let error = XrayManager
        .update_config(
            r#"{"inbounds":[]}"#,
            UserChange::Add {
                user_name: "alice",
                record: &UserRecord {
                    inbound_tags: vec!["in".to_owned()],
                    ..Default::default()
                },
            },
        )
        .unwrap_err();
    assert!(error.to_string().contains("missing an ID"));
}

#[test]
fn rejects_add_with_blank_id() {
    let error = XrayManager
        .update_config(
            r#"{"inbounds":[]}"#,
            UserChange::Add {
                user_name: "alice",
                record: &record(&["in"], " "),
            },
        )
        .unwrap_err();
    assert!(error.to_string().contains("ID must not be empty"));
}

#[test]
fn rejects_add_with_empty_password() {
    let error = XrayManager
        .update_config(
            r#"{"inbounds":[]}"#,
            UserChange::Add {
                user_name: "alice",
                record: &UserRecord {
                    password: Some(String::new()),
                    ..record(&["in"], "id")
                },
            },
        )
        .unwrap_err();
    assert!(error.to_string().contains("password must not be empty"));
}

#[test]
fn rejects_add_for_missing_inbound_tag() {
    let error = XrayManager
        .update_config(
            r#"{"inbounds":[]}"#,
            UserChange::Add {
                user_name: "alice",
                record: &record(&["missing"], "id"),
            },
        )
        .unwrap_err();
    assert!(error.to_string().contains("inbound tag not found"));
}

#[test]
fn rejects_ambiguous_inbound_tag() {
    let error = XrayManager
        .update_config(
            r#"{"inbounds":[{"tag":"same","protocol":"vless"},{"tag":"same","protocol":"vless"}]}"#,
            UserChange::Add {
                user_name: "alice",
                record: &record(&["same"], "id"),
            },
        )
        .unwrap_err();
    assert!(error.to_string().contains("ambiguous"));
}

#[test]
fn rejects_passwordless_http_user() {
    let error = XrayManager
        .update_config(
            r#"{"inbounds":[{"tag":"http","protocol":"http"}]}"#,
            UserChange::Add {
                user_name: "alice",
                record: &record(&["http"], "alice"),
            },
        )
        .unwrap_err();
    assert!(error.to_string().contains("needs a password"));
}

#[test]
fn rejects_duplicate_credential_id() {
    let error = XrayManager
        .update_config(
            r#"{"inbounds":[{"tag":"in","protocol":"vless","settings":{"clients":[{"id":"id"}]}}]}"#,
            UserChange::Add {
                user_name: "alice",
                record: &record(&["in"], "id"),
            },
        )
        .unwrap_err();
    assert!(error.to_string().contains("already exists"));
}

#[test]
fn rejects_inbound_with_unknown_protocol() {
    let error = XrayManager
        .update_config(
            r#"{"inbounds":[{"tag":"in","protocol":"vmess"}]}"#,
            UserChange::Add {
                user_name: "alice",
                record: &record(&["in"], "id"),
            },
        )
        .unwrap_err();
    assert!(
        error
            .to_string()
            .contains("unsupported xray inbound protocol")
    );
}

#[test]
fn rejects_delete_when_credential_is_absent() {
    let error = XrayManager
        .update_config(
            r#"{"inbounds":[{"tag":"in","protocol":"vless","settings":{"clients":[]}}]}"#,
            UserChange::Delete {
                user_name: "alice",
                record: &record(&["in"], "id"),
            },
        )
        .unwrap_err();
    assert!(error.to_string().contains("credential was not found"));
}

#[test]
fn rejects_delete_when_credential_is_ambiguous() {
    let error = XrayManager
        .update_config(
            r#"{"inbounds":[{"tag":"in","protocol":"vless","settings":{"clients":[{"id":"id"},{"id":"id"}]}}]}"#,
            UserChange::Delete {
                user_name: "alice",
                record: &record(&["in"], "id"),
            },
        )
        .unwrap_err();
    assert!(error.to_string().contains("credential is ambiguous"));
}
