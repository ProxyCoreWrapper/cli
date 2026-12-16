use clap::{CommandFactory, ValueEnum};
use clap_complete::{Shell, generate_to};

include!("src/cli.rs");

fn main() -> std::io::Result<()> {
    std::fs::create_dir_all("autocompletion")?;

    for &shell in Shell::value_variants() {
        generate_to(shell, &mut Cli::command(), "pcw-cli", "autocompletion")?;
    }

    tonic_prost_build::compile_protos("proto-files/backend.proto")
}
