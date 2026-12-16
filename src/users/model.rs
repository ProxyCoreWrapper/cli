use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(default)]
pub struct UserRecord {
    pub inbound_tags: Vec<String>,
    pub email: Option<String>,
    pub fragment_pattern: Option<String>,
    pub short_id: Option<String>,
    pub id: Option<String>,
    pub password: Option<String>,
    pub flow: Option<String>,
}

pub(super) type UsersDB = BTreeMap<String, BTreeMap<String, UserRecord>>;

#[derive(Clone, Copy)]
pub(super) enum UserChange<'a> {
    Add {
        user_name: &'a str,
        record: &'a UserRecord,
    },
    Edit {
        user_name: &'a str,
        old: &'a UserRecord,
        new: &'a UserRecord,
    },
    Reconcile {
        user_name: &'a str,
        record: &'a UserRecord,
    },
    Delete {
        user_name: &'a str,
        record: &'a UserRecord,
    },
}
