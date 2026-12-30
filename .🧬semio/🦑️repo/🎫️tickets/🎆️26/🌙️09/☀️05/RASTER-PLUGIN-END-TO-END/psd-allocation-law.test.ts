import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import fixture from "./psd-allocation-law.json" with { type: "json" };

test("over-grant allocation is charged once and its owner can only retire", () => {
  const oracle = new Database(":memory:");
  try {
    const next = oracle.query(`
      select case
        when ?2 = 'retire' then 'retired'
        when ?1 = 'unreserved' and ?3 >= ?5
          then case when ?4 <= ?3 then 'reserved' else 'failed' end
        else ?1
      end as state,
      case when ?1 = 'unreserved' and ?2 = 'reserve' and ?3 >= ?5 then ?4 else 0 end as charged
    `);
    let state = "unreserved";
    for (const step of fixture.steps) {
      const row = next.get(state, step.operation, step.grant, step.allocatorCapacity, fixture.capacity) as { state: string; charged: number };
      expect(row).toEqual({ state: step.state, charged: step.charged });
      state = row.state;
    }
  } finally { oracle.close(); }
});
