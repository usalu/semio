const fs = require("node:fs"), path = require("node:path"), { spawnSync } = require("node:child_process");
const fixture = JSON.parse(fs.readFileSync(path.join(__dirname, "sparse-thumbnail-dispatch.json"), "utf8"));
const binary = path.join(__dirname, "🗑️generated", "sparse-thumbnail-dispatch-harness");
let assertions = 0;
for (const test of fixture.cases) {
  const run = spawnSync(binary, test.steps, { encoding: "utf8" });
  if (run.status !== 0) throw new Error(`${test.id}: ${run.stderr}`);
  if (JSON.stringify(JSON.parse(run.stdout)) !== JSON.stringify(test.events)) throw new Error(`${test.id}: ${run.stdout}`);
  assertions += test.events.length;
}
console.log(`${assertions} Rust deferred thumbnail dispatch assertions passed`);
