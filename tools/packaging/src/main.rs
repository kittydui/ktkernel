mod build;
mod config;
mod pack;

use std::path::PathBuf;

use anyhow::Result;
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(
    name = "packaging",
    version,
    about = "Kernel system image packager"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Package the system filesystem into a TAR archive.
    Package {
        #[arg(short, long, default_value = "config/config.toml")]
        config: PathBuf,

        #[arg(short, long, default_value = "build/root/system")]
        output: PathBuf,
    },

    /// Package the kernel and create a bootable ISO.
    Build {
        #[arg(short, long, default_value = "config/config.toml")]
        config: PathBuf,

        /// Directory containing the compiled kernel.
        #[arg(short, long, default_value = "build/debug")]
        source: PathBuf,

        /// Output ISO path.
        #[arg(short, long, default_value = "build/kernel.iso")]
        output: PathBuf,

        /// Directory containing the Limine files and utility.
        #[arg(long, default_value = "build/dependencies/limine")]
        limine_dir: PathBuf,

        /// Path to xorriso, if it is not available through PATH.
        #[arg(long, default_value = "xorriso")]
        xorriso: PathBuf,

        /// Path to the Limine utility, if it is not available in limine-dir.
        #[arg(long)]
        limine_tool: Option<PathBuf>,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Package {
            config,
            output,
        } => {
            let loaded_config = config::Config::load(&config)?;

            pack::package(
                &loaded_config,
                &config,
                &output,
            )?;
        }

        Commands::Build {
            config,
            source,
            output,
            limine_dir,
            xorriso,
            limine_tool,
        } => {
            let loaded_config = config::Config::load(&config)?;

            build::build(
                &loaded_config,
                &config,
                &source,
                &output,
                &limine_dir,
                &xorriso,
                limine_tool.as_deref(),
            )?;
        }
    }

    Ok(())
}