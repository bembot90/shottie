# MVP: check and run

Bead: shot-wxs

Talking to an adapter, and the two commands that do: `check` and `run`
(Figma pages check, run and adapter-contract). It is built on part 000.

## Program design

**Adapter** (`src/adapter.rs`). The only module that starts another
program.

```rust
#[derive(Deserialize)]
pub struct Supports { pub steps: Vec<String>, pub targets: Vec<String> }

#[derive(Deserialize)]
pub struct StepResult { pub ok: bool, pub problem: Option<String> }

#[derive(Deserialize)]
pub struct RunResult { pub ok: bool, pub steps: Vec<StepResult> }

pub fn describe(config: &Config, adapter: &str) -> Result<Supports, Problem>
pub fn run(config: &Config, flow: &Flow, output: &Path) -> Result<RunResult, Problem>
```

Both start the adapter as `sh -c "<command> <verb>"`, where `<command>`
is the adapter's line in the config and `<verb>` is `describe` or `run`,
with the config's folder as the working directory. Standard output and
standard error are captured.

- `describe` parses standard output as `Supports`.
- `run` writes one JSON object to the adapter's standard input and
  closes it, then parses standard output as `RunResult`. The object is
  `{"flow": <name>, "output": <absolute folder>, "steps": [<Step>...]}`,
  as the adapter-contract page shows.

An adapter exits as tinyfleet's adapters do: 0 with an answer, 1 when it
cannot answer, saying why on standard error, and 2 for a verb it does
not know. When the adapter can't be started, exits non-zero, or prints
something that isn't the expected JSON, the problem is `adapter <name>
gave no usable answer to <verb>`, followed by `: ` and the last line of
its standard error when there is one.

**check** (`shottie check <flow>`). In order, stopping when the config
or the flow's file can't be read; otherwise its problems and the
adapter's are reported together, by step, as the check page shows:

1. Find the config.
2. Load the flow (`flow::load`), which returns the steps it could read
   and every problem in the file.
3. Look the flow's adapter up in the config. Missing: `adapter <name>
   is not in shottie.yaml`, with the hint `add <name> under adapters in
   shottie.yaml`.
4. `describe` the adapter.
5. Compare every step against the answer. A step whose kind is not in
   `steps`: `adapter <name> does not support the step <kind>`, with
   `step` and `supported` (the adapter's steps). A step whose target's
   kind is not in `targets`: `adapter <name> does not support the
   target <kind>`, with `step` and `supported` (the adapter's targets).

The report is `{ok, flow, adapter, problems}`, as the check page shows.
`adapter` is left out when the flow couldn't be loaded. As text:

```
◆ settings flow is valid for the web adapter
```

```
■ settings flow has 2 problems for the web adapter
  step 4  adapter web does not support the target id
          supported: label, point
  step 6  unknown step swipe
          supported: open, tap, type, wait, capture
```

With one problem the line says `1 problem`. When there is no adapter to
name, the line ends after `problems`. A problem with no step starts at
the two-space indent. A problem's hint follows it as a `>` line.

The checking is one function, `fn check(config, name) ->
(Option<Flow>, CheckReport)`, which `run` calls too.

**run** (`shottie run [--output <folder>] <flow>...`). Finds the config
once. The output folder is `--output`, resolved against the current
folder, when given, and the config's `output` otherwise. Then for each
name, in the order given:

1. Check it. With problems, the flow is not run: its entry is `{flow,
   adapter, ok: false, captures: [], problems}`.
2. Create `<output>/<flow>/`, with its parents.
3. `adapter::run`, with that folder as `output`.
4. Build the flow's entry:
   - `captures`: for each `Capture` step whose result is `ok`, the path
     `<output>/<flow>/<name>.png`, in step order.
   - a capture whose result is `ok` but whose file doesn't exist is left
     out of `captures` and adds the problem `the adapter said it
     captured <name> but wrote no image`, with `step`.
   - the first step result that is not `ok` adds a problem with its
     `step` and the adapter's `problem` text.
   - an adapter problem from `adapter::run` is the entry's one problem.
   - `ok` is true when the entry has no problems.

One flow failing doesn't stop the next. The report is `{ok, flows}`,
`ok` true when every entry's is. As text, one block for each flow:

```
◆ settings flow ran successfully - 2 images captured
  shottie/captures/settings/delete-dialog.png
  shottie/captures/settings/delete-confirmed.png
■ inbox flow stopped at step 4: no element with label Compose
  shottie/captures/inbox/list.png
```

One image is `1 image captured`. A flow that failed its check prints
the lines `check` prints for it. A flow whose adapter gave no usable
answer prints `■ <flow> flow could not run: <problem>`.

## Tests

`check` and `run` are tested as transcript cases under
`tests/cmd/check/` and `tests/cmd/run/`, as part 000 describes. Each
case's `.in/` folder holds a config, its flows and a fake adapter,
`fake-adapter.js`, a Node script. Its `describe` answers with all five
steps and the targets `label` and `point`. Its `run` writes a small file
for each capture, and fails any step whose target is the label
`missing`. Started with `--garbage` it prints text that isn't JSON;
with `--no-image` it reports captures without writing them. The case's
config names it three times, as the adapters `web`, `garbage` and
`no-image`.

- `check` on a valid flow prints the check page's success JSON and
  exits 0.
- `check` on a flow using an `id` target and an unknown step prints
  both problems as the check page shows, and exits 1.
- `check` on a flow whose adapter isn't in the config says so, with its
  hint.
- `run` on one valid flow lists its images in `captures`, exits 0, and
  the images are under `<output>/<flow>/`.
- `run` on two flows where the second taps `missing` reports the first
  as passed and the second as stopped at that step, keeps the second's
  earlier capture, and exits 1.
- `run --output <folder>` writes under that folder and leaves the
  config's output folder empty.
- `run` on a flow that fails its check reports the check's problems,
  and writes no folder for it.
- `run` on a flow of the `garbage` adapter reports the no-usable-answer
  problem and exits 1.
- `run` on a flow of the `no-image` adapter reports the missing image
  and leaves it out of `captures`.

Inline, with colour switched off: the check and run reports' text
equals the lines above.

## Done when

- `make check` passes.
- `shottie check` and `shottie run` behave as their pages show, in both
  forms, against the fake adapter.
- The JSON `run` hands an adapter matches the adapter-contract page.
- Only `src/adapter.rs` starts another program.
