import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import { csvParseRows } from "d3-dsv";
import spec from "./large-checks.json" with { type: "json" };
import { largeChecksCsv } from "./large-checks-fixture.ts";

test("large import has unique requirements and an independently counted orphan for each", () => {
  const csv = largeChecksCsv();
  expect(Buffer.byteLength(csv)).toBeLessThan(spec.rawBytesMaximum);
  const [header, ...rows] = csvParseRows(csv);
  expect(header).toEqual(["register", "id", "name"]);
  const db = new Database(":memory:");
  try {
    db.run("CREATE TABLE requirements (register TEXT NOT NULL, id TEXT PRIMARY KEY, name TEXT NOT NULL, element_ids TEXT NOT NULL DEFAULT '[]', function_ids TEXT NOT NULL DEFAULT '[]')");
    const insert = db.prepare("INSERT INTO requirements(register,id,name) VALUES (?1,?2,?3)");
    db.transaction(() => { for (const row of rows) insert.run(...row); })();
    const result = db.query("SELECT count(*) AS total, count(DISTINCT id) AS unique_ids, sum(CASE WHEN element_ids = '[]' AND function_ids = '[]' THEN 1 ELSE 0 END) AS orphans FROM requirements WHERE register = 'requirements' AND id LIKE ?1 AND name <> ''").get(`${spec.idPrefix}%`) as { total: number; unique_ids: number; orphans: number };
    expect(result).toEqual({ total: spec.requirementCount, unique_ids: spec.requirementCount, orphans: spec.requirementCount });
    expect(result.orphans + spec.baselineFindings).toBe(2001);
  } finally { db.close(); }
});
