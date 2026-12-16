use super::ConfigError;
use crate::consts;
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::prelude::*;
use std::path::PathBuf;
use std::{env, io};

#[derive(Deserialize, Serialize)]
pub struct Server {
    pub uds_path: PathBuf,
}

impl Default for Server {
    fn default() -> Self {
        Self {
            uds_path: PathBuf::from(consts::DEFAULT_UDS_PATH),
        }
    }
}

#[derive(Deserialize, Serialize, Default)]
pub struct Overrides {
    pub host: Option<String>,
}

#[derive(Deserialize, Serialize, Default)]
pub struct Config {
    pub server: Server,
    #[serde(default, rename = "override")]
    pub overrides: Overrides,
}

impl Config {
    pub fn read() -> Result<Self, ConfigError> {
        let mut config_paths = Vec::new();
        if let Some(home) = env::var_os("HOME").map(PathBuf::from) {
            config_paths.push(home.join(consts::USER_CONFIG_PATH));
        }
        config_paths.push(PathBuf::from(consts::CONFIG_PATH));

        let mut config_file = None;
        for path in config_paths {
            match File::open(&path) {
                Ok(file) => {
                    config_file = Some(file);
                    break;
                }
                Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                Err(error) => {
                    return Err(ConfigError::Open {
                        path,
                        source: error,
                    });
                }
            }
        }
        let Some(mut config_file) = config_file else {
            return Ok(Default::default());
        };

        let mut config = String::new();
        config_file
            .read_to_string(&mut config)
            .map_err(ConfigError::Read)?;

        toml::from_str(config.as_str()).map_err(ConfigError::Parse)
    }
}
