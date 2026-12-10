// The Playwright adapter, run as shottie runs it, against fixture.html.
const assert = require("node:assert/strict");
const { spawnSync } = require("node:child_process");
const fs = require("node:fs");
const os = require("node:os");
const path = require("node:path");
const test = require("node:test");

const adapter = path.join(__dirname, "..", "index.js");
const shottie = path.join(__dirname, "..", "..", "..", "target", "debug", "shottie");
const baseUrl = `file://${__dirname}/`;

// Runs `steps` as one flow and returns the adapter's answer and its output folder.
function run(...steps) {
  const output = fs.mkdtempSync(path.join(os.tmpdir(), "shottie-playwright-"));
  const input = JSON.stringify({ flow: "test", output, steps });
  const answer = spawnSync("node", [adapter, "--base-url", baseUrl, "run"], { input, encoding: "utf8" });
  assert.equal(answer.status, 0, answer.stderr);
  return { result: JSON.parse(answer.stdout), output };
}

const open = { step: "open", value: "fixture.html" };
const capture = (name) => ({ step: "capture", name });
const allOk = (n) => ({ ok: true, steps: Array(n).fill({ ok: true }) });

test("describe prints the steps and targets it takes", () => {
  const answer = spawnSync("node", [adapter, "describe"], { encoding: "utf8" });
  assert.equal(answer.stdout, '{"steps":["open","tap","type","wait","capture"],"targets":["label","id","point"]}\n');
});

test("tap and wait by label, then capture", () => {
  const { result, output } = run(
    open,
    { step: "tap", target: { label: "Delete account" } },
    { step: "wait", target: { label: "Are you sure?" } },
    capture("dialog"),
  );
  assert.deepEqual(result, allOk(4));
  assert.ok(fs.statSync(path.join(output, "dialog.png")).size > 0);
});

for (const target of [{ label: "Email" }, { id: "email" }]) {
  test(`type by ${Object.keys(target)[0]} puts the text in the field`, () => {
    // The adapter fails a `type` whose text isn't in the field afterwards.
    const { result } = run(open, { step: "type", target, text: "ana@example.com" });
    assert.deepEqual(result, allOk(2));
  });
}

test("type into a field a modal dialog has made inert fails", () => {
  const { result } = run(
    open,
    { step: "tap", target: { label: "Delete account" } },
    { step: "type", target: { id: "email" }, text: "ana@example.com" },
  );
  assert.deepEqual(result, { ok: false, steps: [{ ok: true }, { ok: true }, { ok: false, problem: "could not type into id email" }] });
});

test("tap by point on the button's centre opens the dialog", () => {
  const { result } = run(open, { step: "tap", target: { point: { x: 100, y: 20 } } }, { step: "wait", target: { label: "Are you sure?" } });
  assert.deepEqual(result, allOk(3));
});

test("a missing element ends the run with its problem", () => {
  const { result } = run(open, { step: "tap", target: { label: "Nothing here" } }, capture("never"));
  assert.deepEqual(result, { ok: false, steps: [{ ok: true }, { ok: false, problem: "no element with label Nothing here" }] });
});

test("shottie run captures through this adapter", () => {
  const project = fs.mkdtempSync(path.join(os.tmpdir(), "shottie-project-"));
  fs.writeFileSync(
    path.join(project, "shottie.yaml"),
    `flows: flows\noutput: captures\nadapters:\n  web: node ${adapter} --base-url ${baseUrl}\n`,
  );
  fs.mkdirSync(path.join(project, "flows"));
  fs.writeFileSync(path.join(project, "flows", "dialog.yaml"), "adapter: web\nsteps:\n  - open: fixture.html\n  - capture: page\n");
  const answer = spawnSync(shottie, ["run", "dialog"], { cwd: project, encoding: "utf8" });
  assert.equal(answer.status, 0, answer.stdout + answer.stderr);
  assert.deepEqual(JSON.parse(answer.stdout).flows[0].captures, ["captures/dialog/page.png"]);
  assert.ok(fs.existsSync(path.join(project, "captures", "dialog", "page.png")));
});
