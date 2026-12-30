import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";

const cases = JSON.parse(readFileSync(new URL("./projection-ordinal-work.json", import.meta.url), "utf8")) as Array<{index:number;expectedVisits:number}>;

test("nth traversal work depends on ordinal; a constant quote cannot cover arbitrary set members", () => {
  const db = new Database(":memory:");
  const count = db.query("WITH RECURSIVE seq(n) AS (SELECT 0 UNION ALL SELECT n+1 FROM seq WHERE n < ?1) SELECT count(*) AS visits FROM seq");
  for (const c of cases) {
    let visits = 0;
    for (let i = 0; i <= c.index; i++) visits++;
    const independent = count.get(c.index) as { visits: number };
    expect(independent.visits).toBe(c.expectedVisits);
    expect(visits).toBe(independent.visits);
  }
  expect(cases.at(-1)!.expectedVisits).toBeGreaterThan(cases[0]!.expectedVisits);
  db.close();
});
