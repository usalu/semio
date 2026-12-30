import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
const cases = readFileSync(new URL("../../../../../../../✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📦append-content/🔺️diff/🧫️.csv", import.meta.url), "utf8").trim().split("\n");
test("append prefix fixture matches an independent SQL sum", () => {
  const db = new Database(":memory:");
  try {
    db.run("CREATE TABLE leaves (bytes INTEGER NOT NULL)");
    const add = db.prepare("INSERT INTO leaves VALUES (?)");
    const sum = db.prepare("SELECT COALESCE(SUM(CASE WHEN bytes <= 4096 THEN bytes ELSE 0 END), 0) AS bytes FROM leaves");
    for (const row of cases) {
      const [limit, added, leaves, expected] = row.split(",");
      db.run("DELETE FROM leaves");
      for (const n of leaves!.split("|")) add.run(Number(n));
      const result = sum.get() as { bytes: number };
      expect(result.bytes + Number(added) <= Number(limit)).toBe(expected === "true");
    }
  } finally { db.close(); }
});
