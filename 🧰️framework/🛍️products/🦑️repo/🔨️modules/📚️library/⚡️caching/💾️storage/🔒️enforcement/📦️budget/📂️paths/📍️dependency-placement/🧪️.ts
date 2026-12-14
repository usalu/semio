import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { resolve } from "node:path";
import cases from "./🔣️.json";
import { repositoryDependencyPlacementDecisionV1 } from "./🟦️.ts";

test("dependency placement preserves active image and independently proven volume", () => {
 const db = new Database(":memory:");
 try { for (const row of cases.cases) {
  const oracle = db.query("select case when ? is null then default when ? = 0 and ? = 0 and ? = 1 and ? = 0 then alternate else refuse end as choice").get(row.alternate, Number(row.defaultBorn), row.activeOwners, Number(row.alternateProvisioned), Number(row.sameVolume)) as { choice: string };
  expect(repositoryDependencyPlacementDecisionV1({ ...row, alternate: row.alternate === null ? null : resolve("other", "deps") })).toBe(row.choice);
  expect(oracle.choice).toBe(row.choice);
 } } finally { db.close(); }
});
