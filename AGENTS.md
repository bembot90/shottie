Kind: maintainable
Figma: https://www.figma.com/design/KOX3tKDhFAENPMMurhBrcD/shottie

# The project

**Shottie is archived** (2026-12-10, `brain/decisions.md#archived`): no
work starts here unless Alberto reopens it.

Shottie is a command-line tool that captures screenshots of an app's
screens and states, built for AI agents to use at a developer's request.
It reads flow files, hands each flow to an adapter that drives the app,
and writes the images to a folder. The CLI is built in Rust; adapters
are separate programs, in any language. What it is and for whom lives in
`brain/prd/seed.md`; how it is set up and run, in `README.md`. How work
is done is the shared process, loaded in every session.

# Rules of this project

- **A PRD line survives a CLI redesign.** No flags, exit codes, file
  names, output lines or ordering in `brain/prd/`; those belong to the
  Figma pages and the specs. Check with
  ``grep -nE '(^|[^a-z])--[a-z]|exit [0-9]|`[^`]*\.(toml|json|md|lock|yaml)`' brain/prd/*.md``,
  which prints nothing for a PRD that keeps the rule, on top of the
  process's own check.
- **Every word a command shows lives in one module, `words`.** A command
  ends with data, never a sentence; the wording, help text included, is
  written in that one place, so shottie's voice can be read and changed
  in one sitting.
- **Change, don't wrap.** When a function needs a new parameter or a
  second result, change it and update every caller; never add a twin and
  turn the original into a wrapper.
- **Size budgets.** At most 100 lines per function and 600 lines per
  file, not counting a file's inline tests. No dead code and no unused
  dependencies. The build fails on these.
- **One gate.** `make check` runs every gate a piece must pass:
  formatting, clippy with warnings denied, and every test.
- **`docs/` is never an input.** It is the reference for users and their
  agents: never take intended behaviour from it. That comes from the
  Figma pages and the specs.
- **Loosening a guard is Alberto's call.** The lints and the size
  budgets are never relaxed by a builder.
