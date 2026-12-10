# Building a shottie adapter

An adapter is the program that drives an app for shottie. It can be
written in any language. Shottie starts it with the command the config
gives it, plus a verb, `describe` or `run`, added as the last argument.
The command runs through `sh -c`, from the folder that holds
`shottie.yaml`. The adapter reads JSON on standard input and prints JSON
on standard output.

```yaml
adapters:
  web: shottie-playwright --base-url http://localhost:3000
```

Here shottie runs `shottie-playwright --base-url http://localhost:3000
describe`, and `... run`. The adapter's own options go before the verb.

## `describe`

Prints the steps and targets the adapter supports, then exits with 0.
It reads nothing. Shottie calls it in `check` and before each flow in
`run`, and refuses a flow that uses a step or a target missing from it.

The Playwright adapter prints:

```json
{"steps":["open","tap","type","wait","capture"],"targets":["label","id","point"]}
```

The steps are `open`, `tap`, `type`, `wait` and `capture`. The targets
are `label`, `id` and `point`. List only the ones the adapter supports.

## `run`

Runs one whole flow and prints one result. Shottie starts the adapter
once for each flow, and writes the whole flow to its standard input, on
one line. Shown here one step to a line:

```json
{"flow":"delete","output":"/Users/ana/my-app/shottie/captures/delete","steps":[
{"step":"open","value":"/settings"},
{"step":"tap","target":{"label":"Delete account"}},
{"step":"wait","target":{"label":"Are you sure?"}},
{"step":"capture","name":"delete-dialog"},
{"step":"type","target":{"id":"email"},"text":"ana@example.com"},
{"step":"tap","target":{"point":{"x":640.0,"y":360.0}}}]}
```

- `flow`: the flow's name.
- `output`: the folder for this flow's images, as a full path. Shottie
  creates it before it starts the adapter.
- `steps`: every step, in the order the flow lists them. `step` says
  which step it is.

Every step's shape:

| Step | Shape |
|---|---|
| `open` | `{"step":"open","value":"/settings"}` |
| `tap` | `{"step":"tap","target":<target>}` |
| `type` | `{"step":"type","target":<target>,"text":"ana@example.com"}` |
| `wait` | `{"step":"wait","target":<target>}` |
| `capture` | `{"step":"capture","name":"delete-dialog"}` |

A target is exactly one of:

| Target | Shape | What it names |
|---|---|---|
| `label` | `{"label":"Delete account"}` | the element whose text a person sees is this |
| `id` | `{"id":"email"}` | the element a developer gave this name in code: a test id on the web, a Key in Flutter |
| `point` | `{"point":{"x":640.0,"y":360.0}}` | a position on screen, in pixels from the top left; `x` and `y` are JSON numbers |

What the adapter does for each step, with whatever driver it uses:

- `open`: start the app at the place `value` names. What `value` means
  is the adapter's choice: a path under a base URL, a deep link, a
  route.
- `tap`: tap the element the target names, or the point.
- `type`: type `text` into the element the target names, or at the
  point.
- `wait`: wait until the element the target names is on screen. Give up
  after a time of the adapter's choosing, and fail the step.
- `capture`: write a PNG of the screen to `<output>/<name>.png`,
  replacing any file already there.

## The result

When the flow ends, print the result once, on standard output, and exit
with 0. Every step passed:

```json
{"ok":true,"steps":[{"ok":true},{"ok":true},{"ok":true},{"ok":true},{"ok":true},{"ok":true}]}
```

A step failed:

```json
{"ok":false,"steps":[{"ok":true},{"ok":false,"problem":"no element with label Delete my account"}]}
```

The rules:

- `ok` is true only when every step passed.
- `steps` has one entry for each step run, in the order they ran.
- Stop at the first step that fails. Run no step after it.
- A failed step's `problem` says what went wrong, in words an agent can
  act on, such as `no element with label Compose`. Shottie passes it on
  in its own report, at that step's number.
- Print nothing else on standard output. Logs go to standard error.

## Exit codes

- 0: the adapter answered, even when a step failed.
- 1: the adapter cannot answer, such as when its input isn't JSON or its
  driver won't start. Say why in one line on standard error.
- 2: the verb is not `describe` or `run`.

## When an adapter breaks the rules

Shottie never trusts an adapter's answer, and never crashes on one.

- When the adapter exits with anything but 0, or prints anything but
  JSON of the right shape, the flow gets the problem `adapter <name>
  gave no usable answer to <verb>`, followed by `: ` and the last line
  of its standard error when it wrote one. On `describe`, the flow fails its check. On `run`, the flow
  fails. Either way, the next flows still run.
- When a `capture` step passed but no image is at `<output>/<name>.png`,
  the flow fails at that step with the problem `the adapter said it
  captured <name> but wrote no image`.

## A skeleton adapter

This adapter, in Node, answers correctly and drives nothing. Fill in
`perform` with your driver. Until then, every run fails at its first
step.

```js
#!/usr/bin/env node
// A shottie adapter that answers correctly and drives nothing yet.
const fs = require("node:fs");

// Does one step in the app. Throws, in words an agent can act on, when it can't.
async function perform(step, output) {
  switch (step.step) {
    case "open": // start at step.value
    case "tap": // tap step.target
    case "type": // type step.text into step.target
    case "wait": // wait until step.target is on screen
    case "capture": // write a PNG of the screen to `${output}/${step.name}.png`
  }
  throw new Error(`${step.step} is not built yet`);
}

async function main() {
  const verb = process.argv.at(-1);
  if (verb === "describe") {
    console.log(JSON.stringify({ steps: ["open", "tap", "type", "wait", "capture"], targets: ["label", "id", "point"] }));
  } else if (verb === "run") {
    const flow = JSON.parse(fs.readFileSync(0, "utf8"));
    const steps = [];
    for (const step of flow.steps) {
      try {
        await perform(step, flow.output);
        steps.push({ ok: true });
      } catch (e) {
        steps.push({ ok: false, problem: e.message });
        break;
      }
    }
    console.log(JSON.stringify({ ok: steps.every((s) => s.ok), steps }));
  } else {
    process.exitCode = 2;
  }
}

main().catch((e) => {
  console.error(e.message);
  process.exitCode = 1;
});
```

## Trying it

Save the adapter as `my-adapter.js` beside `shottie.yaml`, and name it
in the config:

```yaml
adapters:
  mine: node my-adapter.js
```

Write a flow that uses it, `shottie/flows/home.yaml`:

```yaml
adapter: mine
steps:
  - open: /
  - capture: home
```

`shottie check home` asks the adapter what it supports. Exit 0:

```json
{
  "ok": true,
  "flow": "home",
  "adapter": "mine"
}
```

`shottie run home` hands it the flow. The skeleton fails the first step,
as it should until `perform` is filled in. Exit 1:

```json
{
  "ok": false,
  "flows": [
    {
      "flow": "home",
      "adapter": "mine",
      "ok": false,
      "captures": [],
      "problems": [
        {
          "step": 1,
          "problem": "open is not built yet"
        }
      ]
    }
  ]
}
```
