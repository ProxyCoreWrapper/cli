use super::*;
use std::collections::BTreeMap;

#[test]
fn reapplies_saved_user_credentials_to_updated_config() {
    let mut users = BTreeMap::new();
    users.insert(
        "alice".to_owned(),
        UserRecord {
            password: Some("new-secret".to_owned()),
            ..record(&["http"], "alice")
        },
    );
    users.insert(
        "bob".to_owned(),
        UserRecord {
            flow: Some("vision".to_owned()),
            ..record(&["vless"], "bob-id")
        },
    );
    let original = r#"{"inbounds":[{"tag":"http","protocol":"http","settings":{"accounts":[{"user":"alice","pass":"old-secret"}]}},{"tag":"vless","protocol":"vless","settings":{"clients":[]}}]}"#;

    let updated = reconcile_users(original, "xray", &users).unwrap();
    let document: Value = serde_json::from_str(&updated).unwrap();

    assert_eq!(
        document["inbounds"][0]["settings"]["accounts"],
        json!([{"user":"alice","pass":"new-secret"}])
    );
    assert_eq!(
        document["inbounds"][1]["settings"]["clients"],
        json!([{"id":"bob-id","flow":"vision"}])
    );
}

#[test]
fn rejects_conflicting_saved_credentials_on_the_same_inbound() {
    let mut users = BTreeMap::new();
    users.insert("alice".to_owned(), record(&["in"], "shared-id"));
    users.insert("bob".to_owned(), record(&["in"], "shared-id"));

    let error = reconcile_users(
        r#"{"inbounds":[{"tag":"in","protocol":"vless"}]}"#,
        "xray",
        &users,
    )
    .unwrap_err();

    assert!(error.to_string().contains("already exists"));
}
