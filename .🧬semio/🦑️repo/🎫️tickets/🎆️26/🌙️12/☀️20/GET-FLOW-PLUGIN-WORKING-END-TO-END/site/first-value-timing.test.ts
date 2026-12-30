import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import cases from "./first-value-timing.json" with { type: "json" };
import { navigationToValueMsV1 } from "./first-value-timing.ts";

test("navigation to observed value agrees with independent SQLite arithmetic", () => {
  const db = new Database(":memory:");
  try {
    const oracle = db.query("select case when ?1 is null or ?2 is null or ?1 < 0 or ?2 < ?1 then null else ?2 - ?1 end as ms");
    for (const row of cases) {
      const independent = oracle.get(row.navigationStartMs, row.observedMs) as { ms: number | null };
      expect(independent.ms).toBe(row.expectedMs);
      expect(navigationToValueMsV1(row.navigationStartMs, row.observedMs)).toBe(independent.ms);
    }
    expect(navigationToValueMsV1(Number.NaN, 5)).toBeNull();
    expect(navigationToValueMsV1(0, Number.POSITIVE_INFINITY)).toBeNull();
  } finally { db.close(); }
});
