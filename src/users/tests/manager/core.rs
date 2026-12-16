use super::super::*;

#[test]
fn rejects_unknown_core_manager() {
    assert!(manager_for_core_tag("other").is_err());
}

#[test]
fn managers_default_to_restarting_config() {
    assert!(XrayManager.requires_restart());
    assert!(SingBoxManager.requires_restart());
}
