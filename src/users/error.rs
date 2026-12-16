use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum UserError {
    #[error("{operation} users database {path}")]
    DatabaseIo {
        operation: &'static str,
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("parsing users database {path}")]
    DatabaseParse {
        path: PathBuf,
        #[source]
        source: toml::de::Error,
    },
    #[error("serializing users database")]
    DatabaseSerialize(#[source] toml::ser::Error),
    #[error("UDS path is not valid UTF-8")]
    InvalidUdsPath,
    #[error("UDS path cannot be empty when creating a users database")]
    EmptyUdsPath,
    #[error("HOME is not set; cannot locate users database")]
    HomeNotSet,
    #[error("users database path has no parent directory")]
    MissingDatabaseParent,
    #[error("user names must not be empty")]
    EmptyUserName,
    #[error("no users found for config {0}")]
    ConfigUsersNotFound(String),
    #[error("user {user} not found for config {config}")]
    UserNotFound { user: String, config: String },
    #[error("user {user} already exists for config {config}")]
    UserAlreadyExists { user: String, config: String },
    #[error("user {0} is missing an ID")]
    MissingUserId(String),
    #[error("user {0} ID must not be empty")]
    EmptyUserId(String),
    #[error("user {0} password must not be empty")]
    EmptyPassword(String),
    #[error("at least one inbound tag is required")]
    EmptyInboundTags,
    #[error("inbound tags must not contain duplicates")]
    DuplicateInboundTags,
    #[error("inbound tags must not be empty")]
    EmptyInboundTag,
    #[error("proxy-core config root must be an object")]
    InvalidConfigRoot,
    #[error("proxy-core config inbounds must be an array")]
    InvalidConfigInbounds,
    #[error("inbound tag not found: {0}")]
    InboundNotFound(String),
    #[error("inbound tag is ambiguous: {0}")]
    AmbiguousInbound(String),
    #[error("user {user} references missing inbound tag: {tag}")]
    UserInboundNotFound { user: String, tag: String },
    #[error("user {user} references ambiguous inbound tag: {tag}")]
    UserInboundAmbiguous { user: String, tag: String },
    #[error("unsupported config manager core tag: {0}")]
    UnsupportedCore(String),
    #[error("parsing {context}")]
    JsonParse {
        context: &'static str,
        #[source]
        source: serde_json::Error,
    },
    #[error("serializing {context}")]
    JsonSerialize {
        context: &'static str,
        #[source]
        source: serde_json::Error,
    },
    #[error("invalid {0} inbound")]
    InvalidInbound(&'static str),
    #[error("{manager} inbound is missing its {field}")]
    MissingInboundField {
        manager: &'static str,
        field: &'static str,
    },
    #[error("{manager} inbound {field} must be an object")]
    InvalidInboundObject {
        manager: &'static str,
        field: &'static str,
    },
    #[error("{manager} inbound {field} must be an array")]
    InvalidInboundArray {
        manager: &'static str,
        field: String,
    },
    #[error("unsupported {manager} inbound {kind} for user management: {protocol}")]
    UnsupportedProtocol {
        manager: &'static str,
        kind: &'static str,
        protocol: String,
    },
    #[error("user {user} needs a password for {protocol}")]
    MissingPassword { user: String, protocol: String },
    #[error("credential ID {0} already exists in the target inbound")]
    DuplicateCredential(String),
    #[error("user {user} credential was not found in the target inbound")]
    CredentialNotFound { user: String },
    #[error("user {user} credential is ambiguous in the target inbound")]
    AmbiguousCredential { user: String },
    #[error("provide at least one field to update")]
    NoFieldsToUpdate,
    #[error("backend {operation} failed")]
    Backend {
        operation: &'static str,
        #[source]
        source: tonic::Status,
    },
    #[error("config not found in backend: {0}")]
    BackendConfigNotFound(String),
    #[error("link conversion failed: {0}")]
    LinkConversion(String),
    #[error("backend update failed ({source}); also failed to restore users database ({rollback})")]
    DatabaseRollback {
        #[source]
        source: Box<UserError>,
        rollback: Box<UserError>,
    },
    #[error("user data was saved, but restarting the config failed")]
    Restart {
        #[source]
        source: tonic::Status,
    },
}
