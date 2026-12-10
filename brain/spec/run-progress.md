# run progress

Status: approved

Bead: shot-4ow. Kind: `behaviour`. It changes the MVP's run page, on
Alberto's ruling of 2026-12-10.

## What it does

In a person's terminal, `run` shows the flow it is running with
tinyfleet's spinner, and each flow's block as soon as that flow ends,
instead of every block at once when the last flow has ended. A run of
several flows, or one slow flow, no longer looks stuck. What a program
sees is unchanged: one JSON object at the end, as before.

The Figma frame it builds:
[run, while-it-runs](https://www.figma.com/design/KOX3tKDhFAENPMMurhBrcD/shottie?node-id=21-218).
The adapter contract doesn't change: shottie draws the spinner from what
it knows itself, the flow's name and its place in the run
(`decisions.md#run-progress-from-shottie`).

## How it is built

**When.** Only when `run` prints text, that is when standard output is a
terminal and `--json` was not given (`decisions.md#output-by-reader`).
In JSON nothing changes: no spinner, and the report is printed once, at
the end.

**The spinner.** tinyfleet's: `◒ running inbox flow, 2 of 2 (3s)`. The
circle turns ◒ ◐ ◓ ◑ in the terminal's magenta, then the message, then
the elapsed time in brackets, dimmed. With one flow the count is left
out: `◒ running settings flow (3s)`. It is drawn with `indicatif`, the
crate tinyfleet's spinner is drawn with (through `cliclack`, which
shottie doesn't need), on standard error, as tinyfleet draws it, so it
never mixes with what standard output carries. It starts before the
flow is checked, since checking starts the adapter too, and is cleared
when the flow ends.

**The blocks.** When a flow ends, its block is printed at once, exactly
as the run page draws it, and the next flow's spinner starts under it.
The text a run prints, once every flow has ended, is the same lines it
prints today; only when each block appears changes.

**Where the code goes.** `output.rs` stays the only module that writes
to the terminal: it gains the spinner and a way to print one flow's
block. The spinner's words, `running <flow> flow` and `, <n> of <total>`,
live in `words.rs`. The run report's text is built per flow already;
`run` prints each flow's lines as it ends, and in JSON prints the whole
report at the end as today. `run`'s exit code is unchanged.

## Tests

- Inline: the spinner's message with one flow and with several.
- The transcript cases under `tests/cmd/run/` stay as they are and must
  pass unchanged: they see JSON, which this change leaves alone.
- The spinner itself is drawn only in a terminal, so it is checked by
  hand: a run of two flows against the fake adapter, in a terminal.

## Done when

- `make check` passes, the run transcripts unchanged.
- In a terminal, `shottie run` of two flows shows the spinner for the
  first, replaced by its block when it ends, then the spinner for the
  second, as the while-it-runs frame draws it.
- Piped, `shottie run` prints the same bytes as before, and nothing
  before the end.
