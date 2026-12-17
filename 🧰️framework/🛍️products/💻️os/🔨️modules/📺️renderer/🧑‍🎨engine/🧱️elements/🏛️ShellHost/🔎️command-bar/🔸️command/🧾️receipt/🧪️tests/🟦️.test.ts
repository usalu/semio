import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import schema from "../🧬️schema/🔣️.json" with { type: "json" };
import cases from "./🔣️.json" with { type: "json" };
import { beginDirectCommandReceiptV1 } from "../🟦️.ts";

test("direct command receipts settle only for their current owner and sequence", () => {
  const db = new Database(":memory:");
  try {
    for (const row of cases) {
      const root = { dataset: {} } as unknown as HTMLElement;
      const first = beginDirectCommandReceiptV1(root, "app:norm:editor:evaluateUnits", 1);
      if (row.starts === 2) beginDirectCommandReceiptV1(root, "app:norm:editor:evaluateUnits", 1);
      first.settle(row.settle as "guest-applied" | "rejected" | "failed", () => row.current, row.commit);
      const value = root.dataset.semioCommandReceipt ? JSON.parse(root.dataset.semioCommandReceipt) : null;
      const oracle = db.query(`select
        case when ?1=2 then 'pending' when ?2=0 then null else ?3 end as state,
        case when ?1=1 and ?2=1 and ?3='guest-applied' and ?4 is not null then json_object('operation', ?4, 'revision', ?5) end as receipt
      `).get(row.starts, Number(row.current), row.settle, row.commit?.operation ?? null, row.commit?.revision ?? null) as { state: string | null; receipt: string | null };
      expect(value?.state ?? null, row.name).toBe(oracle.state);
      expect(value?.state ?? null, row.name).toBe(row.expected);
      expect(value?.commit ?? null, row.name).toEqual(oracle.receipt === null ? null : JSON.parse(oracle.receipt));
      expect(value?.commit ?? null, row.name).toEqual(row.expectedCommit ?? null);
      if (value) {
        expect(Object.keys(value).sort()).toEqual([...schema.required, ...(value.commit ? ["commit"] : [])].sort());
        expect(schema.properties.state.enum).toContain(value.state);
        expect(value.sequence).toBe(row.starts);
        expect(value.instanceId).toBe(1);
      }
    }
  } finally { db.close(); }
});
