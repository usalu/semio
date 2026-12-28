const fs = require("node:fs");
const assert = require("node:assert/strict");
const Ajv = require("ajv/dist/2020");
const base = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/👷️job/📨️emission/🏛️host/🧪️tests/";
const fixture = JSON.parse(fs.readFileSync(base + "🔣️.json", "utf8"));
const schema = JSON.parse(fs.readFileSync(base + "📐️.json", "utf8"));
const validate = new Ajv().compile(schema);
assert.ok(validate(fixture), JSON.stringify(validate.errors));
const row = fixture.cases.find(({ name }) => name === "process-output-cap-refuses-whole-pack");
assert.ok(row);
const target = JSON.parse(row.input).flatMap(({ pluginId, topicContribution }) => {
  const { topic, payload } = topicContribution;
  return topic === "process.machines" && payload.appId === "process3d-play"
    ? [{ pluginId, topicContribution: { topic, payload } }]
    : [];
});
const bytes = (value) => Buffer.byteLength(JSON.stringify(value), "utf8");
assert.ok(target.length > 1);
assert.ok(Buffer.byteLength(row.input, "utf8") < 262144);
assert.ok(target.every((entry) => bytes([entry]) <= 24576));
assert.ok(bytes(target) > 24576);
assert.equal(row.expected, null);
console.log(`Ajv fixture valid; ${target.length} valid entries, ${bytes(target)} bytes > 24576 byte output limit`);
