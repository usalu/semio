const assert = require("node:assert/strict");
const fs = require("node:fs");
const Ajv = require("ajv");

const rows = JSON.parse(fs.readFileSync(process.argv[2], "utf8"));
const schema = {
  type: "array",
  items: {
    type: "object",
    required: ["name", "args", "json"],
    additionalProperties: false,
    properties: {
      name: {type: "string", minLength: 1},
      args: {type: "array", items: {type: "string", pattern: "^\\S+$"}},
      json: {type: ["boolean", "null"]},
    },
  },
};
const ajv = new Ajv({strict: true});
assert(ajv.validate(schema, rows), ajv.errorsText(ajv.errors));
const route = /^(?:--tool(?:=| )semio )?capacity status(?: (--json))?$/;
for (const row of rows) {
  const subject = row.args.join(" ").replace(/(^| )--language(?:=| )(en|de)(?= |$)/g, "").trim();
  const match = route.exec(subject);
  assert.equal(match ? Boolean(match[1]) : null, row.json, row.name);
}
console.log(rows.length + " portable cases matched with independent Ajv and grammar validation.");
