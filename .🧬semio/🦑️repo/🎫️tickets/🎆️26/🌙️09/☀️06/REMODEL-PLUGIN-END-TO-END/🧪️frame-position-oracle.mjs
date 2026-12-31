import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { resolve } from "node:path";
const require = createRequire(resolve("package.json"));
const lodash = require("lodash");
const fixture = JSON.parse(await readFile("✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/📷️capture/🪟️windows/🖼️frames/🧪️tests/🗂️sheet/🔣️frame-position.json", "utf8"));
const schema = JSON.parse(await readFile("✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/📷️capture/🪟️windows/🖼️frames/🧪️tests/🗂️sheet/🔣️frame-position.schema.json", "utf8"));
const Ajv = require("ajv");
assert.ok(new Ajv().validate(schema, fixture));
for (const row of fixture.cases) {
  assert.equal(lodash.nth(row.indices, row.position), row.expected);
  assert.notEqual(lodash.indexOf(row.indices, row.from), -1);
  assert.equal(lodash.nth(row.indices, row.indices.length), undefined);
}
console.log("frame position oracle: " + fixture.cases.length + " cases");
