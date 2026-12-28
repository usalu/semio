import { readFileSync } from "node:fs";
import assert from "node:assert/strict";
import { Validator } from "jsonschema";
const root = "✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🖌️session/📥️snapshot-import/🧪️tests/";
const read = p => JSON.parse(readFileSync(root + p, "utf8"));
const data=read("catalog-counts.json");
assert(new Validator().validate(data,read("catalog-counts.schema.json")).valid);
for (const row of data.cases) assert.deepEqual([...(row.hasCatalog ? (row.extra ?? [0,0,0,0]) : [0,0,0,0]),row.compatibility],row.expected);
console.log("typed catalog counts schema and independent reference passed");
