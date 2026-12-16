use crate::{
    cli,
    client::{self, PCWClient},
    messages,
};
use std::process::ExitCode;

pub async fn execute(client: &mut PCWClient, action: cli::ConfigsCommands) -> ExitCode {
    match action {
        cli::ConfigsCommands::Users { action } => {
            return crate::users::execute(client, action).await;
        }
        cli::ConfigsCommands::List => match client.configs.list().await {
            Ok(configs) => print_configs(&configs),
            Err(error) => {
                eprintln!("Error listing configs: {}", messages::format_status(&error));
                return ExitCode::FAILURE;
            }
        },
        cli::ConfigsCommands::Get { config_id } => match client.configs.get(config_id).await {
            Ok(config) => println!("{config}"),
            Err(error) => {
                eprintln!("Error getting config: {}", messages::format_status(&error));
                return ExitCode::FAILURE;
            }
        },
        cli::ConfigsCommands::ExportLinks {
            config_id,
            host,
            user,
        } => {
            let config_entry = match client.configs.list().await {
                Ok(configs) => configs
                    .into_iter()
                    .find(|config| config.config_id == config_id),
                Err(error) => {
                    eprintln!("Error exporting links: {}", messages::format_status(&error));
                    return ExitCode::FAILURE;
                }
            };
            let Some(config_entry) = config_entry else {
                eprintln!("Error exporting links: Config not found: {config_id}");
                return ExitCode::FAILURE;
            };
            let Some(core) = proxy_links_converter::Core::by_name(&config_entry.core_tag) else {
                eprintln!("{}: {}", "Unsupported core", config_entry.core_tag);
                return ExitCode::FAILURE;
            };
            let host = host.or_else(|| crate::config::get_or_panic().overrides.host.clone());
            let config = match client.configs.get(config_id.clone()).await {
                Ok(config) => config,
                Err(error) => {
                    eprintln!("Error exporting links: {}", messages::format_status(&error));
                    return ExitCode::FAILURE;
                }
            };
            let exported = match user {
                Some(user_name) => {
                    let database_path = match crate::users::users_db_path(
                        &crate::config::get_or_panic().server.uds_path,
                    ) {
                        Ok(path) => path,
                        Err(error) => {
                            eprintln!("Error exporting links: {error}");
                            return ExitCode::FAILURE;
                        }
                    };
                    crate::users::export_user_links(
                        &config,
                        &database_path,
                        &config_id,
                        &user_name,
                        core,
                        host.as_deref(),
                    )
                }
                None => core
                    .export(&config, host.as_deref())
                    .map_err(|error| crate::users::UserError::LinkConversion(error.to_string())),
            };
            let result = match exported {
                Ok(result) => result,
                Err(error) => {
                    eprintln!("Error exporting links: {error}");
                    return ExitCode::FAILURE;
                }
            };
            for (direction, items) in [
                ("Inbounds", result.inbounds),
                ("Outbounds", result.outbounds),
            ] {
                if items.is_empty() {
                    continue;
                }
                println!("{direction}:");
                for item in items {
                    match item {
                        proxy_links_converter::ResultItem::Warning { tag, message } => eprintln!(
                            "Warning{}: {message}",
                            tag.as_deref()
                                .map(|t| format!(" ({t})"))
                                .unwrap_or_else(|| "".into())
                        ),
                        proxy_links_converter::ResultItem::Link { tag, uri } => {
                            if let Some(tag) = tag {
                                print!("{tag}: ");
                            }
                            println!("{uri}");
                        }
                    }
                }
            }
        }
        cli::ConfigsCommands::Edit {
            config_id,
            args:
                cli::ConfigArgs {
                    new_config,
                    core_tag,
                    auto_restart,
                },
        } => {
            let config_content = match read_config(new_config) {
                Ok(config) => config,
                Err(error) => {
                    eprintln!("{error}");
                    return ExitCode::FAILURE;
                }
            };

            let configs = match client.configs.list().await {
                Ok(configs) => configs,
                Err(error) => {
                    eprintln!("Error listing backend configs: {error}");
                    return ExitCode::FAILURE;
                }
            };
            let actual_core_tag = match core_tag.clone() {
                Some(core_tag) => core_tag,
                None => match configs
                    .into_iter()
                    .find(|config| config.config_id == config_id)
                {
                    Some(config) => config.core_tag,
                    None => {
                        eprintln!("Config not found: {config_id}");
                        return ExitCode::FAILURE;
                    }
                },
            };

            let config_content = match config_content {
                Some(config_text) => Some(
                    match crate::users::apply_saved_preferences(
                        &config_id,
                        config_text,
                        &actual_core_tag,
                    )
                    .await
                    {
                        Ok(config) => config,
                        Err(error) => {
                            eprintln!("Error applying saved user preferences: {error}");
                            return ExitCode::FAILURE;
                        }
                    },
                ),
                None => None,
            };

            if let Err(error) = client
                .configs
                .edit(config_id, config_content, core_tag, auto_restart)
                .await
            {
                eprintln!("Error editing config: {}", messages::format_status(&error));
                return ExitCode::FAILURE;
            }

            println!("Config updated.");
        }
        cli::ConfigsCommands::Delete { config_id } => {
            if let Err(error) = client.configs.delete(config_id).await {
                eprintln!("Error deleting config: {}", messages::format_status(&error));
                return ExitCode::FAILURE;
            }

            println!("Config deleted.");
        }
    }

    ExitCode::SUCCESS
}

fn print_configs(configs: &[client::proto::Config]) {
    if configs.is_empty() {
        println!("No configurations found.");
        return;
    }

    let id_header = "CONFIG ID";
    let core_header = "CORE";
    let auto_restart_header = "AUTO_RESTART";
    let state_header = "STATE";
    let id_width = configs
        .iter()
        .map(|config| config.config_id.len())
        .max()
        .unwrap_or(0)
        .max(id_header.len());
    let core_width = configs
        .iter()
        .map(|config| config.core_tag.len())
        .max()
        .unwrap_or(0)
        .max(core_header.len());
    let auto_restart_width = auto_restart_header.len();

    println!(
        "{:<id_width$}  {:<core_width$}  {:<auto_restart_width$}  {}",
        id_header,
        core_header,
        auto_restart_header,
        state_header,
        id_width = id_width,
        core_width = core_width,
        auto_restart_width = auto_restart_width
    );
    println!(
        "{:<id_width$}  {:<core_width$}  {:<auto_restart_width$}  {}",
        "-".repeat(id_width),
        "-".repeat(core_width),
        "-".repeat(auto_restart_width),
        "-".repeat(state_header.len()),
        id_width = id_width,
        core_width = core_width
    );

    for config in configs {
        let state = client::proto::config::State::try_from(config.state)
            .map(|state| state.as_str_name())
            .unwrap_or("UNKNOWN");
        println!(
            "{:<id_width$}  {:<core_width$}  {:<auto_restart_width$}  {state}",
            config.config_id,
            config.core_tag,
            config.auto_restart,
            id_width = id_width,
            core_width = core_width,
            auto_restart_width = auto_restart_width
        );
    }
}

fn read_config(new_config: Option<String>) -> Result<Option<String>, String> {
    match new_config {
        Some(path) if path == "-" => {
            println!("Reading config from stdin...");
            let mut buffer = String::new();
            std::io::stdin()
                .read_line(&mut buffer)
                .map_err(|error| format!("Error reading from stdin: {error}"))?;
            Ok(Some(buffer.trim().to_string()))
        }
        Some(path) => std::fs::read_to_string(path)
            .map(Some)
            .map_err(|error| format!("Error reading config file: {error}")),
        None => Ok(None),
    }
}
