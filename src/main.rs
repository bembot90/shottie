//! shottie: captures screenshots of an app's screens and states, from flow
//! files run through adapters.

mod config;
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "check and run use it, in part 001")
)]
mod flow;
mod output;
mod report;
mod words;

use std::env;
use std::process::ExitCode;

use clap::{Parser, Subcommand};

use crate::report::{Init, Refused};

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
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let here = env::current_dir().unwrap_or_default();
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
            Err(problem) => output::print(&Refused::new(vec![problem]), cli.json),
        },
        Command::Check { flow: _ } => match config::find(&here) {
            Ok(_) => todo!(),
            Err(problem) => output::print(&Refused::new(vec![problem]), cli.json),
        },
    }
}
