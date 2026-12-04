import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { gradeExampleRoster, loadGeneration3dCatalogue } from "./🐍️example-fixtures.mjs";
import { loadExampleOracles } from "./🐍️example-oracle.mjs";
import law from "./example-roster-cases.json" with { type: "json" };

test("the descriptor and native geometry fixtures cover the same authored IDs", () => {
  const catalogue = loadGeneration3dCatalogue();
  expect(catalogue.length > 0).toBe(true);
  expect(catalogue.map(row => row.id).sort()).toEqual(Object.keys(loadExampleOracles()).sort());
  expect(new Set(catalogue.map(row => row.label)).size).toBe(catalogue.length);
});

test("example acceptance checks every authored option exactly once", () => {
  const db = new Database(":memory:");
  try {
    db.exec("CREATE TABLE authored(label TEXT PRIMARY KEY); CREATE TABLE listed(label TEXT)");
    for (const label of law.authored) db.run("INSERT INTO authored VALUES (?)", [label]);
    for (const row of law.cases) {
      db.run("DELETE FROM listed");
      for (const label of row.listed) db.run("INSERT INTO listed VALUES (?)", [label]);
      const oracle = db.query(`SELECT NOT EXISTS(SELECT label FROM authored EXCEPT SELECT label FROM listed)
        AND NOT EXISTS(SELECT label FROM listed EXCEPT SELECT label FROM authored)
        AND NOT EXISTS(SELECT label FROM listed GROUP BY label HAVING COUNT(*) > 1) AS ok`).get();
      expect(Boolean(oracle.ok), row.name).toBe(row.ok);
      expect(gradeExampleRoster(law.authored, row.listed).ok, row.name).toBe(row.ok);
    }
  } finally { db.close(); }
});
