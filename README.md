# shottie

**Archived on 10 December 2026.** No more work is planned here: for the
apps shottie was built for, the driver's own script (a Playwright file,
or Marionette commands for Flutter) does the job with less in the way.
The reasons are in `brain/decisions.md`, under `archived`. What follows
describes the tool as it was left, and it still works.

Shottie captures screenshots of an app's screens and states. It reads
flow files, each a list of steps that reaches some screens, hands each
flow to an adapter that drives the app, and writes the images to a
folder. It is built for AI agents to run at a developer's request.

## Install

It needs Rust (with rustup), Node and macOS or Linux; the first run
below also uses python3. From this repo:

```sh
cargo install --path .
cd adapters/playwright
npm install
npm link
npx playwright install chromium
```

This puts `shottie` and the Playwright adapter, `shottie-playwright`, on
your `PATH`.

## A first run

Serve the Playwright adapter's test page, from this repo, and leave it
running:

```sh
python3 -m http.server 3000 --directory adapters/playwright/test
```

In another terminal, in a new folder, write the config and make the
flows folder:

```sh
shottie init
mkdir -p shottie/flows
```

Its `web` adapter already points at `http://localhost:3000`. Write a
flow, `shottie/flows/delete.yaml`:

```yaml
adapter: web
steps:
  - open: /fixture.html
  - tap: { label: "Delete account" }
  - wait: { label: "Are you sure?" }
  - capture: dialog
```

Run it:

```sh
shottie run delete
```

The image is at `shottie/captures/delete/dialog.png`. For your own app,
point `--base-url` in `shottie.yaml` at it.

## The Playwright adapter

It drives a web app in headless Chromium. It takes two options, on its
command line in `shottie.yaml`:

- `--base-url <url>`: where an `open` step's path starts.
- `--storage-state <file>`: a saved session, so every flow starts signed
  in. A relative path is relative to the folder that holds
  `shottie.yaml`.

```yaml
adapters:
  web: shottie-playwright --base-url http://localhost:3000 --storage-state session.json
```

To save a session, run this in `adapters/playwright/`, sign in in the
window that opens, then close it:

```sh
npx playwright open --save-storage /path/to/my-app/session.json http://localhost:3000
```

A `label` target is the element's visible text for `tap` and `wait`, and
a field's label for `type`. An `id` target is a `data-testid`.

## References

- [Writing flows](docs/flow.md): the flow file, its steps and targets,
  the config and the commands.
- [Building an adapter](docs/adapter.md): what shottie asks of an
  adapter, with a skeleton to start from.
