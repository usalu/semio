import { test } from "node:test";
import assert from "node:assert/strict";
import { DatabaseSync } from "node:sqlite";
import { readFileSync } from "node:fs";
import { points, reconcile } from "./map-reopen-fixture.mjs";

test("multi-edit features survive as an exact multiset", () => {
  const fixture = JSON.parse(readFileSync(new URL("./map-reopen-fixture.json", import.meta.url), "utf8"));
  const baseline = points(fixture.pointsPerBatch, 0), batches = Array.from({ length: fixture.batches - 1 }, (_, index) => points(fixture.pointsPerBatch, index + 1));
  const rows = [...baseline, ...batches.flat()];
  const db = new DatabaseSync(":memory:");
  try {
    db.exec("CREATE TABLE expected (id TEXT, label TEXT, x REAL, y REAL); CREATE TABLE actual (id TEXT, label TEXT, x REAL, y REAL)");
    const insert = (table, feature) => db.prepare(`INSERT INTO ${table} VALUES (?, ?, ?, ?)`).run(feature.id, feature.properties.label, ...feature.geometry.coordinates);
    for (const feature of rows) insert("expected", feature);
    assert.equal(db.prepare("SELECT COUNT(*) AS n FROM expected").get().n, fixture.expectedCount);
    for (const row of fixture.cases) {
      const result = row.kind === "reordered" ? [...rows].reverse() : row.kind === "missing" ? rows.slice(1) : [...rows.slice(1), rows[1]];
      const verify = () => reconcile(baseline, batches, { type: "FeatureCollection", features: result });
      if (row.valid) verify(); else assert.throws(verify, row.name);
      db.exec("DELETE FROM actual");
      for (const feature of result) insert("actual", feature);
      const difference = db.prepare("SELECT COUNT(*) AS n FROM (SELECT id,label,x,y,SUM(delta) AS n FROM (SELECT *,1 AS delta FROM expected UNION ALL SELECT *,-1 AS delta FROM actual) GROUP BY id,label,x,y HAVING n <> 0)").get().n;
      assert.equal(difference === 0, row.valid, row.name);
    }
  } finally { db.close(); }
});
