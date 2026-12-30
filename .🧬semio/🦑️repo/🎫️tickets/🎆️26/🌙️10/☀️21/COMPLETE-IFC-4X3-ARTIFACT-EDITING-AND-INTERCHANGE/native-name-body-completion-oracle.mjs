import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
const fixture = JSON.parse(await readFile(new URL("./native-name-body-completion-cases.json", import.meta.url), "utf8"));
assert.equal(fixture.schemaVersion, 1);
for (const row of fixture.cases) {
  let cursor = "active", phase = 9, output = false, transfers = 0, published = 0, retired = 0, cancelled = false;
  for (const turn of row.turns) {
    if (turn === "cancel") { cancelled = true; if (output) { output = false; retired++; } continue; }
    if (cancelled) continue;
    if (phase === 9 && turn === "complete-denied" && cursor === "active") { cursor = "complete"; output = true; transfers++; }
    if (phase === 9 && turn === "grant" && cursor === "complete") phase = 10;
    else if (phase === 10 && turn === "take" && output) { output = false; published++; }
  }
  assert.deepEqual({ cursorTransfers: transfers, published, retired }, { cursorTransfers: row.cursorTransfers, published: row.published, retired: row.retired }, row.id);
}
console.log(`${fixture.cases.length} independent completion schedules passed; native Rust was not executed`);
