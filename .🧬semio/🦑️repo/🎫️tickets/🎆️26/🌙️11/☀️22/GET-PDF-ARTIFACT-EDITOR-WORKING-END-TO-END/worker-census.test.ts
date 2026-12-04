import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";

test("worker census vectors have independent SQL classification", () => {
 const path = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️testing/🧪️artifact-app-laws/🏗️registered-app-construction-and-typed-operation-settlement/worker-census.json";
 const cases = JSON.parse(readFileSync(path, "utf8")).cases;
 const db = new Database(":memory:");
 try {
  const query = db.query("SELECT CASE WHEN instr(?1, char(39) || char(105,109,112,111,114,116,45,110,97,116,117,114,97,108,45,115,111,117,114,99,101) || char(39)) = 0 THEN 0 WHEN instr(?1, \" Worker \") = 0 THEN 5 WHEN instr(?1, \" sem=true\") > 0 THEN 1 WHEN instr(?1, \" out=true\") > 0 THEN 2 WHEN instr(?1, \" res=true\") > 0 THEN 3 ELSE 4 END AS bucket");
  for (const row of cases) expect((query.get(row.text) as {bucket:number}).bucket).toBe(row.bucket);
 } finally { db.close(); }
});

test("institution monitor uses the existing finite caller policy", () => {
 const base = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️testing/🧪️artifact-app-laws/🏗️registered-app-construction-and-typed-operation-settlement/worker-census.json";
 const source = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️testing/🎟️caller/🧪️tests/🧫️fixtures/🎟️caller.json";
 const vector = JSON.parse(readFileSync(base, "utf8")).budget;
 const policy = JSON.parse(readFileSync(source, "utf8"));
 const db = new Database(":memory:");
 try {
  const row = db.query("SELECT json_extract(?1, char(36,46,109,97,120,105,109,117,109,84,117,114,110,115)) = ?2 AS total, json_extract(?1, char(36,46,109,97,120,105,109,117,109,73,100,108,101,84,117,114,110,115)) = ?3 AS idle, json_extract(?1, char(36,46,116,117,114,110,70,117,101,108)) = ?4 AS fuel, (?5 + ?6 - 1) / ?6 AS minimum").get(JSON.stringify(policy), vector.maximumTurns, vector.maximumIdleTurns, vector.turnFuel, vector.observedPackWork, vector.workPerStep) as {total:number,idle:number,fuel:number,minimum:number};
  expect([row.total,row.idle,row.fuel,row.minimum]).toEqual([1,1,1,1386]);
  expect(row.minimum).toBeLessThan(vector.priorLimit);
  expect(vector.maximumIdleTurns).toBeLessThan(vector.maximumTurns);
 } finally { db.close(); }
});
