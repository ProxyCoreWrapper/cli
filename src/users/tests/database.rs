use super::*;

#[test]
fn database_path_flattens_the_full_uds_path() {
    assert_eq!(
        db_path_for_home(Path::new("/home/test"), Path::new("/run/pcw/socket")).unwrap(),
        Path::new("/home/test/.config/pcw-cli/users/_run_pcw_socket.toml")
    );
    assert_ne!(
        db_path_for_home(Path::new("/home/test"), Path::new("/run/pcw_socket")).unwrap(),
        db_path_for_home(Path::new("/home/test"), Path::new("/run/pcw/socket")).unwrap()
    );
}

#[test]
fn uds_filename_preserves_spaces_and_other_characters() {
    assert_eq!(
        db_path_for_home(Path::new("/home/test"), Path::new("/run/pcw/a b+#")).unwrap(),
        Path::new("/home/test/.config/pcw-cli/users/_run_pcw_a b+#.toml")
    );
}

#[test]
fn rejects_empty_uds_path_for_database_filename() {
    assert!(db_path_for_home(Path::new("/home/test"), Path::new("")).is_err());
}

#[test]
fn missing_users_db_loads_as_empty() {
    let path = std::env::temp_dir().join(format!(
        "pcw-cli-users-missing-{}-{}.toml",
        std::process::id(),
        std::thread::current().name().unwrap_or("test")
    ));
    let _ = fs::remove_file(&path);
    assert!(load_db(&path).unwrap().is_empty());
}

#[test]
fn malformed_users_db_returns_parse_error() {
    let path =
        std::env::temp_dir().join(format!("pcw-cli-users-invalid-{}.toml", std::process::id()));
    fs::write(&path, "[broken").unwrap();
    let result = load_db(&path);
    fs::remove_file(&path).unwrap();
    assert!(result.is_err());
}

#[test]
fn saves_and_reloads_users_db() {
    let path = std::env::temp_dir().join(format!(
        "pcw-cli-users-roundtrip-{}.toml",
        std::process::id()
    ));
    let mut db = UsersDB::new();
    let user = UserRecord {
        short_id: Some("preferred-short-id".to_owned()),
        ..record(&["in"], "id")
    };
    db.entry("config".to_owned())
        .or_default()
        .insert("alice".to_owned(), user);
    save_db(&path, &db).unwrap();
    let loaded = load_db(&path).unwrap();
    fs::remove_file(&path).unwrap();
    assert_eq!(loaded, db);
}

#[test]
fn renames_user_without_changing_record_or_other_config_users() {
    let mut db = UsersDB::new();
    let alice = record(&["in"], "alice-id");
    db.entry("config-a".to_owned())
        .or_default()
        .insert("alice".to_owned(), alice.clone());
    db.entry("config-b".to_owned())
        .or_default()
        .insert("alice".to_owned(), record(&["other"], "other-id"));

    rename_user(&mut db, "config-a", "alice", "new-alice").unwrap();

    assert_eq!(db["config-a"]["new-alice"], alice);
    assert!(!db["config-a"].contains_key("alice"));
    assert!(db["config-b"].contains_key("alice"));
}

#[test]
fn rename_rejects_existing_destination_and_keeps_source() {
    let mut db = UsersDB::new();
    let users = db.entry("config".to_owned()).or_default();
    users.insert("alice".to_owned(), record(&["in"], "alice-id"));
    users.insert("bob".to_owned(), record(&["in"], "bob-id"));

    assert!(rename_user(&mut db, "config", "alice", "bob").is_err());
    assert!(db["config"].contains_key("alice"));
    assert!(db["config"].contains_key("bob"));
}

#[test]
fn rename_rejects_missing_or_empty_user_names() {
    let mut db = UsersDB::new();
    db.entry("config".to_owned())
        .or_default()
        .insert("alice".to_owned(), record(&["in"], "alice-id"));

    assert!(rename_user(&mut db, "config", "missing", "new").is_err());
    assert!(rename_user(&mut db, "config", "alice", " ").is_err());
    assert!(db["config"].contains_key("alice"));
}
