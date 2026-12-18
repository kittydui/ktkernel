use std::path::{Path, PathBuf};

use anyhow::{Context, Result};

use crate::config::Config;

fn copy_resource(
    config_path: &Path,
    resource: &str,
    destination: &Path,
) -> Result<()> {
    let source = config_path
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join(resource);

    if !source.is_file() {
        anyhow::bail!(
            "Resource does not exist: {}",
            source.display()
        );
    }

    if let Some(parent) = destination.parent() {
        std::fs::create_dir_all(parent)?;
    }

    std::fs::copy(&source, destination)
        .with_context(|| {
            format!(
                "Failed to copy {} to {}",
                source.display(),
                destination.display()
            )
        })?;

    Ok(())
}

fn copy_resources(
    config_path: &Path,
    resources: &std::collections::HashMap<String, String>,
    destination: &Path,
    category: &str,
) -> Result<()> {
    for (name, resource) in resources {
        let file_name = Path::new(resource)
            .file_name()
            .context("Resource path has no filename")?;

        let output = destination
            .join(category)
            .join(file_name);

        copy_resource(
            config_path,
            resource,
            &output,
        )
            .with_context(|| format!("Failed to package resource '{name}'"))?;
    }

    Ok(())
}

pub fn package(
    config: &Config,
    config_path: &Path,
    output: &Path,
) -> Result<()> {
    std::fs::create_dir_all(output)?;

    copy_resources(
        config_path,
        &config.system.fonts,
        output,
        "fonts",
    )?;

    copy_resources(
        config_path,
        &config.system.modules,
        output,
        "modules",
    )?;

    Ok(())
}

pub fn create_archive(
    system_root: &Path,
    output: &Path,
) -> Result<()> {
    if let Some(parent) = output.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let file = std::fs::File::create(output)
        .with_context(|| format!("Failed to create archive: {}", output.display()))?;

    let mut archive = tar::Builder::new(file);

    archive
        .append_dir_all(".", system_root)
        .context("Failed to add system files to TAR archive")?;

    archive.finish()
        .context("Failed to finish TAR archive")?;

    Ok(())
}