use crate::{cli, client::PCWClient, messages};
use std::process::ExitCode;

pub async fn execute(client: &mut PCWClient, action: cli::ManagementCommands) -> ExitCode {
    match action {
        cli::ManagementCommands::Start { config_id } => {
            if let Err(error) = client.management.start(config_id).await {
                eprintln!(
                    "Error starting service: {}",
                    messages::format_status(&error)
                );
                return ExitCode::FAILURE;
            }

            println!("Service started.");
        }
        cli::ManagementCommands::Restart { config_id } => {
            if let Err(error) = client.management.restart(config_id).await {
                eprintln!(
                    "Error restarting service: {}",
                    messages::format_status(&error)
                );
                return ExitCode::FAILURE;
            }

            println!("Service restarted.");
        }
        cli::ManagementCommands::Stop { config_id } => {
            if let Err(error) = client.management.stop(config_id).await {
                eprintln!(
                    "Error stopping service: {}",
                    messages::format_status(&error)
                );
                return ExitCode::FAILURE;
            }

            println!("Service stopped.");
        }
        cli::ManagementCommands::Logs { config_id } => {
            if let Err(error) = client.management.print_log_stream(config_id).await {
                eprintln!(
                    "Error receiving log stream: {}",
                    messages::format_status(&error)
                );
                return ExitCode::FAILURE;
            }
        }
    }

    ExitCode::SUCCESS
}
