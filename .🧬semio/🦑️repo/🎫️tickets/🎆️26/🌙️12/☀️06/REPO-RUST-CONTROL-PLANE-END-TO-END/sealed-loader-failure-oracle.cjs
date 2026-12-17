const assert = require("node:assert/strict");
const fs = require("node:fs");
const { getSystemErrorMap } = require("node:util");
const Ajv = require("ajv");

const rows = JSON.parse(fs.readFileSync(process.argv[2], "utf8"));
const validate = new Ajv({ strict: true }).compile({
  type: "object",
  additionalProperties: false,
  required: ["id", "output", "line", "column", "message"],
  properties: {
    id: { type: "string", minLength: 1 },
    output: { type: "string" },
    line: { type: "integer", minimum: 0 },
    column: { type: "integer", minimum: 0 },
    message: { type: "string", minLength: 1, maxLength: 300 },
  },
});
const nativeNames = new Set(Array.from(getSystemErrorMap().values(), pair => pair[0]));

for (const row of rows) {
  assert.ok(validate(row), row.id);
  const lines = row.output.split("\n").map(line => line.trim()).filter(Boolean);
  const diagnosis = lines.find(text => {
    const name = text.split(":", 1)[0];
    return nativeNames.has(name) || name === "error" || name.endsWith("Error");
  });
  const position = lines.map(text => text.match(/:(\d+):(\d+)$/)).find(Boolean);
  const message = (diagnosis ?? lines[0] ?? "the candidate did not load").replace(/\.+$/, "");
  assert.deepEqual({ line: Number(position?.[1] ?? 0), column: Number(position?.[2] ?? 0), message },
    { line: row.line, column: row.column, message: row.message }, row.id);
}
console.log(`Ajv and libuv errno names verified ${rows.length} sealed loader diagnostics`);
