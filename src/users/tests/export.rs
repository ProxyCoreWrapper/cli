use super::*;

#[test]
fn exports_only_selected_inbounds_with_user_data() {
    let config = r#"{"inbounds":[{"tag":"selected","protocol":"vless","port":443,"settings":{"clients":[{"id":"old-id"}]}},{"tag":"other","protocol":"vless","port":8443,"settings":{"clients":[{"id":"other-id"}]}}],"outbounds":[{"protocol":"freedom"}]}"#;
    let mut user = record(&["selected"], "alice-id");
    user.fragment_pattern = Some("{user_name}-{proto}".to_owned());
    let result = export_record_links(config, "alice", &user, Core::Xray, None).unwrap();
    let links = result
        .inbounds
        .iter()
        .filter_map(|item| match item {
            proxy_links_converter::ResultItem::Link { uri, .. } => Some(uri.as_str()),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(links, ["vless://alice-id@0.0.0.0:443#alice-vless"]);
    assert!(result.outbounds.is_empty());
}

#[test]
fn export_user_links_fails_for_unknown_user() {
    let path =
        std::env::temp_dir().join(format!("pcw-cli-users-empty-{}.toml", std::process::id()));
    let result = export_user_links(
        r#"{"inbounds":[]}"#,
        &path,
        "config",
        "missing",
        Core::Xray,
        None,
    );
    assert!(result.unwrap_err().to_string().contains("not found"));
}

#[test]
fn export_user_links_only_allows_the_config_where_user_is_granted() {
    let path = std::env::temp_dir().join(format!(
        "pcw-cli-users-config-scope-{}.toml",
        std::process::id()
    ));
    let mut db = UsersDB::new();
    db.entry("granted-config".to_owned())
        .or_default()
        .insert("alice".to_owned(), record(&["in"], "alice-id"));
    save_db(&path, &db).unwrap();
    let config = r#"{"inbounds":[{"tag":"other","protocol":"vless","port":8443}},{"tag":"in","protocol":"vless","port":443}]}"#;

    let result = export_user_links(config, &path, "granted-config", "alice", Core::Xray, None);
    std::fs::remove_file(&path).unwrap();

    assert!(result.unwrap().inbounds.iter().all(|item| match item {
        proxy_links_converter::ResultItem::Link { tag, .. } =>
            tag == &Some("in".to_string()) && tag != &Some("other".to_string()),
        _ => false,
    }));
}

#[test]
fn export_user_links_fails_for_duplicate_inbound_tags() {
    let user = record(&["in", "in"], "id");
    let result = export_record_links(r#"{"inbounds":[]}"#, "alice", &user, Core::Xray, None);
    assert!(result.unwrap_err().to_string().contains("duplicates"));
}

#[test]
fn export_user_links_fails_when_selected_tag_is_missing() {
    let user = record(&["missing"], "id");
    let result = export_record_links(r#"{"inbounds":[]}"#, "alice", &user, Core::Xray, None);
    assert!(
        result
            .unwrap_err()
            .to_string()
            .contains("missing inbound tag")
    );
}

#[test]
fn export_user_links_fails_when_selected_tag_is_ambiguous() {
    let user = record(&["in"], "id");
    let config = r#"{"inbounds":[{"tag":"in"},{"tag":"in"}]}"#;
    let result = export_record_links(config, "alice", &user, Core::Xray, None);
    assert!(
        result
            .unwrap_err()
            .to_string()
            .contains("ambiguous inbound tag")
    );
}

#[test]
fn singbox_manager_user_entry_can_export_link() {
    let user = record(&["in"], "alice-id");
    let config = r#"{"inbounds":[{"tag":"in","type":"vless","listen_port":443,"users":[{"uuid":"alice-id"}]}]}"#;
    let result = export_record_links(config, "alice", &user, Core::SingBox, None).unwrap();
    assert!(matches!(
        result.inbounds.as_slice(),
        [proxy_links_converter::ResultItem::Link { .. }]
    ));
}
