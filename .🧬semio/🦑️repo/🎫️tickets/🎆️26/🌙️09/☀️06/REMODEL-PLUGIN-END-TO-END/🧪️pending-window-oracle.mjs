import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import _ from "lodash";
const file = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🖼️render/📥️staging/🪟️projections/🧪️tests/🔣️pending-window.csv";
for (const line of (await readFile(file, "utf8")).trimEnd().split("\n").slice(1)) {
  const [window, focused, roster, expected, kind] = line.split(",");
  const windows = roster ? roster.split(";").map(entry => { const [id, windowKind] = entry.split(":"); return { id, windowKind }; }) : [];
  const found = _.find(windows, { id: window || focused });
  assert.deepEqual(found ? [found.id, found.windowKind] : null, expected ? [expected, kind] : null);
}
console.log("Pending-window fixture agrees with lodash.");
