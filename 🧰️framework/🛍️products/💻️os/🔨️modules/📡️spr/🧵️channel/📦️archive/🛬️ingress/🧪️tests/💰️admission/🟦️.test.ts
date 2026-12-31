import { Database } from "bun:sqlite";
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";

test("archive admission vectors agree with SQLite arithmetic", () => {
  const db = new Database(":memory:");
  const query = db.query(`SELECT CASE
    WHEN ?5 = 0 OR ?6 < ?5 THEN 'invalid'
    WHEN ?5 > ?1 THEN 'wire-limit'
    WHEN ?6 > ?2 THEN 'pool-limit'
    WHEN ?3 + ?6 > ?4 THEN 'memory-limit'
    ELSE 'admitted' END AS result`);
  const fixture = readFileSync(new URL("../🧫️fixtures/💰️admission/🔣️.tsv", import.meta.url), "utf8");
  for (const row of fixture.trim().split("\n").filter((line) => !line.startsWith("#"))) {
    const values = row.split("\t");
    expect(query.get(...values.slice(0, 6).map(Number))).toEqual({ result: values[6] });
  }
  db.close();
});
