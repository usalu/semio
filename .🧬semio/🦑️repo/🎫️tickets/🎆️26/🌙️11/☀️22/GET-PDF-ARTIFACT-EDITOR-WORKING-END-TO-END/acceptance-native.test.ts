import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import { nativeGatePassed, nativeTestPassed } from "./acceptance-native.mjs";

test("native gate verdicts match independent SQLite rows", () => {
 const fixture = JSON.parse(readFileSync(new URL("./acceptance-native-cases.json", import.meta.url), "utf8"));
 const db = new Database(":memory:");
 try {
  const oracle = db.query(`WITH lines AS (SELECT CAST(key AS INTEGER) AS n, value AS line FROM json_each(?1)), names AS (SELECT ?2 AS name UNION ALL SELECT \"group::\" || ?2), starts AS (SELECT l.n FROM lines l JOIN names ON l.line = \"test \" || name || \" ... \" OR EXISTS (SELECT 1 FROM json_each(?3) notice WHERE l.line = \"test \" || name || \" ... \" || notice.value)) SELECT EXISTS(SELECT 1 FROM lines l JOIN names ON l.line = \"test \" || name || \" ... ok\" UNION ALL SELECT 1 FROM starts s JOIN lines e ON e.n > s.n AND e.line = \"ok\" WHERE NOT EXISTS (SELECT 1 FROM lines m WHERE m.n > s.n AND m.n < e.n AND m.line NOT IN (SELECT value FROM json_each(?3)))) AS passed`);
  for (const row of fixture.cases) {
   const actual = Boolean((oracle.get(JSON.stringify(row.log.split("\n")), row.test, JSON.stringify(fixture.notices)) as { passed: number }).passed);
   expect(actual).toBe(row.pass);
   expect(nativeTestPassed(row.log, row.test)).toBe(actual);
  }
 } finally { db.close(); }
});

test("gate selection does not borrow a passing result from another workspace", () => {
 const logs = { pdf: "test alpha ... ok\n", contract: "test alpha ... FAILED\n" };
 expect(nativeGatePassed(logs, "pdf", "alpha")).toBe(true);
 expect(nativeGatePassed(logs, "contract", "alpha")).toBe(false);
});
