const assert = require("node:assert/strict");
const fs = require("node:fs");
const Ajv = require("ajv");
const path = require("node:path");
const fixture = JSON.parse(fs.readFileSync(path.join(__dirname, "compare-pending-cases.json"), "utf8"));
const schema = JSON.parse(fs.readFileSync(path.join(__dirname, "compare-pending-schema.json"), "utf8"));
const validate = new Ajv({ allErrors: true }).compile(schema);
assert.ok(validate(fixture), JSON.stringify(validate.errors));
for (const test of fixture.cases) {
  let stored = null;
  let active = null;
  for (const event of test.events) {
    const same = active?.id === event.id && active?.generation === event.generation;
    if (event.type === "begin") active = { state: "working", id: event.id, generation: event.generation, units: 0 };
    else if (event.type === "clear") { stored = null; active = null; }
    else if (same && event.type === "cancel" && active.state === "working") active.state = "cancelling";
    else if (same && event.type === "progress" && active.state === "working") active.units = Math.max(active.units, event.units);
    else if (same && event.type === "complete" && active.state === "working") { stored = event.report; active = null; }
    else if (same && event.type === "cancelled" && active.state === "cancelling") active = null;
  }
  const state = active ? { ...active, report: null } : { state: stored === null ? "empty" : "ready", id: null, generation: null, units: 0, report: stored };
  assert.deepEqual(state, test.expect, test.name);
}
console.log("AJV schema and " + fixture.cases.length + " comparison lifecycle cases passed");
