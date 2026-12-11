//! Every sentence shottie shows, help text included: its voice, in one place.
//! The rest of the code builds reports from data and never writes a sentence.

use crate::output::{accent, folder};
use crate::report::{FlowRun, Init, Line, Mark, Problem};

pub const ABOUT: &str = "Capture screenshots of an app's screens and states, from flow files";
pub const JSON: &str = "Print JSON, even in a terminal";
pub const INIT: &str = "Write a commented shottie.yaml in this folder";
pub const CHECK: &str = "Check a flow against its adapter, running nothing";
pub const FLOW: &str = "The flow's name: its file's name without the ending";
pub const RUN: &str = "Run flows on their adapters and write the images they capture";
pub const OUTPUT: &str = "The folder to write the images under, instead of the config's output";
pub const FLOWS: &str = "The flows' names, run in the order given";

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

pub fn adapter_not_in_config(adapter: &str) -> String {
    format!("adapter {adapter} is not in shottie.yaml")
}

pub fn add_adapter(adapter: &str) -> String {
    format!("add {adapter} under adapters in shottie.yaml")
}

pub fn no_answer(adapter: &str, verb: &str, stderr: Option<&str>) -> String {
    let why = stderr.map(|line| format!(": {line}")).unwrap_or_default();
    format!("adapter {adapter} gave no usable answer to {verb}{why}")
}

pub fn unsupported_step(adapter: &str, kind: &str) -> String {
    format!("adapter {adapter} does not support the step {kind}")
}

pub fn unsupported_target(adapter: &str, kind: &str) -> String {
    format!("adapter {adapter} does not support the target {kind}")
}

pub fn no_image(capture: &str) -> String {
    format!("the adapter said it captured {capture} but wrote no image")
}

/// `n` things: `1 image`, `2 images`.
fn count(n: usize, thing: &str) -> String {
    if n == 1 {
        format!("1 {thing}")
    } else {
        format!("{n} {thing}s")
    }
}

/// What `check` found: the flow is valid, or each problem under its step.
pub fn check(flow: &str, adapter: Option<&str>, problems: &[Problem]) -> Vec<Line> {
    let flow = accent(flow);
    if problems.is_empty() {
        let adapter = accent(adapter.unwrap_or_default());
        return vec![(
            Mark::Done,
            format!("{flow} flow is valid for the {adapter} adapter"),
        )];
    }
    let to = adapter
        .map(|adapter| format!(" for the {} adapter", accent(adapter)))
        .unwrap_or_default();
    let problems_count = count(problems.len(), "problem");
    let mut lines = vec![(
        Mark::Failed,
        format!("{flow} flow has {problems_count}{to}"),
    )];
    for p in problems {
        let at = p.step.map(|n| format!("step {n}  ")).unwrap_or_default();
        lines.push((Mark::Detail, format!("{at}{}", p.text)));
        if let Some(supported) = &p.supported {
            let indent = " ".repeat(at.len());
            lines.push((
                Mark::Detail,
                format!("{indent}supported: {}", supported.join(", ")),
            ));
        }
        lines.extend(p.hint.iter().map(|h| (Mark::Hint, h.clone())));
    }
    lines
}

/// What the spinner says while a flow runs: with several, its place in the
/// run.
pub fn running(flow: &str, n: usize, total: usize) -> String {
    let place = if total > 1 {
        format!(", {n} of {total}")
    } else {
        String::new()
    };
    format!("running {flow} flow{place}")
}

/// How one flow's run went, then the images it captured.
pub fn run(entry: &FlowRun) -> Vec<Line> {
    if !entry.ran {
        return check(&entry.flow, entry.adapter.as_deref(), &entry.problems);
    }
    let flow = accent(&entry.flow);
    let head = match entry.problems.first() {
        None => (
            Mark::Done,
            format!(
                "{flow} flow ran successfully - {} captured",
                count(entry.captures.len(), "image")
            ),
        ),
        Some(Problem {
            step: Some(n),
            text,
            ..
        }) => (
            Mark::Failed,
            format!("{flow} flow stopped at step {n}: {text}"),
        ),
        Some(p) => (
            Mark::Failed,
            format!("{flow} flow could not run: {}", p.text),
        ),
    };
    let captures = entry.captures.iter().map(|c| (Mark::Detail, accent(c)));
    std::iter::once(head).chain(captures).collect()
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
    use crate::report::{Check, Problem, Refused, Report, Run};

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

    #[test]
    fn check_says_valid_or_each_problem_under_its_step() {
        console::set_colors_enabled(false);
        let report = |problems| Check {
            ok: false,
            flow: "settings".into(),
            adapter: Some("web".into()),
            problems,
        };
        assert_eq!(
            text(&report(vec![]).lines()),
            "◆ settings flow is valid for the web adapter"
        );
        let supported = |step, problem: String, kinds: &[&str]| Problem {
            step: Some(step),
            supported: Some(kinds.iter().map(|k| (*k).to_string()).collect()),
            ..Problem::new(problem)
        };
        let problems = vec![
            supported(4, unsupported_target("web", "id"), &["label", "point"]),
            supported(6, unknown_step("swipe"), &crate::flow::STEPS),
        ];
        assert_eq!(
            text(&report(problems).lines()),
            "■ settings flow has 2 problems for the web adapter
  step 4  adapter web does not support the target id
          supported: label, point
  step 6  unknown step swipe
          supported: open, tap, type, wait, capture"
        );
    }

    #[test]
    fn the_spinner_names_the_flow_and_its_place_among_several() {
        assert_eq!(running("settings", 1, 1), "running settings flow");
        assert_eq!(running("inbox", 2, 2), "running inbox flow, 2 of 2");
    }

    #[test]
    fn run_says_how_each_flow_went_and_its_images() {
        console::set_colors_enabled(false);
        let entry = |flow: &str, captures: &[&str], problems| FlowRun {
            flow: flow.into(),
            adapter: Some("web".into()),
            ok: false,
            captures: captures
                .iter()
                .map(|c| format!("shottie/captures/{flow}/{c}.png"))
                .collect(),
            problems,
            ran: true,
        };
        let report = |flows| Run { ok: false, flows };
        let settings = entry("settings", &["delete-dialog", "delete-confirmed"], vec![]);
        assert_eq!(
            text(&report(vec![settings]).lines()),
            "◆ settings flow ran successfully - 2 images captured
  shottie/captures/settings/delete-dialog.png
  shottie/captures/settings/delete-confirmed.png"
        );
        let stopped = Problem {
            step: Some(4),
            ..Problem::new("no element with label Compose")
        };
        let flows = vec![
            entry("settings", &["delete-dialog"], vec![]),
            entry("inbox", &["list"], vec![stopped]),
        ];
        assert_eq!(
            text(&report(flows).lines()),
            "◆ settings flow ran successfully - 1 image captured
  shottie/captures/settings/delete-dialog.png
■ inbox flow stopped at step 4: no element with label Compose
  shottie/captures/inbox/list.png"
        );
    }
}
