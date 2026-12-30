const fs = require("node:fs"), path = require("node:path"), { spawnSync } = require("node:child_process");
const fixture = JSON.parse(fs.readFileSync(path.join(__dirname, "sparse-thumbnail-lifecycle.json"), "utf8"));
const binary = path.join(__dirname, "🗑️generated", "sparse-thumbnail-lifecycle-harness");
let assertions = 0;
for (const test of fixture.cases) {
  const { x, y, rgba } = fixture.pixel;
  const run = spawnSync(binary, [String(fixture.width), String(fixture.height), String(x), String(y), ...rgba.map(String), ...test.steps], { encoding: "utf8" });
  if (run.status !== 0) throw new Error(`${test.id}: ${run.stderr}`);
  const actual = JSON.parse(run.stdout);
  if (JSON.stringify(actual) !== JSON.stringify(test.events)) throw new Error(`${test.id}: ${JSON.stringify(actual)}`);
  assertions += test.events.length;
}
console.log(`${assertions} sparse lifecycle assertions passed`);
