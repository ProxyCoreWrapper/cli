use clap::{Args, Parser, Subcommand};

#[derive(Args, Debug)]
#[group(required = true, multiple = true)]
pub struct ConfigArgs {
    /// Path to the new configuration file, or `-` to read from stdin.
    #[arg(short, long, value_name = "PATH")]
    pub new_config: Option<String>,
    /// Core tag used to start the configuration.
    #[arg(short, long)]
    pub core_tag: Option<String>,
    /// Start this configuration automatically when the backend starts.
    #[arg(long, value_name = "BOOL")]
    pub auto_restart: Option<bool>,
}

#[derive(Subcommand, Debug)]
pub enum ConfigsCommands {
    /// List all configurations and their current state.
    List,
    /// Print the contents of a configuration.
    Get {
        /// Configuration identifier.
        config_id: String,
    },
    /// Export supported proxy links from a configuration.
    ExportLinks {
        /// Configuration identifier.
        config_id: String,
        /// Override the host used for exported inbound links.
        #[arg(long, value_name = "HOST")]
        host: Option<String>,
        /// Export links using a configured user record.
        #[arg(long, value_name = "USER")]
        user: Option<String>,
    },
    /// Manage config-scoped users and their proxy-core credentials.
    Users {
        #[command(subcommand)]
        action: UsersCommands,
    },
    /// Create or update a configuration.
    Edit {
        /// Configuration identifier.
        config_id: String,
        #[command(flatten)]
        args: ConfigArgs,
    },
    /// Delete a configuration.
    Delete {
        /// Configuration identifier.
        config_id: String,
    },
}

#[derive(Subcommand, Debug)]
pub enum UsersCommands {
    /// List users associated with a configuration.
    List {
        /// Configuration identifier.
        config_id: String,
    },
    /// Rename a user in the local database for a configuration.
    Rename {
        /// Configuration identifier.
        config_id: String,
        /// Current user record name.
        user_name: String,
        /// New user record name.
        new_user_name: String,
    },
    /// Add a user and apply its credentials to the selected inbound tags.
    Add {
        /// Configuration identifier.
        config_id: String,
        /// User record name.
        user_name: String,
        /// Inbound tags to associate with this user.
        #[arg(long = "inbound-tag", required = true, value_name = "TAG")]
        inbound_tags: Vec<String>,
        /// Credential ID or username applied to the proxy core.
        #[arg(long, value_name = "ID")]
        id: String,
        /// Credential password.
        #[arg(long, value_name = "PASSWORD")]
        password: Option<String>,
        /// User flow override.
        #[arg(long, value_name = "FLOW")]
        flow: Option<String>,
        /// Export link email.
        #[arg(long, value_name = "EMAIL")]
        email: Option<String>,
        /// Export link fragment pattern.
        #[arg(long, value_name = "PATTERN")]
        fragment_pattern: Option<String>,
        /// Reality short ID used when exporting links.
        #[arg(long, value_name = "SHORT_ID")]
        short_id: Option<String>,
    },
    /// Update a user's data and associated inbound tags.
    Edit {
        /// Configuration identifier.
        config_id: String,
        /// User record name.
        user_name: String,
        /// Replace the associated inbound tags.
        #[arg(long = "inbound-tag", value_name = "TAG", num_args = 1..)]
        inbound_tags: Option<Vec<String>>,
        /// Replace the credential ID or username.
        #[arg(long, value_name = "ID")]
        id: Option<String>,
        /// Replace the credential password.
        #[arg(long, value_name = "PASSWORD")]
        password: Option<String>,
        /// Replace the user flow.
        #[arg(long, value_name = "FLOW")]
        flow: Option<String>,
        /// Replace the export link email.
        #[arg(long, value_name = "EMAIL")]
        email: Option<String>,
        /// Replace the export link fragment pattern.
        #[arg(long, value_name = "PATTERN")]
        fragment_pattern: Option<String>,
        /// Replace the Reality short ID used when exporting links.
        #[arg(long, value_name = "SHORT_ID")]
        short_id: Option<String>,
    },
    /// Remove a user and its credentials from the selected inbounds.
    Delete {
        /// Configuration identifier.
        config_id: String,
        /// User record name.
        user_name: String,
    },
}

#[derive(Subcommand, Debug)]
pub enum ManagementCommands {
    /// Start a configuration.
    Start {
        /// Configuration identifier.
        config_id: String,
    },
    /// Restart a configuration.
    Restart {
        /// Configuration identifier.
        config_id: String,
    },
    /// Stop a configuration.
    Stop {
        /// Configuration identifier.
        config_id: String,
    },
    /// Stream logs from a running configuration.
    Logs {
        /// Configuration identifier.
        config_id: String,
    },
}

#[derive(Subcommand, Debug)]
pub enum Sections {
    /// Create, inspect, update, and delete configurations.
    Configs {
        #[command(subcommand)]
        action: ConfigsCommands,
    },
    /// Start, stop, restart, and inspect configuration processes.
    Management {
        #[command(subcommand)]
        action: ManagementCommands,
    },
}

#[derive(Parser, Debug)]
#[command(
    version,
    about = "Command-line client for the ProxyCoreWrapper backend"
)]
pub struct Cli {
    #[command(subcommand)]
    pub section: Sections,
}
