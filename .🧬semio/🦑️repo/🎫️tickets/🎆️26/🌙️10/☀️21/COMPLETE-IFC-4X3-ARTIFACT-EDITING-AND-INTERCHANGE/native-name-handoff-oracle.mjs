import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
const cases = JSON.parse(await readFile(new URL("./native-name-handoff-cases.json", import.meta.url), "utf8"));
assert.equal(cases.schemaVersion, 1);
for (const row of cases.cases) {
  let phase = 9, transfers = 1, output = true, published = 0, retired = 0, cancelled = false;
  for (const turn of row.turns) {
    if (turn === "cancel") { cancelled = true; if (output) { output = false; retired++; } continue; }
    if (cancelled) continue;
    if (turn === "grant" && phase === 9) phase = 10;
    if (turn === "take" && phase === 10 && output) { output = false; published++; }
  }
  assert.deepEqual({phase, transfers, published, retired}, {phase:row.phase, transfers:row.transfers, published:row.published, retired:row.retired}, row.id);
}
console.log(`${cases.cases.length} independent completed-handoff schedules passed; Rust fragment not executed`);
