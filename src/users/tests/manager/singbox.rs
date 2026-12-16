use super::super::*;

#[test]
fn adds_vless_user_credentials() {
    let original = r#"{"inbounds":[{"tag":"vless-in","type":"vless","users":[]}]}"#;
    let mut user = record(&["vless-in"], "alice-id");
    user.flow = Some("vision".to_owned());
    let added = SingBoxManager
        .update_config(
            original,
            UserChange::Add {
                user_name: "alice",
                record: &user,
            },
        )
        .unwrap();
    let document: Value = serde_json::from_str(&added).unwrap();
    assert_eq!(document["inbounds"][0]["users"][0]["uuid"], "alice-id");
    assert_eq!(document["inbounds"][0]["users"][0]["flow"], "vision");
}

#[test]
fn adds_http_account_credentials() {
    let result = SingBoxManager
        .update_config(
            r#"{"inbounds":[{"tag":"http","type":"http","users":[]}]}"#,
            UserChange::Add {
                user_name: "alice",
                record: &UserRecord {
                    password: Some("secret".to_owned()),
                    ..record(&["http"], "alice")
                },
            },
        )
        .unwrap();
    let doc: Value = serde_json::from_str(&result).unwrap();
    assert_eq!(
        doc["inbounds"][0]["users"][0],
        json!({"username":"alice","password":"secret"})
    );
}

#[test]
fn removes_http_user_by_username() {
    let result = SingBoxManager
        .update_config(
            r#"{"inbounds":[{"tag":"http","type":"http","users":[{"username":"alice","password":"secret"}]}]}"#,
            UserChange::Delete {
                user_name: "alice",
                record: &UserRecord {
                    password: Some("secret".to_owned()),
                    ..record(&["http"], "alice")
                },
            },
        )
        .unwrap();
    let doc: Value = serde_json::from_str(&result).unwrap();
    assert!(doc["inbounds"][0]["users"].as_array().unwrap().is_empty());
}

#[test]
fn accepts_sing_box_name() {
    assert!(manager_for_core_tag("sing-box").is_ok());
}

#[test]
fn accepts_singbox_alias() {
    assert!(manager_for_core_tag("singbox").is_ok());
}

#[test]
fn rejects_malformed_json() {
    assert!(
        SingBoxManager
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
        SingBoxManager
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
        SingBoxManager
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
fn rejects_duplicate_credential_id() {
    let error = SingBoxManager
        .update_config(
            r#"{"inbounds":[{"tag":"in","type":"vless","users":[{"uuid":"id"}]}]}"#,
            UserChange::Add {
                user_name: "alice",
                record: &record(&["in"], "id"),
            },
        )
        .unwrap_err();
    assert!(error.to_string().contains("already exists"));
}

#[test]
fn rejects_inbound_with_unknown_type() {
    let error = SingBoxManager
        .update_config(
            r#"{"inbounds":[{"tag":"in","type":"vmess"}]}"#,
            UserChange::Add {
                user_name: "alice",
                record: &record(&["in"], "id"),
            },
        )
        .unwrap_err();
    assert!(
        error
            .to_string()
            .contains("unsupported sing-box inbound type")
    );
}
