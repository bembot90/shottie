# MVP: config, flows and init

Bead: shot-wxs

The crate and its guards, the config and how it is found, the flow file
and its problems, the report every command prints in two forms, and
`init` (Figma pages flow-file, config and init). No adapter is started
yet.

## Program design

**The crate and its guards.** One binary crate, `shottie`, at the
repo's root, set up the way tinyfleet is:

- `rust-toolchain.toml` pins stable Rust, the version tinyfleet pins,
  with `clippy` and `rustfmt`. Edition 2024.
- `Cargo.toml` takes tinyfleet's lint set as its `[lints]`: warnings
  denied, `unsafe_code` forbidden, `missing_docs` denied, clippy's `all`
  and `pedantic` denied, and `unwrap_used`, `expect_used`, `panic`,
  `dbg_macro`, `print_stdout`, `print_stderr` and `too_many_lines`
  denied.
- `clippy.toml` sets `too-many-lines-threshold = 100`.
- A `Makefile` wraps cargo: `build`, `test`, `lint`, `fmt`, `fmt-check`,
  and `check`, which runs `fmt-check`, `lint` and `test`. `make` alone
  lists the targets.

Dependencies: `clap` (derive) for arguments, `serde` and `serde_json`,
`console` for colour, and one maintained serde YAML crate (`serde_yaml`
itself is deprecated; the builder picks its maintained successor and
names it in the report). `trycmd` is a dev-dependency. No async runtime.

**Arguments** (`src/main.rs`). A global `--json` flag, and three
subcommands: `init`, `check <flow>`, `run [--output <folder>] <flow>...`.
This part builds `init`; `check` and `run` are declared in part 001.
Every command builds a report, prints it, and exits 0 when the report's
`ok` is true and 1 when it is false.

**Config** (`src/config.rs`).

```rust
pub struct Config {
    pub root: PathBuf,                      // the folder holding shottie.yaml
    pub flows: PathBuf,                     // absolute
    pub output: PathBuf,                    // absolute
    pub adapters: BTreeMap<String, String>, // name -> command
}
pub fn find(start: &Path) -> Result<Config, Problem>
```

`find` looks for `shottie.yaml` in `start`, then in each folder above
it. The file has three keys, all required: `flows` and `output`
(strings, resolved against `root` when relative) and `adapters` (a map
of name to command string). Problems:

- no file found: `no shottie.yaml in this folder or any above it`, with
  the hint `run shottie init`
- the file doesn't parse or lacks a key: `shottie.yaml: <what the
  parser said>`

**Names** (`src/flow.rs`). `fn valid_name(s: &str) -> bool`: true when
`s` is not empty and holds only ASCII letters, digits, `-` and `_`. It
is applied to a flow's name and to every capture's name.

**Flow** (`src/flow.rs`).

```rust
pub struct Flow { pub name: String, pub adapter: String, pub steps: Vec<Step> }

#[derive(Serialize)]
#[serde(tag = "step", rename_all = "lowercase")]
pub enum Step {
    Open { value: String },
    Tap { target: Target },
    Type { target: Target, text: String },
    Wait { target: Target },
    Capture { name: String },
}

#[derive(Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Target { Label(String), Id(String), Point { x: f64, y: f64 } }

pub fn load(config: &Config, name: &str) -> Result<Flow, Vec<Problem>>
```

`Step` serializes to the shape the adapter-contract page shows, for
example `{"step":"tap","target":{"label":"Delete account"}}`.

`load` reads `<flows>/<name>.yaml`. The file is a map with `adapter` (a
string) and `steps` (a list). Each step is a map with exactly one key:

| In the file | Becomes |
|---|---|
| `open: <string>` | `Open` |
| `tap: <target>` | `Tap` |
| `type: { <target>, text: <string> }` | `Type` |
| `wait: <target>` | `Wait` |
| `capture: <string>` | `Capture` |

A target is a map with exactly one of `label: <string>`, `id: <string>`
or `point: { x: <number>, y: <number> }`.

`steps` is read as a list of raw YAML values and each is converted on
its own, so `load` returns every problem in the file. Steps are numbered
from 1. Problems:

- the name fails `valid_name`: `a flow's name may hold only letters,
  digits, - and _`
- no such file: `no flow named <name> in <flows folder>`
- the file doesn't parse, or lacks `adapter` or `steps`: `<name>.yaml:
  <what is wrong>`
- a step's key is not one of the five: `unknown step <key>`, with
  `step` and `supported: ["open","tap","type","wait","capture"]`
- a step's value has the wrong shape (no target, two targets, `type`
  without `text`): `<what is wrong>`, with `step`
- a capture's name fails `valid_name`: `a capture's name may hold only
  letters, digits, - and _`, with `step`

**Report** (`src/report.rs`).

```rust
#[derive(Serialize)]
pub struct Problem {
    #[serde(skip_serializing_if = "Option::is_none")] pub step: Option<usize>,
    pub problem: String,
    #[serde(skip_serializing_if = "Option::is_none")] pub supported: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")] pub hint: Option<String>,
}
```

Each command has a report struct that derives `Serialize` in the exact
shape its Figma page shows. A report's `problems` is left out of the
JSON when empty. A problem says what is wrong; what to do about it, when
there is something, goes in its `hint`, never after a semicolon.

**Words** (`src/words.rs`). Every sentence shottie shows is written
here and nowhere else: each problem's text and hint, each report's
lines, and the help text clap shows (clap is pointed at consts in this
module; the clap types take plain comments, not doc comments). The rest
of the code builds reports from data and never formats a sentence.

**Output** (`src/output.rs`). One function prints a report, and is the
only place that writes to standard output: JSON, indented, when `--json`
was given or standard output is not a terminal; the text otherwise. The
text follows tinyfleet's look (`decisions.md#look-from-tinyfleet`):

| Line | Starts with | Coloured |
|---|---|---|
| done | `◆` | the mark, green |
| failed or refused | `■` | the mark, red |
| a hint, under the line it follows | `>` | the mark, blue |
| a detail under a line | two spaces | nothing |

Within a line, paths, flow names, adapter names and commands are in the
accent blue. The colours are tinyfleet's palette, drawn with `console`,
which switches colour off for `NO_COLOR` and `CLICOLOR=0`. Both forms
go to standard output.

A command that can't start, such as one that finds no config, prints
`{"ok":false,"problems":[...]}`, or as text one `■` line for each
problem, each followed by its hint line when it has one.

A file's path is shown relative to the current folder when it is under
it, and absolute otherwise. In text, a folder is shown as its last two
directories, as tinyfleet does.

**init.** Writes `shottie.yaml` in the current folder from
`templates/shottie.yaml`, embedded with `include_str!`. The template's
text is the config page's code block, line for line. If the file is
already there, nothing is written and the report's one problem is
`shottie.yaml already exists here`. JSON is as the init page shows. As
text:

```
◆ created a shottie project in <folder>
> open shottie.yaml and list your adapters
```

```
■ shottie.yaml already exists here
```

## Tests

Pure logic is tested inline, beside the code:

- `find` reads a config from a folder two levels above the start, and
  resolves `flows` and `output` against the config's folder.
- `load` turns a file holding each of the five steps and each of the
  three targets into the matching `Step` values, and those serialize to
  the adapter-contract page's JSON.
- `load` on a file with an unknown step and a step with two targets
  returns both problems, each with its step number, the first with
  `supported`.
- `load` refuses a flow name and a capture name holding `/` or `..`.
- Each report's text, built with colour switched off, equals the lines
  above (init's two cases here).

What a script sees is tested as transcript cases, the way tinyfleet's
evals are: Markdown files under `tests/cmd/<verb>/`, each a short run of
commands and their exact output, checked by `trycmd` on every `cargo
test`. Each case runs in a temporary copy of its own `.in/` folder. A
case sees JSON, because its output is not a terminal.

- `tests/cmd/init/`: `shottie init` in an empty folder prints the init
  page's success JSON, exits 0, and the file it wrote equals the
  template; `shottie init` where `shottie.yaml` exists prints the
  failure JSON, exits 1 and leaves the file unchanged.
- `tests/cmd/check/no-config`: a command run with no config above it
  prints the no-config problem with its hint, and exits 1.

## Done when

- `make check` passes.
- `shottie init` behaves as the init page shows, in both forms.
- The config written by `init` matches the config page line for line.
- A flow file like the flow-file page's loads, and a broken one returns
  all of its problems at once.
- No sentence is written outside `src/words.rs`, and nothing prints
  outside `src/output.rs`.
