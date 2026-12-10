#!/usr/bin/env node
// shottie's adapter for web apps: runs one flow in headless Chromium with
// Playwright, as shottie's adapter contract asks.
const fs = require("node:fs");
const path = require("node:path");
const { parseArgs } = require("node:util");
const { chromium, errors } = require("playwright");

async function main() {
  const { values, positionals } = parseArgs({
    options: { "base-url": { type: "string" }, "storage-state": { type: "string" } },
    allowPositionals: true,
  });
  if (positionals[0] === "describe") {
    console.log(JSON.stringify({ steps: ["open", "tap", "type", "wait", "capture"], targets: ["label", "id", "point"] }));
    return;
  }
  if (positionals[0] !== "run") {
    process.exitCode = 2;
    return;
  }
  const flow = JSON.parse(fs.readFileSync(0, "utf8"));
  const browser = await chromium.launch();
  const steps = [];
  try {
    const context = await browser.newContext({
      baseURL: values["base-url"],
      storageState: values["storage-state"],
      viewport: { width: 1280, height: 720 },
    });
    context.setDefaultTimeout(10_000);
    const page = await context.newPage();
    for (const step of flow.steps) {
      try {
        await perform(page, step, flow.output);
        steps.push({ ok: true });
      } catch (e) {
        steps.push({ ok: false, problem: problem(e, step.target) });
        break;
      }
    }
  } finally {
    await browser.close();
  }
  console.log(JSON.stringify({ ok: steps.every((s) => s.ok), steps }));
}

async function perform(page, { step, value, target = {}, text, name }, output) {
  const { label, id, point } = target;
  // A label is a field's label for `type`, and the element's visible text otherwise.
  const byLabel = step === "type" ? "getByLabel" : "getByText";
  const element = label !== undefined ? page[byLabel](label, { exact: true }) : id !== undefined ? page.getByTestId(id) : null;
  switch (step) {
    case "open":
      return page.goto(value);
    case "tap":
      return element ? element.click() : page.mouse.click(point.x, point.y);
    case "type":
      if (element) {
        await element.fill(text);
        // fill raises nothing when the field ignores it, e.g. one made inert by a modal dialog.
        const typed = await element.evaluate((e) => ("value" in e ? e.value : e.innerText));
        if (typed !== text) throw new Error(`could not type into ${label !== undefined ? "label" : "id"} ${label ?? id}`);
        return;
      }
      await page.mouse.click(point.x, point.y);
      return page.keyboard.type(text);
    case "wait":
      if (!element) throw new Error("wait needs a label or an id");
      return element.waitFor();
    case "capture":
      return page.screenshot({ path: path.join(output, `${name}.png`) });
  }
}

// What went wrong at a step, in words an agent can act on.
function problem(e, target = {}) {
  const [kind, value] = Object.entries(target)[0] ?? [];
  if (e instanceof errors.TimeoutError && (kind === "label" || kind === "id")) {
    return `no element with ${kind} ${value}`;
  }
  return e.message.split("\n")[0];
}

main().catch((e) => {
  console.error(e.message.split("\n")[0]);
  process.exitCode = 1;
});
