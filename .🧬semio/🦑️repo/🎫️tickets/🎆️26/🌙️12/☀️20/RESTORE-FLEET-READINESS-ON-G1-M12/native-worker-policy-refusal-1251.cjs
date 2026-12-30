const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const Ajv = require("ajv");
const repo = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build";
const ready = path.join(repo, "🌐️remote-execution/🛰️sidecar/🚦️ready");
const policy = JSON.parse(fs.readFileSync(path.join(ready, "🧬️schema/🔣️.json"))).definitions.WorkerReadPolicy.const;
const fixtures = JSON.parse(fs.readFileSync(path.join(__dirname, "native-worker-policy-refusal-1251.cases.json")));
const keys = Object.keys(policy);
const validate = new Ajv().compile({
  type: "object",
  required: keys,
  properties: Object.fromEntries(keys.map(key => [key, { type: "integer", minimum: 1 }])),
});
for (const test of fixtures) {
  const values = { ...policy };
  if (test.change === "remove") delete values[test.field];
  if (test.change === "replace") values[test.field] = test.value;
  assert.equal(validate(values), test.proceeds, JSON.stringify(test));
}
const patch = fs.readFileSync(path.join(__dirname, "🗑️generated/native-worker-policy-refusal-1251.patch"), "utf8");
const guard = "+    validate_embedded_worker_read_policy().map_err(io::Error::other)?;";
for (const [file, functionName] of [["📐️observation/🦀️.rs", "observe_named"], ["🩺️workers/🦀️.rs", "collect"]]) {
  const section = patch.split("\n--- a/").find(value => value.startsWith(ready + "/" + file + "\n"));
  assert.ok(section);
  const addedGuard = section.indexOf(guard);
  assert.ok(addedGuard > section.indexOf("fn " + functionName + "("));
  assert.equal(section.slice(section.lastIndexOf("\n", addedGuard - 2) + 1, addedGuard).trimEnd().at(-1), "{");
}
assert.ok(patch.includes("+    roster_deadline().map_err(|error| error.code().to_owned())?;"));
console.log(JSON.stringify({ cases: fixtures.length, guardEntries: 2 }));
