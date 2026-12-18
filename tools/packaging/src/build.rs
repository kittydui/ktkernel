use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result};

use crate::config::Config;
use crate::pack;

fn run_command(
    program: &Path,
    args: &[&str],
) -> Result<()> {
    let status = Command::new(program)
        .args(args)
        .status()
        .with_context(|| format!("Failed to execute {}", program.display()))?;

    if !status.success() {
        anyhow::bail!(
            "Command failed with exit code: {}",
            status.code().unwrap_or(-1)
        );
    }

    Ok(())
}

fn copy_file(
    source: &Path,
    destination: &Path,
) -> Result<()> {
    if !source.is_file() {
        anyhow::bail!("Required file not found: {}", source.display());
    }

    if let Some(parent) = destination.parent() {
        std::fs::create_dir_all(parent)?;
    }

    std::fs::copy(source, destination)
        .with_context(|| {
            format!(
                "Failed to copy {} to {}",
                source.display(),
                destination.display()
            )
        })?;

    Ok(())
}

fn find_limine_tool(
    limine_dir: &Path,
    explicit_path: Option<&Path>,
) -> Result<PathBuf> {
    if let Some(path) = explicit_path {
        if path.is_file() {
            return Ok(path.to_path_buf());
        }

        anyhow::bail!("Limine utility not found: {}", path.display());
    }

    #[cfg(windows)]
    let names = ["limine.exe", "limine"];

    #[cfg(not(windows))]
    let names = ["limine"];

    for name in names {
        let path = limine_dir.join(name);

        if path.is_file() {
            return Ok(path);
        }
    }

    anyhow::bail!(
        "Could not find the Limine utility in {}. \
         Pass its location using --limine-tool.",
        limine_dir.display()
    )
}

fn prepare_root(
    root: &Path,
) -> Result<()> {
    // Only remove the dedicated staging directory.
    if root.exists() {
        if !root.is_dir() {
            anyhow::bail!(
                "Staging path is not a directory: {}",
                root.display()
            );
        }

        std::fs::remove_dir_all(root)
            .with_context(|| format!("Failed to clean {}", root.display()))?;
    }

    std::fs::create_dir_all(root)?;

    Ok(())
}

pub fn build(
    config: &Config,
    config_path: &Path,
    source: &Path,
    output: &Path,
    limine_dir: &Path,
    xorriso: &Path,
    limine_tool: Option<&Path>,
) -> Result<()> {
    let output = if output.is_absolute() {
        output.to_path_buf()
    } else {
        std::env::current_dir()?.join(output)
    };

    let output_dir = output
        .parent()
        .context("Output ISO path must have a parent directory")?;

    std::fs::create_dir_all(output_dir)?;

    let root = output_dir.join("root");
    let system_root = root.join("system");
    let boot_root = root.join("boot");

    let kernel_source = source.join("kernel/kernel.elf");
    let kernel_destination = boot_root.join("kernel");

    let limine_config = config_path
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join("limine.conf");

    let limine_dir = PathBuf::from("./limine");
    let limine_tool = limine_dir.join("limine");

    prepare_root(&root)?;

    // Stage the kernel.
    copy_file(
        &kernel_source,
        &kernel_destination,
    )?;

    // Stage the system filesystem.
    pack::package(
        config,
        config_path,
        &system_root,
    )?;

    // Create the system TAR archive.
    pack::create_archive(
        &system_root,
        &boot_root.join("system.tar"),
    )?;

    // Stage Limine configuration and boot files.
    copy_file(
        &limine_config,
        &root.join("limine.conf"),
    )?;

    copy_file(
        &limine_dir.join("limine-bios.sys"),
        &root.join("limine-bios.sys"),
    )?;

    copy_file(
        &limine_dir.join("limine-bios-cd.bin"),
        &root.join("limine-bios-cd.bin"),
    )?;

    copy_file(
        &limine_dir.join("limine-uefi-cd.bin"),
        &root.join("limine-uefi-cd.bin"),
    )?;

    copy_file(
        &limine_dir.join("BOOTX64.EFI"),
        &root.join("EFI/BOOT/BOOTX64.EFI"),
    )?;

    // Generate the ISO.
    let root_arg = root.to_string_lossy().into_owned();
    let output_arg = output.to_string_lossy().into_owned();

    let status = Command::new(xorriso)
        .args([
            "-as", "mkisofs",
            "-b", "limine-bios-cd.bin",
            "-no-emul-boot",
            "-boot-load-size", "4",
            "-boot-info-table",
            "--efi-boot", "limine-uefi-cd.bin",
            "-efi-boot-part",
            "--efi-boot-image",
            "--protective-msdos-label",
            &root_arg,
            "-o",
            &output_arg,
        ])
        .status()
        .with_context(|| format!("Failed to execute {}", xorriso.display()))?;

    if !status.success() {
        anyhow::bail!("xorriso failed to create the ISO");
    }

    // Install Limine's BIOS boot code.
    let output_arg = output.to_string_lossy().into_owned();

    run_command(
        &limine_tool,
        &[
            "bios-install",
            &output_arg,
        ],
    )?;

    println!("ISO created: {}", output.display());

    Ok(())
}