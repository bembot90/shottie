// A fake adapter for shottie's transcript cases. `describe` takes every
// step and the targets label and point. `run` writes a small file for each
// capture, with what it was handed beside them as input.json, and fails the
// first step whose target is the label `missing`. With --garbage its run
// answer isn't JSON; with --no-image it captures without writing images.
const fs = require("fs");
const path = require("path");

const [mode, verb] = process.argv.length > 3 ? process.argv.slice(2) : [null, process.argv[2]];
if (verb === "describe") {
  console.log(JSON.stringify({ steps: ["open", "tap", "type", "wait", "capture"], targets: ["label", "point"] }));
} else if (verb === "run" && mode === "--garbage") {
  console.log("this is not JSON");
  console.error("the fake adapter answers in riddles");
} else if (verb === "run") {
  const input = fs.readFileSync(0, "utf8");
  const flow = JSON.parse(input);
  fs.writeFileSync(path.join(flow.output, "input.json"), input + "\n");
  const steps = [];
  for (const step of flow.steps) {
    if (step.target?.label === "missing") {
      steps.push({ ok: false, problem: "no element with label missing" });
      break;
    }
    if (step.step === "capture" && mode !== "--no-image") {
      fs.writeFileSync(path.join(flow.output, `${step.name}.png`), `${step.name}\n`);
    }
    steps.push({ ok: true });
  }
  console.log(JSON.stringify({ ok: steps.every((s) => s.ok), steps }));
} else {
  process.exit(2);
}
