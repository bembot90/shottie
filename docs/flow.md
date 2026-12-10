# Writing shottie flows

Shottie captures screenshots of an app. A flow is a file that lists the
steps that reach some screens and states of the app, and says where to
capture an image. Shottie hands the flow to an adapter, a program that
drives the app, and the images land in a folder.

## The flow file

A flow is one YAML file in the flows folder the config names
(`shottie/flows` by default). Its name is its file's name without the
ending: `shottie/flows/settings.yaml` is the flow `settings`. The file
must end in `.yaml`. A flow's name may hold only letters, digits, `-`
and `_`.

The file has two keys:

- `adapter`: the one adapter this flow runs on, by the name the config
  gives it.
- `steps`: the list of steps, run top to bottom.

```yaml
adapter: web
steps:
  - open: /settings
  - tap: { label: "Delete account" }
  - wait: { label: "Are you sure?" }
  - capture: delete-dialog
  - type: { id: "email", text: "ana@example.com" }
  - capture: email-filled
```

## Steps

Each step is a map with exactly one of these five keys.

- `open`: where the flow starts. The value is handed to the adapter as
  written; what it means is the adapter's (a path under a base URL, for
  the Playwright adapter).

  ```yaml
  - open: /settings
  ```

- `tap`: taps the element a target names.

  ```yaml
  - tap: { label: "Delete account" }
  ```

- `type`: types `text` into the element a target names. The target's key
  and `text` sit in the same map.

  ```yaml
  - type: { id: "email", text: "ana@example.com" }
  ```

- `wait`: waits until the element a target names is on screen.

  ```yaml
  - wait: { label: "Are you sure?" }
  ```

- `capture`: takes a screenshot and names it. The image is written to
  `<output>/<flow>/<name>.png`, and replaces the image of the same name
  from the last run. A capture's name may hold only letters, digits, `-`
  and `_`.

  ```yaml
  - capture: delete-dialog
  ```

## Targets

`tap`, `type` and `wait` name an element with exactly one of three
targets.

- `label`: the text a person sees on the element.

  ```yaml
  - tap: { label: "Delete account" }
  ```

- `id`: a name a developer gave the element in code: a test id on the
  web, a Key in Flutter.

  ```yaml
  - tap: { id: "settings-delete" }
  ```

- `point`: a position on screen, in pixels from the top left.

  ```yaml
  - tap: { point: { x: 640, y: 512 } }
  ```

Not every adapter takes every step and target. Each adapter says which
it supports, and `shottie check` compares a flow against it.

## How a flow runs

A flow runs top to bottom and stops at the first step that fails. The
images captured before that step are kept.

Shottie only drives the app and captures. Put the app's data and server
responses in place before a run. To capture the same screens in another
state, put the app in that state and run the flows again.

## The config

`shottie init` writes `shottie.yaml`. Every other command reads it, from the
current folder or the nearest folder above it. It has three keys:

```yaml
# Read by every shottie command.
# Found from the current folder upwards.

# Where the flow files live: one file per flow.
flows: shottie/flows

# Where the images go:
#   <output>/<flow>/<capture>.png
output: shottie/captures

# The adapters this project uses. A flow names
# one in its "adapter:" line. The value is the
# command that starts it, with its own options.
adapters:
  web: shottie-playwright --base-url http://localhost:3000
```

- `flows`: the folder that holds the flow files.
- `output`: the folder the images go under.
- `adapters`: each adapter's name, and the command that starts it. An
  adapter's own options go on its command line.

`flows` and `output` are relative to the folder that holds
`shottie.yaml`. An adapter's command runs from that folder too.

## The commands

Every command prints JSON when its output goes to a program, and plain
words in a person's terminal. `--json` forces JSON. Both say the same
thing and exit with the same code.

In every report, `ok` says whether the command succeeded. When it is
false, `problems` lists what went wrong, and the exit code is 1. A
problem may carry the step it is at, what is `supported`, and a `hint`
that says what to do. A command line shottie cannot parse prints its
usage and exits with 2.

Paths in a report are relative to the current folder when they are
under it, and full paths otherwise.

Every command but `init` needs a config. With none, it prints this and
exits with 1:

```json
{
  "ok": false,
  "problems": [
    {
      "problem": "no shottie.yaml in this folder or any above it",
      "hint": "run shottie init"
    }
  ]
}
```

### `shottie init`

Writes the commented `shottie.yaml` in the current folder. It writes no
folders and no flows. Exit 0:

```json
{
  "ok": true,
  "config": "shottie.yaml"
}
```

When `shottie.yaml` is already there, it changes nothing. Exit 1:

```json
{
  "ok": false,
  "problems": [
    {
      "problem": "shottie.yaml already exists here"
    }
  ]
}
```

### `shottie check <flow>`

Checks one flow, by name, against its adapter. It runs nothing in the
app. It lists every problem the flow has at once, each with its step
number. Valid, exit 0:

```json
{
  "ok": true,
  "flow": "settings",
  "adapter": "web"
}
```

A flow that isn't there, exit 1:

```json
{
  "ok": false,
  "flow": "inbox",
  "problems": [
    {
      "problem": "no flow named inbox in shottie/flows"
    }
  ]
}
```

A flow with problems in its steps is shown in the example below.

### `shottie run <flow>...`

Runs one or more flows, by name, in the order given. Each flow is
checked first; a flow that fails its check is not run, and is reported
with the check's problems. One flow failing doesn't stop the rest.
`captures` lists the images each flow wrote. Every flow passed, exit 0:

```json
{
  "ok": true,
  "flows": [
    {
      "flow": "settings",
      "adapter": "web",
      "ok": true,
      "captures": [
        "shottie/captures/settings/delete-dialog.png",
        "shottie/captures/settings/email-filled.png"
      ]
    }
  ]
}
```

A step failed in the second flow (`shottie run settings compose`), exit
1. The image captured before that step is kept and listed:

```json
{
  "ok": false,
  "flows": [
    {
      "flow": "settings",
      "adapter": "web",
      "ok": true,
      "captures": [
        "shottie/captures/settings/delete-dialog.png",
        "shottie/captures/settings/email-filled.png"
      ]
    },
    {
      "flow": "compose",
      "adapter": "web",
      "ok": false,
      "captures": [
        "shottie/captures/compose/start.png"
      ],
      "problems": [
        {
          "step": 3,
          "problem": "no element with label Compose"
        }
      ]
    }
  ]
}
```

`--output <folder>` writes the images under that folder instead of the
config's `output`; a relative folder is relative to the current folder.
`shottie run --output /tmp/try settings`, exit 0:

```json
{
  "ok": true,
  "flows": [
    {
      "flow": "settings",
      "adapter": "web",
      "ok": true,
      "captures": [
        "/tmp/try/settings/delete-dialog.png",
        "/tmp/try/settings/email-filled.png"
      ]
    }
  ]
}
```

## A complete example

`shottie/flows/settings.yaml`, with two mistakes:

```yaml
adapter: web
steps:
  - open: /settings
  - type: { text: "ana@example.com" }
  - capture: email-filled
  - tap: { label: "Delete account" }
  - wait: { label: "Are you sure?" }
  - capture: delete dialog
```

`shottie check settings` finds both. Exit 1:

```json
{
  "ok": false,
  "flow": "settings",
  "adapter": "web",
  "problems": [
    {
      "step": 2,
      "problem": "a target has exactly one of label, id or point"
    },
    {
      "step": 6,
      "problem": "a capture's name may hold only letters, digits, - and _"
    }
  ]
}
```

The fix: give step 2 a target, and step 6 a name without a space.

```yaml
adapter: web
steps:
  - open: /settings
  - type: { id: "email", text: "ana@example.com" }
  - capture: email-filled
  - tap: { label: "Delete account" }
  - wait: { label: "Are you sure?" }
  - capture: delete-dialog
```

`shottie check settings` now passes. Exit 0:

```json
{
  "ok": true,
  "flow": "settings",
  "adapter": "web"
}
```

`shottie run settings` writes the two images. Exit 0:

```json
{
  "ok": true,
  "flows": [
    {
      "flow": "settings",
      "adapter": "web",
      "ok": true,
      "captures": [
        "shottie/captures/settings/email-filled.png",
        "shottie/captures/settings/delete-dialog.png"
      ]
    }
  ]
}
```
