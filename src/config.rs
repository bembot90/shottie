//! The project's config, `shottie.yaml`: where flows and images live, and
//! the adapters that run them.

use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::report::Problem;
use crate::words;

pub const FILE: &str = "shottie.yaml";
const TEMPLATE: &str = include_str!("../templates/shottie.yaml");

#[cfg_attr(
    not(test),
    expect(dead_code, reason = "check and run read it, in part 001")
)]
pub struct Config {
    /// The folder holding shottie.yaml.
    pub root: PathBuf,
    pub flows: PathBuf,
    pub output: PathBuf,
    /// Each adapter's name, and the command that starts it.
    pub adapters: BTreeMap<String, String>,
}

/// The config as the file writes it.
#[derive(Deserialize)]
struct Written {
    flows: PathBuf,
    output: PathBuf,
    adapters: BTreeMap<String, String>,
}

/// The config in `start` or the nearest folder above it, with `flows` and
/// `output` made absolute.
pub fn find(start: &Path) -> Result<Config, Problem> {
    let file = start
        .ancestors()
        .map(|folder| folder.join(FILE))
        .find(|file| file.is_file())
        .ok_or_else(|| Problem {
            hint: Some(words::RUN_INIT.into()),
            ..Problem::new(words::NO_CONFIG)
        })?;
    let written: Written = fs::read_to_string(&file)
        .map_err(|e| e.to_string())
        .and_then(|text| yaml_serde::from_str(&text).map_err(|e| e.to_string()))
        .map_err(|what| Problem::new(words::bad_config(&what)))?;
    let root = file.parent().unwrap_or(start).to_path_buf();
    Ok(Config {
        flows: root.join(written.flows),
        output: root.join(written.output),
        adapters: written.adapters,
        root,
    })
}

/// Writes the commented config in `folder`, unless one is already there.
pub fn init(folder: &Path) -> Result<(), Problem> {
    File::create_new(folder.join(FILE))
        .and_then(|mut file| file.write_all(TEMPLATE.as_bytes()))
        .map_err(|e| match e.kind() {
            ErrorKind::AlreadyExists => Problem::new(words::CONFIG_EXISTS),
            _ => Problem::new(words::bad_config(&e.to_string())),
        })
}

#[cfg(test)]
mod tests {
    use std::env;

    use super::*;

    #[test]
    fn find_reads_the_config_two_folders_up() -> Result<(), Box<dyn std::error::Error>> {
        let root = env::temp_dir().join(format!("shottie-find-{}", std::process::id()));
        let start = root.join("a/b");
        fs::create_dir_all(&start)?;
        fs::write(
            root.join(FILE),
            "flows: shottie/flows\noutput: /tmp/shots\nadapters:\n  web: run-web\n",
        )?;
        let config = find(&start);
        fs::remove_dir_all(&root)?;
        let config = config.map_err(|p| p.text)?;
        assert_eq!(config.root, root);
        assert_eq!(config.flows, root.join("shottie/flows"));
        assert_eq!(config.output, PathBuf::from("/tmp/shots"));
        assert_eq!(config.adapters["web"], "run-web");
        Ok(())
    }
}
