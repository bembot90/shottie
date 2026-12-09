# MVP: the references

Bead: shot-wxs

The two documents an agent works from, and the README that points at
them. This part changes no code. It is the last built in this repo,
so the references describe what was built, checked against it.

## Program design

Three files, in plain Markdown, written for an agent that has never
seen shottie and has only the file in front of it. Each states every
rule outright and shows a complete example an agent can copy. Neither
reference tells shottie's history or explains why.

**`docs/flow.md`: writing flows.**

- What a flow is, where its file goes, and how its name is formed and
  what a name may hold.
- The file's two keys, `adapter` and `steps`.
- Each of the five steps: what it takes, what it does, one example.
- Each of the three targets, with one example, and that an adapter may
  not support all three.
- That a flow runs top to bottom and stops at the first failed step,
  and that the app's data and server responses must be put in place
  before a run.
- The config: its three keys, how it is found, and that an adapter's
  own options go on its command line.
- The three commands and `--json` and `--output`: what each takes, the
  JSON it prints on success and on failure, and its exit code.
- A complete flow, a `check` that fails on it with its JSON, the fix,
  and the `run` that follows.

**`docs/adapter.md`: building an adapter.**

- What an adapter is: any program, started with the config's command
  plus a verb, speaking JSON on standard input and output.
- `describe`: the exact JSON to print, and that an adapter lists only
  what it supports.
- `run`: the exact JSON it receives, field by field, and every step's
  shape.
- What it must do for each step, in terms of any driver: start at a
  place, tap, type, wait for an element, write an image to
  `<output>/<name>.png`.
- The result's exact JSON, for every step passing and for a step
  failing, and the rules: one entry per step run, stop at the first
  failure, a `problem` an agent can act on, nothing else on standard
  output.
- Its exit codes: 0 with an answer, 1 when it cannot answer, saying why
  on standard error, and 2 for a verb it does not know.
- How shottie treats an adapter that breaks those rules.
- A complete adapter of about thirty lines that does nothing but answer
  correctly, as a skeleton to fill in.
- How to add it to a config and try it with `shottie check` and
  `shottie run`.

**`README.md`.**

- What shottie is, in two or three lines.
- Installing from this repo: `cargo install --path .`, `npm install`
  and `npm link` in `adapters/playwright/`, and `npx playwright install
  chromium`.
- A first run: `shottie init`, one flow, `shottie run`.
- The Playwright adapter's two options, and how to save a session file
  with Playwright.
- Links to the two references.

## Tests

- Every JSON example in the two references is produced by running the
  built tool or the Playwright adapter, and pasted in as printed.
- The skeleton adapter in `docs/adapter.md`, saved to a file and named
  in a config, passes `shottie check` on a flow and returns a result
  from `shottie run`.

## Done when

- The three files exist and cover every item above.
- A reviewer following only the README installs shottie and gets an
  image from the Playwright adapter's fixture page.
- No statement in a reference contradicts the Figma pages or the built
  tool.
