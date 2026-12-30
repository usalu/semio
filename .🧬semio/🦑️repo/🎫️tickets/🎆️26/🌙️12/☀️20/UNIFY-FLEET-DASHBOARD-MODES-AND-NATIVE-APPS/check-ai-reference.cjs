const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const Ajv = require("ajv");

const dashboard = path.resolve(__dirname, "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard");
const contract = JSON.parse(fs.readFileSync(path.join(dashboard, "🎛️console/contract.json"), "utf8"));
const fixture = JSON.parse(fs.readFileSync(path.join(dashboard, "🧫️fixtures/ai-accounts.json"), "utf8"));
const validate = new Ajv().compile({ definitions: contract.definitions, $ref: "#/definitions/aiAccount" });

for (const { expected } of Object.values(fixture)) {
  assert.ok(validate(expected), JSON.stringify(validate.errors));
  assert.equal(JSON.stringify(expected).includes("@"), false);
}
assert.equal(validate({ ...fixture.codex.expected, limits: [{ name: "primary", usedPercent: 104 }] }), false);
const antigravityBuckets = fixture.antigravity.usage.command.data.groups.flatMap(group => group.buckets);
const antigravityLimits = antigravityBuckets.map(bucket => ({
  name: bucket.id,
  usedPercent: 100 - bucket.remaining_fraction * 100,
  windowMinutes: { weekly: 10080, "5h": 300 }[bucket.window],
  resetAt: bucket.reset_time ? Date.parse(bucket.reset_time) : null,
  resetAvailable: null,
}));
assert.deepEqual(antigravityLimits, fixture.antigravity.expected.limits);
console.log("AI account fixture passes the dashboard contract");
