/** 🔣 Independently validate the held and unheld egress expectations. */
const {readFileSync} = require("node:fs");
const {join} = require("node:path");
const Ajv = require("ajv");
const fixture = JSON.parse(readFileSync(join(__dirname, "hold-conflict-egress.json"), "utf8"));
const validate = new Ajv({strict: true}).compile({
  type: "object",
  additionalProperties: false,
  required: ["path", "losing", "winning", "cases"],
  properties: {
    path: {type: "string", pattern: "^[a-z-]+\\.txt$"},
    losing: {type: "string", minLength: 1},
    winning: {type: "string", minLength: 1},
    cases: {
      type: "array", minItems: 2, maxItems: 2,
      items: {
        type: "object",
        additionalProperties: false,
        required: ["name", "held", "expected"],
        properties: {name: {type: "string"}, held: {type: "boolean"}, expected: {type: "object"}},
        oneOf: [true, false].map(held => ({
          properties: {
            held: {const: held},
            expected: {const: {ledger: held ? 0 : 1, losingBlobExported: !held}},
          },
        })),
      },
    },
  },
});
if (!validate(fixture) || new Set(fixture.cases.map(item => item.held)).size !== 2) throw Error(JSON.stringify(validate.errors));
console.log("AJV validated both language-neutral conflict egress cases");
