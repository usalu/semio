import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import cases from "./save-poll-slice-cases.json";

test("raw clock, retained movement and original turn fuel gate", () => {
  const db = new Database(":memory:");
  try {
    const query = db.query(`select case when ?1 is null or ?2 is null or ?3 is null
      or ?3 < ?2 or ?3 >= min(?1 + ?4, ?5) or ?8 or ?9 or ?10
      or not (?7 < ?6 or ?11) then 0 else 1 end as repeat`);
    for (const row of cases.rows.filter(row => row.id !== "u64-deadline-overflow")) {
      const n = (value: string | null) => value === null ? null : Number(value);
      expect(query.get(n(row.start), n(row.prev), n(row.now), n(row.slice), n(row.deadline),
        row.before, row.after, Number(row.blocked), Number(row.cancel), Number(row.yielding), Number(row.retained)), row.id)
        .toEqual({ repeat: Number(row.expect) });
    }
    const overflow = cases.rows.find(row => row.id === "u64-deadline-overflow")!;
    expect(BigInt(overflow.start!) + BigInt(overflow.slice) > (1n << 64n) - 1n).toBe(true);
    expect(overflow.expect).toBe(false);
  } finally { db.close(); }
});
