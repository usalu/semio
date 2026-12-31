import { Database } from "bun:sqlite";
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";

test("SQLite independently checks the page failure receipt vectors", () => {
  const db = new Database(":memory:");
  const query = db.query("SELECT CASE WHEN ?1 > 0 OR ?2 > 0 THEN 1 ELSE 0 END AS items");
  const fixture = readFileSync(new URL("../🧫️fixtures/🧾️receipt/🔣️.tsv", import.meta.url), "utf8");
  for (const row of fixture.trim().split("\n").filter((line) => !line.startsWith("#"))) {
    const [copied, allocated, items] = row.split("\t").map(Number);
    expect(query.get(copied, allocated)).toEqual({ items });
  }
  db.close();
});
