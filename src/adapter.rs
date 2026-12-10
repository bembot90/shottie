//! Talking to an adapter: the only module that starts another program.
//! An adapter is any program, so its answer is read as untrusted.

use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::config::Config;
use crate::flow::{Flow, Step};
use crate::report::Problem;
use crate::words;

/// The steps and target kinds an adapter takes, its answer to `describe`.
#[derive(Deserialize)]
pub struct Supports {
    pub steps: Vec<String>,
    pub targets: Vec<String>,
}

/// What happened at one step.
#[derive(Deserialize)]
pub struct StepResult {
    pub ok: bool,
    pub problem: Option<String>,
}

/// The adapter's answer to `run`: one result for each step it ran.
#[derive(Deserialize)]
pub struct RunResult {
    pub steps: Vec<StepResult>,
}

/// What `run` hands an adapter on its standard input.
#[derive(Serialize)]
struct Handed<'a> {
    flow: &'a str,
    output: &'a Path,
    steps: &'a [Step],
}

/// What the adapter named `adapter` supports.
pub fn describe(config: &Config, adapter: &str) -> Result<Supports, Problem> {
    ask(config, adapter, "describe", "")
}

/// Runs `flow` on its adapter, which writes its images in `output`.
pub fn run(config: &Config, flow: &Flow, output: &Path) -> Result<RunResult, Problem> {
    let handed = Handed {
        flow: &flow.name,
        output,
        steps: &flow.steps,
    };
    let input = serde_json::to_string(&handed).unwrap_or_default();
    ask(config, &flow.adapter, "run", &input)
}

/// Starts the adapter's command with `verb` added, hands it `input` and
/// reads its answer as a `T`.
fn ask<T: DeserializeOwned>(
    config: &Config,
    adapter: &str,
    verb: &str,
    input: &str,
) -> Result<T, Problem> {
    let command = config.adapters.get(adapter).ok_or_else(|| Problem {
        hint: Some(words::add_adapter(adapter)),
        ..Problem::new(words::adapter_not_in_config(adapter))
    })?;
    let answer = Command::new("sh")
        .arg("-c")
        .arg(format!("{command} {verb}"))
        .current_dir(&config.root)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .and_then(|mut child| {
            // An adapter that exits without reading its input is judged by its answer.
            let _ = child
                .stdin
                .take()
                .map(|mut stdin| stdin.write_all(input.as_bytes()));
            child.wait_with_output()
        });
    let (said, stderr) = match answer {
        Ok(answer) => (
            answer
                .status
                .success()
                .then(|| serde_json::from_slice(&answer.stdout).ok())
                .flatten(),
            String::from_utf8_lossy(&answer.stderr).into_owned(),
        ),
        Err(e) => (None, e.to_string()),
    };
    said.ok_or_else(|| {
        let last = stderr.trim_end().lines().last().filter(|l| !l.is_empty());
        Problem::new(words::no_answer(adapter, verb, last))
    })
}
