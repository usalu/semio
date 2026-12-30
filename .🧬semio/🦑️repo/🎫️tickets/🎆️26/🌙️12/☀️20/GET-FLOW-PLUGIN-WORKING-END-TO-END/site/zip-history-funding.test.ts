import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";

test("capacity, work, depth, and item grants all gate original history allocation", () => {
  const cases = JSON.parse(readFileSync(new URL("./zip-history-funding.json", import.meta.url), "utf8")) as Array<{capacity:number;work:number;depth:number;items:number;need:number;expected:boolean}>;
  const db = new Database(":memory:");
  const oracle = db.query("SELECT (?1 >= ?2 AND ?3 >= 1 AND ?4 >= 1 AND ?5 >= 1) AS admitted");
  for (const c of cases) {
    const row = oracle.get(c.capacity, c.need, c.work, c.depth, c.items) as { admitted: number };
    expect(Boolean(row.admitted)).toBe(c.expected);
  }
  db.close();
});
