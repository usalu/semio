import _ from "lodash";
import { strict as assert } from "node:assert";
import { readFile } from "node:fs/promises";
const file = "✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🎥️views/🧫️fixtures/photo-selection-order.json";
const fixture = JSON.parse(await readFile(file, "utf8"));
const rows = _.sortBy(fixture.poses.map((row, ordinal) => ({...row, ordinal})), [row => row.stream === null ? 1 : 0, row => row.stream ?? "", "frame", "id"]);
for (const test of fixture.cases) {
  const count = rows.length, slots = Math.min(count, test.budget);
  let ranks = Array.from({length: slots}, (_, n) => Math.floor(n * count / slots));
  const selected = test.selected ? rows.findIndex(row => row.id === test.selected) : -1;
  if (selected >= 0 && !ranks.includes(selected) && slots) { ranks.pop(); ranks.push(selected); ranks.sort((a,b) => a-b); }
  const actual = ranks.filter(rank => !test.through || rank !== selected).map(rank => rows[rank].ordinal);
  assert.deepEqual(actual, test.shown, test.id);
}
console.log("Stable photo selection agrees with Lodash.");
