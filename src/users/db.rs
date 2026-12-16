use super::UserError;
use super::model::UsersDB;
use crate::consts;
use std::{
    env,
    fs::{self, OpenOptions},
    io::{self, Read, Write},
    path::{Path, PathBuf},
};

type Result<T> = std::result::Result<T, UserError>;

pub(super) fn db_path_for_home(home: &Path, uds_path: &Path) -> Result<PathBuf> {
    let uds_path = uds_path.to_str().ok_or(UserError::InvalidUdsPath)?;
    let mut filename = String::new();
    for byte in uds_path.bytes() {
        match byte {
            b'/' => filename.push('_'),
            b'_' => filename.push_str("__"),
            other => {
                filename.push(char::from(other));
            }
        }
    }
    if filename.is_empty() {
        return Err(UserError::EmptyUdsPath);
    }
    Ok(home
        .join(consts::USERS_DB_DIR)
        .join(format!("{filename}.toml")))
}

pub fn users_db_path(uds_path: &Path) -> Result<PathBuf> {
    let home = env::var_os("HOME")
        .map(PathBuf::from)
        .ok_or(UserError::HomeNotSet)?;
    db_path_for_home(&home, uds_path)
}

pub(super) fn load_db(path: &Path) -> Result<UsersDB> {
    let mut file = match OpenOptions::new().read(true).open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(UsersDB::new()),
        Err(error) => {
            return Err(UserError::DatabaseIo {
                operation: "opening",
                path: path.to_owned(),
                source: error,
            });
        }
    };
    let mut contents = String::new();
    file.read_to_string(&mut contents)
        .map_err(|source| UserError::DatabaseIo {
            operation: "reading",
            path: path.to_owned(),
            source,
        })?;
    toml::from_str(&contents).map_err(|source| UserError::DatabaseParse {
        path: path.to_owned(),
        source,
    })
}

pub(super) fn save_db(path: &Path, db: &UsersDB) -> Result<()> {
    let parent = path.parent().ok_or(UserError::MissingDatabaseParent)?;
    fs::create_dir_all(parent).map_err(|source| UserError::DatabaseIo {
        operation: "creating directory for",
        path: parent.to_owned(),
        source,
    })?;
    let contents = toml::to_string_pretty(db).map_err(UserError::DatabaseSerialize)?;
    let mut options = OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(path).map_err(|source| UserError::DatabaseIo {
        operation: "opening",
        path: path.to_owned(),
        source,
    })?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        file.set_permissions(fs::Permissions::from_mode(0o600))
            .map_err(|source| UserError::DatabaseIo {
                operation: "setting permissions on",
                path: path.to_owned(),
                source,
            })?;
    }
    file.write_all(contents.as_bytes())
        .map_err(|source| UserError::DatabaseIo {
            operation: "writing",
            path: path.to_owned(),
            source,
        })
}

pub(super) fn rename_user(
    db: &mut UsersDB,
    config_id: &str,
    user_name: &str,
    new_user_name: &str,
) -> Result<()> {
    if user_name.trim().is_empty() || new_user_name.trim().is_empty() {
        return Err(UserError::EmptyUserName);
    }

    let users = db
        .get_mut(config_id)
        .ok_or_else(|| UserError::ConfigUsersNotFound(config_id.to_owned()))?;
    if !users.contains_key(user_name) {
        return Err(UserError::UserNotFound {
            user: user_name.to_owned(),
            config: config_id.to_owned(),
        });
    }
    if user_name == new_user_name {
        return Ok(());
    }
    if users.contains_key(new_user_name) {
        return Err(UserError::UserAlreadyExists {
            user: new_user_name.to_owned(),
            config: config_id.to_owned(),
        });
    }

    let record = users
        .remove(user_name)
        .ok_or_else(|| UserError::UserNotFound {
            user: user_name.to_owned(),
            config: config_id.to_owned(),
        })?;
    users.insert(new_user_name.to_owned(), record);
    Ok(())
}

pub async fn apply_saved_preferences(
    config_id: &str,
    config_text: String,
    core_tag: &str,
) -> Result<String> {
    let path = super::users_db_path(&crate::config::get_or_panic().server.uds_path)?;
    let db = load_db(&path)?;
    let Some(users) = db.get(config_id).filter(|users| !users.is_empty()) else {
        return Ok(config_text);
    };

    super::manager::reconcile_users(&config_text, &core_tag, users)
}
