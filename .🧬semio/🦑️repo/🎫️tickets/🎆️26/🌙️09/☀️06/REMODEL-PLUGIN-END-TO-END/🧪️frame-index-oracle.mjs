import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import _ from "lodash";
const path = resolve("✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️reconstruction-session/🎁️products-and-outbox/🧪️tests/📊️frame-index-admission/🧫️cases.json");
for (const row of JSON.parse(await readFile(path, "utf8"))) {
  const repeats = Object.entries(_.groupBy(row.indices, String)).filter(([, values]) => values.length > 1).map(([value]) => Number(value));
  assert.deepEqual(repeats, row.duplicate === null ? [] : [row.duplicate], row.name);
}
console.log("Six duplicate-index fixture outcomes agree with lodash.");
