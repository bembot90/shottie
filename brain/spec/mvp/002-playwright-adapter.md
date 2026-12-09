# MVP: the Playwright adapter

Bead: shot-wxs

The adapter shottie ships for web apps: a Node program that runs a flow
in a browser with Playwright (Figma page adapter-contract). It follows
the contract like any other adapter; nothing in the CLI changes.

## Program design

A Node package in `adapters/playwright/`: `package.json` (name
`shottie-playwright`, one dependency, `playwright`, and a `bin` entry
`shottie-playwright` pointing at `index.js`) and `index.js`, one file of
plain JavaScript with no build step. `npm link` in that folder puts
`shottie-playwright` on the path.

**Command line.** `shottie-playwright [options] <describe|run>`, parsed
with Node's own `util.parseArgs`. The options come before the verb,
because shottie adds the verb at the end of the config's command.

| Option | What it does |
|---|---|
| `--base-url <url>` | The address `open` values are resolved against. |
| `--storage-state <file>` | A session saved by Playwright, so the browser starts signed in. |

**describe.** Prints
`{"steps":["open","tap","type","wait","capture"],"targets":["label","id","point"]}`.

**run.** Reads the flow from standard input. Starts headless Chromium
and one browser context with `baseURL`, `storageState` when given, and
a 1280 × 720 viewport; its default timeout is 10 seconds. Runs the
steps in order on one page:

| Step | With `label` | With `id` | With `point` |
|---|---|---|---|
| `open` | `page.goto(value)` | | |
| `tap` | `getByText(label, { exact: true }).click()` | `getByTestId(id).click()` | `mouse.click(x, y)` |
| `type` | `getByLabel(label, { exact: true }).fill(text)` | `getByTestId(id).fill(text)` | `mouse.click(x, y)`, then `keyboard.type(text)` |
| `wait` | `getByText(label, { exact: true }).waitFor()` | `getByTestId(id).waitFor()` | fails: `wait needs a label or an id` |
| `capture` | `page.screenshot({ path: <output>/<name>.png })` | | |

Each step adds `{"ok": true}` to the result. A step that throws adds
`{"ok": false, "problem": <text>}` and ends the run. The problem's text
is written for an agent to act on:

- Playwright's timeout while looking for an element: `no element with
  <label|id> <value>`
- anything else: the first line of the error's message

The browser is closed, then the result, `{"ok": <all ok>, "steps":
[...]}`, is printed as the only thing on standard output, and the
process exits 0. When it cannot produce a result at all it exits 1,
saying why on standard error; for a verb it does not know it exits 2.

## Tests

Run with Node's own test runner (`node --test`) against
`adapters/playwright/test/fixture.html`, a static page opened by its
`file://` address: a "Delete account" button that opens a dialog
reading "Are you sure?", a text field labelled "Email" with the test id
`email`, and nothing else.

- `describe` prints the JSON above.
- A flow that opens the page, taps the button by label, waits for the
  dialog's text and captures returns four `ok` steps and writes a PNG
  that is not empty.
- `type` by label and by id each put the text in the field.
- `tap` by point on the button's centre opens the dialog.
- A flow that taps the label `Nothing here` returns that step as not
  ok, with the problem `no element with label Nothing here`, and no
  step after it.
- One end-to-end test: in a temporary project whose config names this
  adapter, the built `shottie run` on a flow against the fixture reports
  the capture and the image exists.

Chromium for Playwright is installed once on the machine (`npx
playwright install chromium`); the README says so.

## Done when

- `make test` also runs `node --test` in `adapters/playwright/`, and
  `make check` passes.
- The whole of `make check` finishes in under five minutes on Alberto's
  Mac.
- `shottie check` and `shottie run` work with `shottie-playwright` in a
  project's config, with no change to the CLI.
