import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import { nativeGatePassed, nativeTestPassed } from "./acceptance-native.mjs";

test("native gate verdicts match independent SQLite rows", () => {
 const cases = JSON.parse(readFileSync(new URL("./acceptance-native-cases.json", import.meta.url), "utf8")).cases;
 const db = new Database(":memory:");
 try {
  const oracle = db.query("SELECT EXISTS(SELECT 1 FROM json_each(?) WHERE value = ? OR value LIKE ?) AS passed");
  for (const row of cases) {
   const names = row.log.split("\n").filter((line: string) => /^test .+ \.\.\. ok\s*$/u.test(line)).map((line: string) => line.replace(/^test /u, "").replace(/ \.\.\. ok\s*$/u, ""));
   const actual = Boolean((oracle.get(JSON.stringify(names), row.test, "%::" + row.test) as { passed: number }).passed);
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
