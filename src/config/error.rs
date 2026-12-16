use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("opening configuration file {path}")]
    Open {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("reading configuration file")]
    Read(#[source] std::io::Error),
    #[error("parsing configuration file")]
    Parse(#[source] toml::de::Error),
    #[error("configuration has already been read")]
    AlreadyRead,
}
