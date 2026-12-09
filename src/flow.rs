//! A flow file: the adapter it runs on and its steps, read with every
//! problem it has at once.

use std::fs;

use serde::{Deserialize, Serialize};
use yaml_serde::Value;

use crate::config::Config;
use crate::report::{self, Problem};
use crate::words;

/// The steps a flow may hold, in the order the flow-file page lists them.
pub const STEPS: [&str; 5] = ["open", "tap", "type", "wait", "capture"];

pub struct Flow {
    pub name: String,
    pub adapter: String,
    pub steps: Vec<Step>,
}

/// A step, in the shape an adapter is handed it.
#[derive(Serialize)]
#[serde(tag = "step", rename_all = "lowercase")]
pub enum Step {
    Open { value: String },
    Tap { target: Target },
    Type { target: Target, text: String },
    Wait { target: Target },
    Capture { name: String },
}

/// The element a step acts on, the same in a flow file and to an adapter.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Target {
    Label(String),
    Id(String),
    Point { x: f64, y: f64 },
}

/// A flow as its file writes it, each step left raw to be read on its own.
#[derive(Deserialize)]
struct Written {
    adapter: String,
    steps: Vec<Value>,
}

/// A step as a flow file writes it.
#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum WrittenStep {
    Open(String),
    Tap(Target),
    Type {
        #[serde(flatten)]
        target: Target,
        text: String,
    },
    Wait(Target),
    Capture(String),
}

/// Whether `s` may name a flow or a capture, which become a folder and a
/// file: not empty, and only ASCII letters, digits, `-` and `_`.
pub fn valid_name(s: &str) -> bool {
    !s.is_empty()
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

/// The flow named `name`, with the steps it could read and a problem, with
/// its number, for each step it couldn't; or why it couldn't be read at all.
pub fn load(config: &Config, name: &str) -> Result<(Flow, Vec<Problem>), Vec<Problem>> {
    if !valid_name(name) {
        return Err(vec![Problem::new(words::BAD_FLOW_NAME)]);
    }
    let file = config.flows.join(format!("{name}.yaml"));
    let text = fs::read_to_string(&file).map_err(|_| {
        vec![Problem::new(words::no_flow(
            name,
            &report::path(&config.flows),
        ))]
    })?;
    let written: Written = yaml_serde::from_str(&text)
        .map_err(|e| vec![Problem::new(words::bad_flow(name, &e.to_string()))])?;
    let mut steps = Vec::new();
    let mut problems = Vec::new();
    for (i, value) in written.steps.into_iter().enumerate() {
        match step(value) {
            Ok(step) => steps.push(step),
            Err(problem) => problems.push(Problem {
                step: Some(i + 1),
                ..problem
            }),
        }
    }
    let flow = Flow {
        name: name.into(),
        adapter: written.adapter,
        steps,
    };
    Ok((flow, problems))
}

fn step(value: Value) -> Result<Step, Problem> {
    let Some((key, inner)) = value
        .as_mapping()
        .filter(|map| map.len() == 1)
        .and_then(|map| map.iter().next())
        .and_then(|(key, inner)| Some((key.as_str()?, inner)))
    else {
        return Err(Problem::new(words::NOT_ONE_STEP));
    };
    if !STEPS.contains(&key) {
        return Err(Problem {
            supported: Some(STEPS.map(String::from).to_vec()),
            ..Problem::new(words::unknown_step(key))
        });
    }
    let kinds: Vec<&str> = inner
        .as_mapping()
        .into_iter()
        .flat_map(|map| map.keys().filter_map(Value::as_str))
        .filter(|kind| !(key == "type" && *kind == "text"))
        .collect();
    if ["tap", "wait", "type"].contains(&key) && !matches!(kinds[..], ["label" | "id" | "point"]) {
        return Err(Problem::new(words::ONE_TARGET));
    }
    Ok(
        match serde_json::to_value(value)
            .and_then(serde_json::from_value)
            .map_err(|e| Problem::new(e.to_string()))?
        {
            WrittenStep::Open(value) => Step::Open { value },
            WrittenStep::Tap(target) => Step::Tap { target },
            WrittenStep::Type { target, text } => Step::Type { target, text },
            WrittenStep::Wait(target) => Step::Wait { target },
            WrittenStep::Capture(name) if valid_name(&name) => Step::Capture { name },
            WrittenStep::Capture(_) => return Err(Problem::new(words::BAD_CAPTURE_NAME)),
        },
    )
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::{env, io, process};

    use super::*;

    /// What `load` gives for a flow file holding `text`: the flow, when it
    /// could be read, and its problems.
    fn load_text(tag: &str, name: &str, text: &str) -> io::Result<(Option<Flow>, Vec<Problem>)> {
        let flows = env::temp_dir().join(format!("shottie-{tag}-{}", process::id()));
        fs::create_dir_all(&flows)?;
        fs::write(flows.join("f.yaml"), text)?;
        let config = Config {
            root: flows.clone(),
            flows: flows.clone(),
            output: flows.clone(),
            adapters: BTreeMap::new(),
        };
        let loaded = load(&config, name).map_or_else(|p| (None, p), |(f, p)| (Some(f), p));
        fs::remove_dir_all(&flows)?;
        Ok(loaded)
    }

    #[test]
    fn every_step_and_target_becomes_the_adapters_json() -> Result<(), Box<dyn std::error::Error>> {
        let text = r#"
adapter: web
steps:
  - open: /settings
  - tap: { label: "Delete account" }
  - wait: { label: "Are you sure?" }
  - capture: delete-dialog
  - type: { id: "confirm-input", text: "DELETE" }
  - tap: { point: { x: 640, y: 512 } }
"#;
        let (flow, problems) = load_text("steps", "f", text)?;
        assert_eq!(problems, []);
        let flow = flow.ok_or("not read")?;
        assert_eq!((flow.name.as_str(), flow.adapter.as_str()), ("f", "web"));
        assert_eq!(
            serde_json::to_string(&flow.steps)?,
            concat!(
                r#"[{"step":"open","value":"/settings"},"#,
                r#"{"step":"tap","target":{"label":"Delete account"}},"#,
                r#"{"step":"wait","target":{"label":"Are you sure?"}},"#,
                r#"{"step":"capture","name":"delete-dialog"},"#,
                r#"{"step":"type","target":{"id":"confirm-input"},"text":"DELETE"},"#,
                r#"{"step":"tap","target":{"point":{"x":640.0,"y":512.0}}}]"#,
            )
        );
        Ok(())
    }

    #[test]
    fn a_broken_flow_gives_every_problem_with_its_step() -> Result<(), Box<dyn std::error::Error>> {
        let text = "adapter: web\nsteps:\n  - swipe: left\n  - tap: { label: a, id: b }\n  - type: { text: x }\n";
        let (flow, problems) = load_text("broken", "f", text)?;
        assert_eq!(flow.ok_or("not read")?.adapter, "web");
        assert_eq!(problems.len(), 3, "{problems:?}");
        assert_eq!(
            problems[0],
            Problem {
                step: Some(1),
                supported: Some(STEPS.map(String::from).to_vec()),
                ..Problem::new("unknown step swipe")
            }
        );
        let target = |step| Problem {
            step: Some(step),
            ..Problem::new(words::ONE_TARGET)
        };
        assert_eq!(problems[1..], [target(2), target(3)]);
        Ok(())
    }

    #[test]
    fn names_that_leave_their_folder_are_refused() -> io::Result<()> {
        for name in ["a/b", ".."] {
            let problems = load_text("name", name, "")?.1;
            assert_eq!(problems, [Problem::new(words::BAD_FLOW_NAME)]);
            let text = format!("adapter: web\nsteps:\n  - capture: \"{name}\"\n");
            let problems = load_text("capture", "f", &text)?.1;
            assert_eq!(
                problems,
                [Problem {
                    step: Some(1),
                    ..Problem::new(words::BAD_CAPTURE_NAME)
                }]
            );
        }
        Ok(())
    }
}
