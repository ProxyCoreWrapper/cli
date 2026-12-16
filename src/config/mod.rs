mod error;
mod model;

pub use error::ConfigError;
use model::Config;
use once_cell::sync::OnceCell;

static CONFIG: OnceCell<Config> = OnceCell::new();

pub fn read() -> Result<&'static Config, ConfigError> {
    let config = Config::read()?;

    CONFIG.set(config).map_err(|_| ConfigError::AlreadyRead)?;

    Ok(get_or_panic())
}

pub fn get_or_panic() -> &'static Config {
    CONFIG.get().expect("config hadn't been read")
}
