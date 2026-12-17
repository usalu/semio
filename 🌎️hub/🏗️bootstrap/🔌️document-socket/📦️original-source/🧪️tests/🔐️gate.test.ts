import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import cases from "./🔣️wire-refusal.json";
import gates from "./🔐️gate.json";

test("the original read boundary remains a refusal regardless of gate outcome", () => {
  const db = new Database(":memory:");
  try {
    const classify = db.query("SELECT CASE WHEN ? = 'OriginalOpen' THEN 'Unavailable' ELSE 'InvalidRequest' END AS code");
    for (const row of gates) {
      const request = cases.cases[row.case]!.client;
      const result = classify.get(Object.keys(request)[0]) as { code: string };
      expect(result.code, row.gate).toBe(row.code);
    }
  } finally { db.close(); }
});
