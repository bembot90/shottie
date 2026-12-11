//! The reports commands end with: data, which `output` prints as JSON or as
//! the text `words` writes for it.

use std::env;
use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::words;

/// One thing that went wrong, as every command reports it.
#[derive(Serialize, Debug, PartialEq)]
pub struct Problem {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub step: Option<usize>,
    #[serde(rename = "problem")]
    pub text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub supported: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hint: Option<String>,
}

impl Problem {
    pub fn new(problem: impl Into<String>) -> Self {
        Problem {
            step: None,
            text: problem.into(),
            supported: None,
            hint: None,
        }
    }
}

/// What a line of text is, shown by the mark it starts with.
pub enum Mark {
    Done,
    Failed,
    Hint,
    /// A detail under a line, after a two-space indent.
    Detail,
}

pub type Line = (Mark, String);

/// A command's report: JSON as it serializes, text as its lines.
pub trait Report: Serialize {
    fn ok(&self) -> bool;
    fn lines(&self) -> Vec<Line>;
}

/// A command that could not start, such as one that found no config.
#[derive(Serialize)]
pub struct Refused {
    ok: bool,
    problems: Vec<Problem>,
}

impl Refused {
    pub fn new(problems: Vec<Problem>) -> Self {
        Refused {
            ok: false,
            problems,
        }
    }
}

impl Report for Refused {
    fn ok(&self) -> bool {
        false
    }
    fn lines(&self) -> Vec<Line> {
        words::refused(&self.problems)
    }
}

/// `init` wrote the config.
#[derive(Serialize)]
pub struct Init {
    pub ok: bool,
    pub config: String,
    #[serde(skip)]
    pub folder: PathBuf,
}

impl Report for Init {
    fn ok(&self) -> bool {
        self.ok
    }
    fn lines(&self) -> Vec<Line> {
        words::init(self)
    }
}

/// `check` compared a flow against its adapter.
#[derive(Serialize)]
pub struct Check {
    pub ok: bool,
    pub flow: String,
    /// Left out when the flow couldn't be read.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub adapter: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub problems: Vec<Problem>,
}

impl Report for Check {
    fn ok(&self) -> bool {
        self.ok
    }
    fn lines(&self) -> Vec<Line> {
        words::check(&self.flow, self.adapter.as_deref(), &self.problems)
    }
}

/// `run` ran each flow it was given, in order.
#[derive(Serialize)]
pub struct Run {
    pub ok: bool,
    pub flows: Vec<FlowRun>,
}

/// One flow's part of a run.
#[derive(Serialize)]
pub struct FlowRun {
    pub flow: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub adapter: Option<String>,
    pub ok: bool,
    pub captures: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub problems: Vec<Problem>,
    /// Whether it passed its check and went to the adapter.
    #[serde(skip)]
    pub ran: bool,
}

impl Report for Run {
    fn ok(&self) -> bool {
        self.ok
    }
    fn lines(&self) -> Vec<Line> {
        self.flows.iter().flat_map(Report::lines).collect()
    }
}

impl Report for FlowRun {
    fn ok(&self) -> bool {
        self.ok
    }
    fn lines(&self) -> Vec<Line> {
        words::run(self)
    }
}

/// `path` as a report shows it: relative to the current folder when it is
/// under it, whole otherwise.
pub fn path(path: &Path) -> String {
    let here = env::current_dir().unwrap_or_default();
    path.strip_prefix(&here)
        .unwrap_or(path)
        .display()
        .to_string()
}
