/** 🧪️ Runs the claimed-chord cases of the staged fixture against the staged window scope module, with an independent set-intersection oracle. */
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import assert from "node:assert/strict";
import { join } from "node:path";

const shell = join(import.meta.dirname, "STAGE-UI/tree/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost");
const scratch = join(import.meta.dirname, "🗑️generated/ui-check");
mkdirSync(scratch, { recursive: true });
writeFileSync(join(scratch, "window-scope.ts"), readFileSync(join(shell, "⌨️window-scope/🟦️.ts"), "utf8").replace(/^import .*\n/gmu, ""));
const { appClaimedShellChordsV1, reservedShellChordsV1 } = await import(join(scratch, "window-scope.ts"));
const fixture = JSON.parse(readFileSync(join(shell, "🧪️tests/🧫️fixtures/⌨️window-scope/🔣️.json"), "utf8")).claimedChords;
for (const row of fixture.cases) {
  const claimed = appClaimedShellChordsV1(row.keys.map((keys: string) => ({ keys, action: { action: `app.${keys}` } })), fixture.shellTable, row.overrides);
  const table: Record<string, string> = { ...fixture.shellTable, ...row.overrides };
  const oracle = ["ui.find.toggle", "ui.search.toggle"].filter((id) => row.keys.includes(table[id])).map((id) => [table[id], id]);
  assert.deepEqual([...claimed].sort(), [...row.claimed].sort(), row.id);
  assert.deepEqual(oracle.sort(), [...row.claimed].sort(), `${row.id}: oracle`);
  assert.deepEqual([...reservedShellChordsV1(fixture.shellTable, row.overrides, claimed)].sort(), [...row.reserved].sort(), row.id);
  console.log("ok", row.id);
}
