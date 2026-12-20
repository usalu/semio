import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { offloadDeadlineMillisecondsV1 } from "../../📐️policy/🟦️.ts";
import cases from "./wasm-floor.json" with { type: "json" };

test("linked Wasm receives a bounded execution floor independently of ordinary compiler units", () => {
 const db = new Database(":memory:");
 try {
  const oracle = db.query("select case when ?1 is null then case when ?2 then 1200000 else 90000 end else min(case when ?2 then 1200000 else 900000 end, max(case when ?3 then 900000 else 30000 end, ?1 * 2)) end as budget");
  for (const row of cases) {
   expect((oracle.get(row.cost, Number(row.long), Number(row.wasm)) as { budget: number }).budget).toBe(row.expected);
   expect(offloadDeadlineMillisecondsV1(row.cost ?? undefined, row.long, row.wasm)).toBe(row.expected);
  }
 } finally { db.close(); }
});
