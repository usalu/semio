const assert = require("node:assert/strict");
const {readFileSync} = require("node:fs");
const Ajv = require("ajv");

const schema = JSON.parse(readFileSync(process.argv[2], "utf8"));
const rows = JSON.parse(readFileSync(process.argv[3], "utf8"));
const validate = new Ajv({strict: false}).compile({
  definitions: schema.definitions,
  $ref: "#/definitions/ActionReceiptReport",
});
for (const row of rows.cases) {
  const accepted = row.bytes <= row.limit && validate(row.decoded)
    && row.decoded.task === rows.request.task && row.decoded.key === rows.request.action_key;
  assert.equal(accepted, row.accepted, row.name);
}
console.log(`${rows.cases.length} typed MCP receipt outcomes matched the Python and Ajv oracle`);
