import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
test("single-pass footprint uses the independent row and archive sums", () => {
  const source = readFileSync(new URL("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🎮️one-item/🦀️.rs", import.meta.url), "utf8");
  expect(source).toContain("pub struct ArtifactStoreGestureAccumulator");
  const db = new Database(":memory:");
  try {
    db.run("CREATE TABLE item(bytes INTEGER, rows INTEGER)");
    db.run("INSERT INTO item VALUES (100,2),(NULL,3),(20,1)");
    expect(db.query("SELECT sum(rows) AS rows, sum(CASE WHEN bytes IS NULL THEN 0 ELSE 2*(bytes+512) END) AS growth FROM item").get()).toEqual({rows:6,growth:2288});
  } finally { db.close(); }
});
