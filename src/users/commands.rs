use super::UserError;
use super::{
    db::{load_db, rename_user, save_db, users_db_path},
    manager::manager_for_core_tag,
    model::{UserChange, UserRecord},
};
use crate::{
    cli::UsersCommands,
    client::{self, PCWClient},
    config,
};
use std::process::ExitCode;

type Result<T> = std::result::Result<T, UserError>;

pub async fn execute(client: &mut PCWClient, action: UsersCommands) -> ExitCode {
    if let Err(error) = execute_inner(client, action).await {
        eprintln!("User operation failed: {error}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

async fn execute_inner(client: &mut PCWClient, action: UsersCommands) -> Result<()> {
    match action {
        UsersCommands::List { config_id } => {
            let path = users_db_path(&config::get_or_panic().server.uds_path)?;
            let db = load_db(&path)?;
            let users = db.get(&config_id);
            match users {
                Some(users) if !users.is_empty() => {
                    for (user_name, user) in users {
                        println!(
                            "{user_name}\tinbound-tags={}\tid={}\tshort-id={}",
                            user.inbound_tags.join(","),
                            user.id.as_deref().unwrap_or(""),
                            user.short_id.as_deref().unwrap_or("")
                        );
                    }
                }
                _ => println!("No users found for config {config_id}."),
            }
        }
        UsersCommands::Rename {
            config_id,
            user_name,
            new_user_name,
        } => {
            let path = users_db_path(&config::get_or_panic().server.uds_path)?;
            let mut db = load_db(&path)?;
            rename_user(&mut db, &config_id, &user_name, &new_user_name)?;
            save_db(&path, &db)?;
            println!("User {user_name} renamed to {new_user_name} in config {config_id}.");
        }
        UsersCommands::Add {
            config_id,
            user_name,
            inbound_tags,
            id,
            password,
            flow,
            email,
            fragment_pattern,
            short_id,
        } => {
            let record = UserRecord {
                inbound_tags,
                email,
                fragment_pattern,
                short_id,
                id: Some(id),
                password,
                flow,
            };
            change_user(
                client,
                &config_id,
                &user_name,
                UserChange::Add {
                    user_name: &user_name,
                    record: &record,
                },
                Some(record.clone()),
            )
            .await?;
            println!("User {user_name} added to config {config_id}.");
        }
        UsersCommands::Edit {
            config_id,
            user_name,
            inbound_tags,
            id,
            password,
            flow,
            email,
            fragment_pattern,
            short_id,
        } => {
            let path = users_db_path(&config::get_or_panic().server.uds_path)?;
            let mut db = load_db(&path)?;
            let users = db
                .get_mut(&config_id)
                .ok_or_else(|| UserError::ConfigUsersNotFound(config_id.clone()))?;
            let old = users
                .get(&user_name)
                .ok_or_else(|| UserError::UserNotFound {
                    user: user_name.clone(),
                    config: config_id.clone(),
                })?
                .clone();
            if inbound_tags.is_none()
                && id.is_none()
                && password.is_none()
                && flow.is_none()
                && email.is_none()
                && fragment_pattern.is_none()
                && short_id.is_none()
            {
                return Err(UserError::NoFieldsToUpdate);
            }
            let mut new = old.clone();
            if let Some(inbound_tags) = inbound_tags {
                new.inbound_tags = inbound_tags;
            }
            if let Some(id) = id {
                new.id = Some(id);
            }
            if let Some(password) = password {
                new.password = Some(password);
            }
            if let Some(flow) = flow {
                new.flow = Some(flow);
            }
            if let Some(email) = email {
                new.email = Some(email);
            }
            if let Some(fragment_pattern) = fragment_pattern {
                new.fragment_pattern = Some(fragment_pattern);
            }
            if let Some(short_id) = short_id {
                new.short_id = Some(short_id);
            }
            change_user(
                client,
                &config_id,
                &user_name,
                UserChange::Edit {
                    user_name: &user_name,
                    old: &old,
                    new: &new,
                },
                Some(new.clone()),
            )
            .await?;
            println!("User {user_name} updated for config {config_id}.");
        }
        UsersCommands::Delete {
            config_id,
            user_name,
        } => {
            let path = users_db_path(&config::get_or_panic().server.uds_path)?;
            let db = load_db(&path)?;
            let record = db
                .get(&config_id)
                .and_then(|users| users.get(&user_name))
                .ok_or_else(|| UserError::UserNotFound {
                    user: user_name.clone(),
                    config: config_id.clone(),
                })?
                .clone();
            change_user(
                client,
                &config_id,
                &user_name,
                UserChange::Delete {
                    user_name: &user_name,
                    record: &record,
                },
                None,
            )
            .await?;
            println!("User {user_name} deleted from config {config_id}.");
        }
    }
    Ok(())
}

async fn change_user(
    client: &mut PCWClient,
    config_id: &str,
    user_name: &str,
    change: UserChange<'_>,
    replacement: Option<UserRecord>,
) -> Result<()> {
    let path = users_db_path(&config::get_or_panic().server.uds_path)?;
    let mut db = load_db(&path)?;
    let config_entry = client
        .configs
        .list()
        .await
        .map_err(|source| UserError::Backend {
            operation: "listing backend configs",
            source,
        })?
        .into_iter()
        .find(|config| config.config_id == config_id)
        .ok_or_else(|| UserError::BackendConfigNotFound(config_id.to_owned()))?;
    let manager = manager_for_core_tag(&config_entry.core_tag)?;
    let config_text = client
        .configs
        .get(config_id.to_owned())
        .await
        .map_err(|source| UserError::Backend {
            operation: "reading backend config",
            source,
        })?;

    let users = db.entry(config_id.to_owned()).or_default();
    if matches!(change, UserChange::Add { .. }) && users.contains_key(user_name) {
        return Err(UserError::UserAlreadyExists {
            user: user_name.to_owned(),
            config: config_id.to_owned(),
        });
    }
    if let Some(replacement) = replacement {
        users.insert(user_name.to_owned(), replacement);
    } else {
        users.remove(user_name);
        if users.is_empty() {
            db.remove(config_id);
        }
    }

    let old_db = load_db(&path)?;
    save_db(&path, &db)?;
    if let Err(error) = manager
        .apply_change(client, config_id, &config_text, change)
        .await
    {
        if let Err(rollback_error) = save_db(&path, &old_db) {
            return Err(UserError::DatabaseRollback {
                source: Box::new(error),
                rollback: Box::new(rollback_error),
            });
        }
        return Err(error);
    }
    if config_entry.state == client::proto::config::State::Running as i32
        && manager.requires_restart()
    {
        client
            .management
            .restart(config_id.to_owned())
            .await
            .map_err(|source| UserError::Restart { source })?;
    }
    Ok(())
}
