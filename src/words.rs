//! Every sentence shottie shows, help text included: its voice, in one place.
//! The rest of the code builds reports from data and never writes a sentence.

use crate::output::{accent, folder};
use crate::report::{Init, Line, Mark, Problem};

pub const ABOUT: &str = "Capture screenshots of an app's screens and states, from flow files";
pub const JSON: &str = "Print JSON, even in a terminal";
pub const INIT: &str = "Write a commented shottie.yaml in this folder";
pub const CHECK: &str = "Check a flow against its adapter, running nothing";
pub const FLOW: &str = "The flow's name: its file's name without the ending";

pub const NO_CONFIG: &str = "no shottie.yaml in this folder or any above it";
pub const RUN_INIT: &str = "run shottie init";
pub const CONFIG_EXISTS: &str = "shottie.yaml already exists here";
pub const BAD_FLOW_NAME: &str = "a flow's name may hold only letters, digits, - and _";
pub const BAD_CAPTURE_NAME: &str = "a capture's name may hold only letters, digits, - and _";
pub const ONE_TARGET: &str = "a target has exactly one of label, id or point";
pub const NOT_ONE_STEP: &str = "a step has exactly one of open, tap, type, wait or capture";

pub fn bad_config(what: &str) -> String {
    format!("shottie.yaml: {what}")
}

pub fn no_flow(name: &str, flows: &str) -> String {
    format!("no flow named {name} in {flows}")
}

pub fn bad_flow(name: &str, what: &str) -> String {
    format!("{name}.yaml: {what}")
}

pub fn unknown_step(key: &str) -> String {
    format!("unknown step {key}")
}

/// What `init` did.
pub fn init(report: &Init) -> Vec<Line> {
    vec![
        (
            Mark::Done,
            format!("created a shottie project in {}", folder(&report.folder)),
        ),
        (
            Mark::Hint,
            format!("open {} and list your adapters", accent(&report.config)),
        ),
    ]
}

/// Why a command could not start: each problem, then its hint.
pub fn refused(problems: &[Problem]) -> Vec<Line> {
    problems
        .iter()
        .flat_map(|p| {
            let hint = p.hint.iter().map(|h| (Mark::Hint, h.clone()));
            std::iter::once((Mark::Failed, p.text.clone())).chain(hint)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use crate::output::text;
    use crate::report::{Problem, Refused, Report};

    use super::*;

    #[test]
    fn init_says_where_and_what_next() {
        console::set_colors_enabled(false);
        let report = Init {
            ok: true,
            config: "shottie.yaml".into(),
            folder: PathBuf::from("/Users/ana/my-app"),
        };
        assert_eq!(
            text(&report.lines()),
            "◆ created a shottie project in ana/my-app\n> open shottie.yaml and list your adapters"
        );
    }

    #[test]
    fn a_refusal_shows_each_problem_and_its_hint() {
        console::set_colors_enabled(false);
        let exists = Refused::new(vec![Problem::new(CONFIG_EXISTS)]);
        assert_eq!(text(&exists.lines()), "■ shottie.yaml already exists here");
        let missing = Refused::new(vec![Problem {
            hint: Some(RUN_INIT.into()),
            ..Problem::new(NO_CONFIG)
        }]);
        assert_eq!(
            text(&missing.lines()),
            "■ no shottie.yaml in this folder or any above it\n> run shottie init"
        );
    }
}
