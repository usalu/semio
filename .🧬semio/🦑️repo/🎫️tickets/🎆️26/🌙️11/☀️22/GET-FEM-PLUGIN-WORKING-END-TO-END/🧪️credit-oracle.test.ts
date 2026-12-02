import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";

const path = "✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🧵️session/🧪️tests/🧫️fixtures/🔣️.json";
const law = JSON.parse(readFileSync(path, "utf8")).shellCredit;

test("SQLite independently sums the portable shell credit fixture", () => {
  const db = new Database(":memory:");
  try {
    const row = db.query<{ total: number }, [number, number]>("WITH RECURSIVE shells(n) AS (SELECT 1 UNION ALL SELECT n + 1 FROM shells WHERE n < ?) SELECT SUM(?) AS total FROM shells").get(law.slots, law.shellBytes);
    expect(row?.total).toBe(law.totalBytes);
    expect(row!.total).toBeGreaterThan(0xffffffff);
  } finally { db.close(); }
});
