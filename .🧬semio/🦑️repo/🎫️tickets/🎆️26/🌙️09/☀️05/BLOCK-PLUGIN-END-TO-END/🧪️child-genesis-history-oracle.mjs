import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";

const require = createRequire(process.cwd() + "/package.json");
const Ajv = require("ajv");
const fixture = JSON.parse(readFileSync(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/BLOCK-PLUGIN-END-TO-END/🔣️child-genesis-history.json", "utf8"));
const schema = { type: "object", required: ["parent", "slot", "child", "artifact", "dialect", "genesisBase64", "history", "steps", "refusals"], properties: { steps: { type: "array", minItems: 4, maxItems: 4 }, refusals: { type: "array", minItems: 8, uniqueItems: true } } };
assert.ok(new Ajv().validate(schema, fixture));
const [created, undone, reopened, redone] = fixture.steps;
assert.deepEqual(fixture.steps.map(row => row.action), ["create", "undo", "saveReopen", "redo"]);
assert.deepEqual(fixture.steps.map(row => row.active), [true, false, false, true]);
for (const row of fixture.steps) {
  assert.equal(row.activeArchiveMembers, Number(row.active));
  assert.equal(row.historyGenesis, true);
}
assert.ok(fixture.history.group && fixture.history.memberEvent && fixture.history.parentEdit);
assert.equal(Buffer.from(fixture.genesisBase64, "base64").toString("base64"), fixture.genesisBase64);
assert.equal(fixture.dialect.kind, "s.stdio.binary");
assert.equal(fixture.dialect.standard, "raw");
assert.equal(fixture.dialect.subset, "*");
assert.ok(created.active && !undone.active && !reopened.active && redone.active);
console.log("Child genesis history acceptance fixture is internally consistent.");
