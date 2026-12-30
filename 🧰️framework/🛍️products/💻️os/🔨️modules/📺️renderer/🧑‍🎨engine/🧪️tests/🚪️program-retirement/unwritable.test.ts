import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { admitProgramRetirementV1, retirementSkipPersistenceV1 } from "../../🧱️elements/🏛️ShellHost/🚪️program-retirement/🟦️.ts";
import fixture from "./unwritable.json";

test("unwritable pending document changes require explicit discard", async () => {
  const db = new Database(":memory:");
  const oracle = db.query(`SELECT CASE
    WHEN EXISTS(SELECT 1 FROM json_each(?1) e WHERE json_extract(e.value,'$.awaiting') = 0 AND EXISTS(SELECT 1 FROM json_each(e.value,'$.bindings') b WHERE b.value = 0)) THEN 'persist'
    WHEN EXISTS(SELECT 1 FROM json_each(?1) e WHERE json_extract(e.value,'$.pending') > 0) THEN 'confirm'
    ELSE 'skip' END AS action`);
  for (const row of fixture.cases) {
    const entries = row.entries.map(entry => ({ persistence: { awaiting: entry.awaiting }, status: { pendingMutations: entry.pending }, persistenceBindings: entry.bindings }));
    let action: string;
    try { action = retirementSkipPersistenceV1(entries, gone => gone) ? "skip" : "persist"; } catch { action = "confirm"; }
    expect(action, row.name).toBe(row.expected);
    expect((oracle.get(JSON.stringify(row.entries)) as {action:string}).action, row.name).toBe(row.expected);
    if (action !== "confirm") continue;
    let prompted = 0;
    const lease = await admitProgramRetirementV1({ owners: ["raster"], signal: new AbortController().signal, current: () => true,
      quiesce: async () => true, seal: () => () => {}, persist: async () => { retirementSkipPersistenceV1(entries, gone => gone); },
      confirmDiscard: async () => { prompted++; return false; } });
    expect(prompted, row.name).toBe(1);
    expect(lease, row.name).toBeNull();
  }
  db.close();
});

test("explicit discard can still approve retirement", async () => {
  const entry = { persistence: { awaiting: false }, status: { pendingMutations: 1 }, persistenceBindings: [true] };
  let prompted = 0, unsealed = 0;
  const lease = await admitProgramRetirementV1({ owners: ["raster"], signal: new AbortController().signal, current: () => true,
    quiesce: async () => true, seal: () => () => { unsealed++; },
    persist: async () => { retirementSkipPersistenceV1([entry], gone => gone); },
    confirmDiscard: async () => { prompted++; return true; } });
  expect(prompted).toBe(1);expect(lease?.current()).toBe(true);
  lease?.release();expect(unsealed).toBe(1);
});
