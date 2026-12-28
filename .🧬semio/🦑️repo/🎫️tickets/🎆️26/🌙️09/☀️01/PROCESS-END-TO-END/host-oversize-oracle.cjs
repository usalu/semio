const fs = require("node:fs");
const assert = require("node:assert/strict");
const Ajv = require("ajv");
const base = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/👷️job/📨️emission/🏛️host/🧪️tests/";
const fixture = JSON.parse(fs.readFileSync(base+"oversize.json", "utf8"));
const schema = JSON.parse(fs.readFileSync(base+"oversize.schema.json", "utf8"));
assert.ok(new Ajv().validate(schema, fixture));
for (const row of fixture.cases) {
  const input = " ".repeat(row.prefixSpaces) + row.input;
  assert.deepEqual(JSON.parse(input), []);
  assert.equal(Buffer.byteLength(input) > 262144 ? "refused" : "empty", row.outcome);
}
console.log("Ajv and JSON oracle matched all four cases");
