# MVP

Status: approved

The first shottie: a CLI that checks and runs flows through adapters, a
Playwright adapter for web apps, and the two references an agent builds
flows and adapters from.

## What it delivers

Bead: shot-wxs. Kind: `behaviour`. This is the MVP, and what it must do
is its Figma pages:

- [flow-file](https://www.figma.com/design/KOX3tKDhFAENPMMurhBrcD/shottie?node-id=4-29):
  the flow file, its five steps and three targets.
- [config](https://www.figma.com/design/KOX3tKDhFAENPMMurhBrcD/shottie?node-id=5-12):
  the config `init` writes, and where flows and images live.
- [init](https://www.figma.com/design/KOX3tKDhFAENPMMurhBrcD/shottie?node-id=5-362),
  [check](https://www.figma.com/design/KOX3tKDhFAENPMMurhBrcD/shottie?node-id=5-535)
  and [run](https://www.figma.com/design/KOX3tKDhFAENPMMurhBrcD/shottie?node-id=5-703):
  each command, as JSON for an agent and as text for a person.
- [adapter-contract](https://www.figma.com/design/KOX3tKDhFAENPMMurhBrcD/shottie?node-id=6-12):
  what shottie asks of an adapter.

The Figma pages it builds: the six above. Every message, JSON shape and
line of the config is built as those pages show it.

Scope (Alberto, 2026-12-08): the MVP is the working tool, installed from
this repo on one machine. Publishing it is a later feature. The rulings
behind the design are in `decisions.md`.

## Design

Three pieces, in one repo:

- **The CLI:** a Rust binary, `shottie`, at the repo's root. It reads
  the config and the flows, talks to adapters, and prints reports.
- **The Playwright adapter:** a Node program in `adapters/playwright/`,
  started as `shottie-playwright`. It is an adapter like any other: the
  CLI knows nothing about it.
- **The references:** `docs/flow.md` and `docs/adapter.md`, written for
  an agent to work from alone.

The hard parts, and the approach to each:

- **Every problem in a flow, at once.** The check page lists all of a
  flow's problems with their step numbers, but a YAML parser stops at
  the first error. So the flow's `steps` are read as a list of raw
  values and each is converted on its own, collecting a problem for
  each one that fails.
- **Two forms of every result.** Each command builds one report value.
  JSON is derived from it; the text is written by hand to match the
  pages. A command prints JSON when `--json` is given or its standard
  output is not a terminal, and text otherwise
  (`decisions.md#output-by-reader`).
- **An adapter is any program, so its answer isn't trusted.** The CLI
  checks the shape of what an adapter prints and that each image it
  says it captured exists. An adapter that crashes, prints something
  else or leaves an image out becomes a problem on that flow, never a
  crash of shottie.
- **Names become paths.** A flow's name and a capture's name become a
  folder and a file, so both may hold only letters, digits, `-` and
  `_`. Anything else is a problem, which keeps every image inside the
  output folder.
- **A signed-in web app.** The Playwright adapter starts a fresh
  browser for each flow, so it takes a saved session file as an option
  (`decisions.md#playwright-saved-session`).
- **Tests without a real app.** The CLI is tested against a fake
  adapter, a short Node script; the Playwright adapter against a static
  HTML page in the repo. The whole run stays well under five minutes.

Conventions taken from tinyfleet, Alberto's other Rust CLI, so the two
are built and read the same way:

- **The guards:** its pinned toolchain, its lint set with warnings
  denied, and its size budgets, behind one gate, `make check`.
- **One module of words:** every sentence and the help text live in
  `src/words.rs`; the rest of the code ends with data.
- **Its look**, for the friendly text: a green `◆` for done, a red `■`
  for failed, a blue `>` for a hint, with only the mark and the paths,
  names and commands coloured (`decisions.md#look-from-tinyfleet`). A
  problem says what is wrong; what to do about it is its hint.
- **Transcript cases:** what a script sees is tested as Markdown
  transcripts under `tests/cmd/`, checked by `trycmd`. Unit tests are
  kept for pure logic, inline.
- **Adapter exit codes:** 0 with an answer, 1 when it cannot answer,
  2 for a verb it does not know.

Not taken, on purpose: tinyfleet prints plain text to a script and
splits its lines between standard output and standard error. Shottie
prints JSON to a script, and its whole report goes to standard output
(`decisions.md#output-by-reader`). Its adapter contract carries no
version number yet (`decisions.md#no-protocol-number-yet`).

Choices this spec makes that the pages don't:

- The config's adapter command is run through `sh -c`, from the config's
  folder, with `describe` or `run` added at the end. That makes the MVP
  Unix only.
- Paths in a report are relative to the current folder when the file is
  under it, and absolute otherwise.
- `check` takes one flow name. `run` takes one or more.
- The Playwright adapter uses headless Chromium with a 1280 × 720
  window, captures that window and not the whole page, and gives up on
  an element after 10 seconds.
- In the Playwright adapter, a `label` is the element's visible text for
  `tap` and `wait`, and a field's label for `type`. An `id` is a test
  id.
- A problem may carry a `hint`, in the JSON as in the text.

## Parts

Each part is built and reviewed on its own, in order:

- [000-config-flows-init](000-config-flows-init.md): the crate, the
  config, the flow file, the report and its two forms, and `init`.
- [001-check-and-run](001-check-and-run.md): talking to an adapter,
  `check` and `run`.
- [002-playwright-adapter](002-playwright-adapter.md): the Playwright
  adapter.
- [003-references](003-references.md): the two references and the
  README.

Then, outside this repo: tinytown's own adapter, built in tinytown from
`docs/adapter.md` alone, under tinytown's process. It is the MVP's proof
that an agent can build an adapter from the reference, and it gets its
own spec there.

## Out of scope

- Publishing shottie or its adapter to a package registry.
- Windows.
- A Maestro adapter, or any adapter but Playwright's.
- A command that prints the references: an agent reads them in this
  repo.
- Running every flow without naming them.
- Captures of a whole scrolling page, and image formats other than PNG.
- Setting up the app's data or server responses, and doing anything
  with the images once written.
