const assert = require("node:assert/strict");
const {createHash} = require("node:crypto");
const {readFileSync} = require("node:fs");
const {join} = require("node:path");
const Ajv = require("ajv");

const [engine, status] = process.argv.slice(2);
const read = path => JSON.parse(readFileSync(path, "utf8"));
const schema = read(join(engine, "🧬️schema", "🔣️.json"));
const requests = read(join(status, "🧪️tests", "🔣️.json"));
const receipts = read(join(engine, "🧪️tests", "action-receipt.json"));
const ajv = new Ajv({strict: false});
const compile = name => ajv.compile({definitions: schema.definitions, $ref: "#/definitions/" + name});
const requestValid = compile("ActionReceiptRequest");
const entryValid = compile("Entry");

for (const row of requests.taskLengths) {
  const task = row.unit.repeat(row.count);
  assert.equal(requestValid({key: "a".repeat(64), task}), row.native, JSON.stringify(row));
}

const digest = createHash("sha256").update(JSON.stringify([])).digest("hex");
assert.equal(digest, schema.definitions.ActionReceiptPolicy.const.emptyOutputsDigest);
for (const row of receipts.cases) {
  let value = row.value;
  if (typeof value === "string") {
    try { value = JSON.parse(value); } catch { value = null; }
  }
  const match = entryValid(value) && value.task === receipts.query.task && value.key === receipts.query.key
    && value.files.length === 0 && value.digest === digest;
  assert.equal(match ? "matched" : "missing", row.status, row.name);
}
console.log(`${requests.taskLengths.length} task limits and ${receipts.cases.length} receipt outcomes matched Ajv and SHA-256`);
