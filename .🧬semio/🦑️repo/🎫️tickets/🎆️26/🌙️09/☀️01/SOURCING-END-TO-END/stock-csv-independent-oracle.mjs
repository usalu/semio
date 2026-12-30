import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { csvParseRows, dsvFormat } from "d3-dsv";

const fixture = JSON.parse(readFileSync("✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/📤️transfer/🔣️.json", "utf8"));
for (const row of fixture.parsed) {
  const actual = dsvFormat(row.delimiter).parseRows(row.text.replace(/^\uFEFF/, ""));
  assert.deepEqual(actual, row.records, row.note);
}
for (const row of fixture.records) {
  const expected = row.cells.map(cell => /^[=+\-@\t\r]/.test(cell) ? "'" + cell : cell);
  assert.deepEqual(csvParseRows(row.record), [expected], row.note);
}
console.log(`d3-dsv oracle: ${fixture.parsed.length} input tables and ${fixture.records.length} output records passed`);
