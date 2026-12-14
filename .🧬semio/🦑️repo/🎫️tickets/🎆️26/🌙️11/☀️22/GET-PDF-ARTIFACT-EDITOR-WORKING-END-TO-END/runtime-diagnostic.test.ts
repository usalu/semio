import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import cases from "./runtime-diagnostic-fixture.json";

test("diagnostic marks are opt-in and bounded", () => {
  const db = new Database(":memory:");
  try {
    for (const row of cases) {
      const oracle = db.query("select ?1 = '1' as enabled, ?1 = '1' and ?2 >= 128 as clear").get(row.enabled, row.count) as { enabled: number | null; clear: number | null };
      expect(Boolean(oracle.enabled)).toBe(row.expected);
      expect(Boolean(oracle.clear)).toBe(row.clear);
    }
  } finally { db.close(); }
});
