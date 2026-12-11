# Decisions

The choices made about shottie between alternatives that were
weighed, which a later reader would otherwise reopen, and why. A detail,
a default or a clarification isn't one: it goes only in the doc it
changes. Each decision has a key, its
heading, that items, docs and agents cite it by, such as
`decisions.md#<key>`. An entry is a short description: what was decided,
when, and why, in a few lines. It is not a long document; what it changes
lands in the PRD or the architecture doc, and the entry says where.

## own-layer-over-any-driver

2026-12-08. Shottie is its own thin layer (flow files, a CLI, adapters)
over whatever driver a project uses, not a skill and a folder convention
around Maestro. Why: Maestro is one driver, and on tinytown, the first
app, it would see little: 4 of 712 Dart files carry a semantics label,
and the project already drives its app through its own web script and
Patrol. Prior art is in `notes/comp-analysis/`. In: `prd/seed.md`.

## steps-in-own-vocabulary

2026-12-08. A flow is a list of steps in shottie's own small vocabulary
(open, tap, type, wait, capture) that each adapter translates for its
driver. A flow does not point at a script in the driver's own format.
Why: the tool can then read a flow, check it and report on it the same
way whatever the driver. In: the MVP's spec.

## app-state-outside

2026-12-08. Shottie drives the interface and captures; it never sets up
app data or server responses. The agent puts the app in a state, runs
the flows for it, switches state and runs the next. Why: how an app is
put in a state differs in every project, and shottie is one tool in a
bigger workflow. In: `prd/seed.md`.

## one-adapter-per-flow

2026-12-08. Each flow names exactly one adapter. Steps point at elements
with a fixed set of target kinds; each adapter declares which kinds and
steps it supports, and a check command compares a flow against its
adapter. There is no file translating one named element into each
adapter's terms. Weighed against: targets passed through to the adapter
unread, a set every adapter must support in full, and the translation
file. Why: web and mobile flows differ in their steps, not only in how a
button is named, so a shared flow is rarely possible, and a translation
file is a third file to keep in sync. In: the MVP's spec.

## whole-flow-handover

2026-12-08. An adapter is a separate program. The CLI hands it a whole
flow as JSON and gets one JSON result back, with what happened at each
step. Weighed against sending one step at a time to a long-running
adapter. Why: Maestro and Patrol take a whole flow up front, and the
smaller contract keeps a bespoke adapter a short script. In: the MVP's
spec.

## output-by-reader

2026-12-08. A command prints friendly text when it runs in a person's
terminal and JSON when its output goes to a program, which is how agents
run it; a `--json` flag forces JSON. Both say the same things. Weighed
against JSON unless a flag asks for text, text unless a flag asks for
JSON, and printing both every time. Why: a person and an agent each get
the right form with nothing to remember, and the flag covers an agent
whose tool looks like a terminal. This replaces the earlier "every
command prints JSON only". In: `prd/seed.md`, the MVP's Figma pages.

## flows-by-name

2026-12-08. Commands take a flow's name, its file's name without the
ending, and look the file up in the folder the config's `flows` line
names: `shottie run settings inbox`. Weighed against commands taking
file paths and the config having no `flows` line. Why: Alberto's ruling,
for shorter commands. In: the MVP's Figma pages and spec.

## playwright-saved-session

2026-12-08. The Playwright adapter gets a signed-in browser from a saved
session file, named as an option on its command line. The agent signs
in once with any browser tool and saves the session. Weighed against
sign-in steps at the start of each flow, and attaching to a browser the
agent already has open. Why: being signed in lives in the browser, which
the adapter starts fresh for each flow, so it can't be set up from
outside like server data; a session file is Playwright's own way and
runs unattended. In: the MVP's spec.

## look-from-tinyfleet

2026-12-08. Shottie's friendly output takes tinyfleet's look: a green
diamond for done, a red square for failed, a yellow triangle for a
warning, a blue `>` for a hint line, with only the mark and the paths,
names and commands coloured, and what to do next on a hint line under
the problem. Weighed against keeping the check and cross as first
drawn, with or without hint lines. Why: Alberto's two CLIs speak with
one voice. In: the MVP's Figma pages and spec, and terminal-kit's `line`
component, which gained the four marks.

## no-protocol-number-yet

2026-12-08. The adapter contract carries no version number. The day it
first changes, shottie adds one and treats an adapter that states none
as speaking version 1. Weighed against adding it now, as tinyfleet's
adapters have. Why: it costs a field in every adapter and a refusal
nobody can hit, and adding it later breaks nothing. In: the MVP's spec.

## run-progress-from-shottie

2026-12-10. While `run` runs, a person's terminal shows tinyfleet's
spinner with the flow's name and its place in the run, drawn from what
shottie knows itself, and each flow's block as it ends. Weighed against
showing the adapter's standard error live, and against adapters
reporting each step as it ends, which would change the adapter contract.
Why: the wait a person feels is a run of flows with no word from
shottie, which this ends with no change to any adapter. The spinner is
tinyfleet's, weighed against a shottie-only diamond or shutter, so
Alberto's two CLIs keep one voice. In: `spec/run-progress.md`, the run
page's while-it-runs frame.

## archived

2026-12-10. Shottie is archived: no more work is planned on it. Why:
for each kind of app it was built for, the driver's own script does the
job better. A web app's journeys are a Playwright file run by
Playwright's own runner: it replays without a model, reports which
journey failed as JSON and takes a saved session, and it can hover,
scroll, run at phone size or in dark mode and mock server responses,
none of which shottie's five steps express. A Flutter app's journeys
are a list of Marionette commands (LeanCode's driver for a running
debug app) with a short helper that waits for an element and stops at
the first failure, which is all a Marionette adapter would have been.
What shottie added was one format across drivers and a fixed result for
something downstream to consume, and no project of Alberto's needs
either: sending the images anywhere is a non-goal in the seed. Every
journey that needs a step outside the vocabulary would grow it and
every adapter, the thin-layer risk `notes/comp-analysis/` named.
Weighed against building Maestro and Marionette adapters, the work this
decision came out of, and against flows that point at a driver's own
script (`steps-in-own-vocabulary`). The capturing moves into tinytown's
rework of its end-to-end tests, with Marionette used directly. In:
`README.md`, `AGENTS.md`.

What the Marionette trial on tinytown showed, for that rework
(`marionette_cli` and `marionette_flutter` 1.0.0, on web in headless
Chrome, signed out): the app needs the package and
`MarionetteBinding.ensureInitialized()` before it starts, in debug
only. A command takes 0.2 to 0.4 seconds. `take-screenshots --output`
writes a PNG at the exact path given. `tap` by text and by point work
with no semantics labels. A missing element exits 1 at once, with
`Element matching {text: ...} not found` on standard error, so waiting
is the caller's. `hot-restart` failed with a debug-service error and
left the app unreachable until `flutter run` was started again. The CLI
has no command to open a route and none to call an app's own registered
actions; the MCP server has the second. Not tried: Android, iOS, typing
into a field, a Key, and signed-in screens, because the sandbox's
seeded password sign-in was refused from inside the app
(`operation-not-allowed`) while the auth emulator took the same
credentials directly.
