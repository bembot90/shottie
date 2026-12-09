//! The one place that writes to standard output, and the ink it writes
//! with: tinyfleet's marks and palette, drawn with `console`, which turns
//! colour off when standard output isn't a terminal, for `NO_COLOR` and for
//! `CLICOLOR=0`.

use std::fmt::Display;
use std::io::{self, IsTerminal, Write};
use std::path::{Component, Path};
use std::process::ExitCode;

use console::{Color, Style};

use crate::report::{Line, Mark, Report};

/// Tinyfleet's palette on a true-colour terminal: Tailwind's sky-400,
/// green-400 and red-400.
const ACCENT: (u8, u8, u8) = (0x38, 0xBD, 0xF8);
const GOOD: (u8, u8, u8) = (0x4A, 0xDE, 0x80);
const BAD: (u8, u8, u8) = (0xF8, 0x71, 0x71);

/// Prints `report`, as JSON when `json` is set or standard output is not a
/// terminal and as text otherwise, and gives the exit code it stands for.
pub fn print(report: &impl Report, json: bool) -> ExitCode {
    let shown = if json || !io::stdout().is_terminal() {
        serde_json::to_string_pretty(report).unwrap_or_default()
    } else {
        text(&report.lines())
    };
    let _ = writeln!(io::stdout(), "{shown}");
    if report.ok() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

/// The lines as a person reads them: each after its coloured mark.
pub fn text(lines: &[Line]) -> String {
    lines
        .iter()
        .map(|(mark, line)| {
            let mark = match mark {
                Mark::Done => paint(GOOD, Color::Green).apply_to("◆"),
                Mark::Failed => paint(BAD, Color::Red).apply_to("■"),
                Mark::Hint => paint(ACCENT, Color::Blue).apply_to(">"),
                Mark::Detail => Style::new().apply_to(" "),
            };
            format!("{mark} {line}")
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// A path, name or command within a line, in the accent blue.
pub fn accent(text: impl Display) -> String {
    paint(ACCENT, Color::Blue).apply_to(text).to_string()
}

/// A folder within a line: its last two directories (`ana/my-app` for
/// `/Users/ana/my-app`), in the accent blue.
pub fn folder(path: &Path) -> String {
    let names: Vec<_> = path
        .components()
        .filter_map(|c| match c {
            Component::Normal(name) => Some(name),
            _ => None,
        })
        .collect();
    match names.as_slice() {
        [.., parent, name] => accent(Path::new(parent).join(name).display()),
        _ => accent(path.display()),
    }
}

fn paint((r, g, b): (u8, u8, u8), named: Color) -> Style {
    let style = Style::new().for_stdout();
    if console::true_colors_enabled() {
        style.true_color(r, g, b)
    } else {
        style.fg(named)
    }
}
