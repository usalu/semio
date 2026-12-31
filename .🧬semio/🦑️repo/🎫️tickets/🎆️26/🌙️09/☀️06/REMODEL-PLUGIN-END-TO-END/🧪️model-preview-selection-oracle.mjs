import _ from "lodash";
import { strict as assert } from "node:assert";
import { readFile } from "node:fs/promises";
const fixture = JSON.parse(await readFile(new URL("./🔣️model-preview-selection.json", import.meta.url), "utf8"));
for (const row of fixture.cases) {
  const result = _.find(row.entries, { document: row.document, source: row.selection, recipe: fixture.recipe });
  assert.equal(result?.pixels ?? null, row.expected, row.id);
}
console.log("Model preview selection oracle passed.");
