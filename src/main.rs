//! shottie: captures screenshots of an app's screens and states, from flow
//! files run through adapters.

mod adapter;
mod config;
mod flow;
mod output;
mod report;
mod words;

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Parser, Subcommand};

use crate::config::Config;
use crate::flow::{Flow, Step};
use crate::report::{Check, FlowRun, Init, Problem, Refused, Run};

#[derive(Parser)]
#[command(name = "shottie", about = words::ABOUT)]
struct Cli {
    #[arg(long, global = true, help = words::JSON)]
    json: bool,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    #[command(about = words::INIT)]
    Init,
    #[command(about = words::CHECK)]
    Check {
        #[arg(help = words::FLOW)]
        flow: String,
    },
    #[command(about = words::RUN)]
    Run {
        #[arg(long, help = words::OUTPUT)]
        output: Option<PathBuf>,
        #[arg(required = true, help = words::FLOWS)]
        flows: Vec<String>,
    },
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let here = env::current_dir().unwrap_or_default();
    let refuse = |problem| output::print(&Refused::new(vec![problem]), cli.json);
    match cli.command {
        Command::Init => match config::init(&here) {
            Ok(()) => output::print(
                &Init {
                    ok: true,
                    config: config::FILE.into(),
                    folder: here,
                },
                cli.json,
            ),
            Err(problem) => refuse(problem),
        },
        Command::Check { flow } => match config::find(&here) {
            Ok(config) => output::print(&check(&config, &flow).1, cli.json),
            Err(problem) => refuse(problem),
        },
        Command::Run {
            output: folder,
            flows,
        } => match config::find(&here) {
            Ok(config) => {
                let folder = folder.map_or_else(|| config.output.clone(), |f| here.join(f));
                // In text, a spinner shows each flow as it runs, then its block replaces it.
                let text = output::shows_text(cli.json);
                let total = flows.len();
                let flows: Vec<_> = (1..)
                    .zip(&flows)
                    .map(|(n, name)| {
                        let work = || run(&config, name, &folder);
                        if text {
                            output::live(words::running(name, n, total), work)
                        } else {
                            work()
                        }
                    })
                    .collect();
                let report = Run {
                    ok: flows.iter().all(|f| f.ok),
                    flows,
                };
                if text {
                    output::exit_code(&report)
                } else {
                    output::print(&report, cli.json)
                }
            }
            Err(problem) => refuse(problem),
        },
    }
}

/// Checks the flow named `name` against its adapter, running nothing: the
/// flow when its file could be read, and what was found.
fn check(config: &Config, name: &str) -> (Option<Flow>, Check) {
    let (flow, mut problems) = match flow::load(config, name) {
        Ok(loaded) => loaded,
        Err(problems) => {
            let report = Check {
                ok: false,
                flow: name.into(),
                adapter: None,
                problems,
            };
            return (None, report);
        }
    };
    match adapter::describe(config, &flow.adapter) {
        Err(problem) => problems.push(problem),
        Ok(supports) => {
            // The steps that loaded, numbered as in the file: every number
            // but those of the steps that have a problem.
            let bad: Vec<_> = problems.iter().filter_map(|p| p.step).collect();
            let numbers = (1..).filter(|n| !bad.contains(n));
            for (step, n) in flow.steps.iter().zip(numbers) {
                let shape = serde_json::to_value(step).unwrap_or_default();
                let kind = shape["step"].as_str().unwrap_or_default();
                let target = shape["target"].as_object().and_then(|t| t.keys().next());
                let (text, supported) = if !supports.steps.iter().any(|s| s == kind) {
                    (
                        words::unsupported_step(&flow.adapter, kind),
                        &supports.steps,
                    )
                } else if let Some(target) = target.filter(|t| !supports.targets.contains(t)) {
                    (
                        words::unsupported_target(&flow.adapter, target),
                        &supports.targets,
                    )
                } else {
                    continue;
                };
                problems.push(Problem {
                    step: Some(n),
                    supported: Some(supported.clone()),
                    ..Problem::new(text)
                });
            }
        }
    }
    problems.sort_by_key(|p| p.step);
    let report = Check {
        ok: problems.is_empty(),
        flow: name.into(),
        adapter: Some(flow.adapter.clone()),
        problems,
    };
    (Some(flow), report)
}

/// Checks the flow named `name`, and when it passes, runs it on its adapter
/// with its images written in `<output>/<name>/`.
fn run(config: &Config, name: &str, output: &Path) -> FlowRun {
    let (flow, check) = check(config, name);
    let mut entry = FlowRun {
        flow: check.flow,
        adapter: check.adapter,
        ok: false,
        captures: Vec::new(),
        problems: check.problems,
        ran: false,
    };
    let Some(flow) = flow.filter(|_| check.ok) else {
        return entry;
    };
    entry.ran = true;
    let folder = output.join(&flow.name);
    let result = fs::create_dir_all(&folder)
        .map_err(|e| Problem::new(e.to_string()))
        .and_then(|()| adapter::run(config, &flow, &folder));
    match result {
        Err(problem) => entry.problems.push(problem),
        Ok(result) => {
            for (n, (step, result)) in (1..).zip(flow.steps.iter().zip(result.steps)) {
                if !result.ok {
                    let text = result.problem.unwrap_or_default();
                    entry.problems.push(Problem {
                        step: Some(n),
                        ..Problem::new(text)
                    });
                    break;
                }
                if let Step::Capture { name } = step {
                    let image = folder.join(format!("{name}.png"));
                    if image.is_file() {
                        entry.captures.push(report::path(&image));
                    } else {
                        entry.problems.push(Problem {
                            step: Some(n),
                            ..Problem::new(words::no_image(name))
                        });
                    }
                }
            }
        }
    }
    entry.ok = entry.problems.is_empty();
    entry
}
