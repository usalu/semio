import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv2020 from "ajv/dist/2020.js";
import fixture from "./🔣️.json" with { type: "json" };
import schema from "./🔣️.schema.json" with { type: "json" };

test("a captured reader retains its original node across later pruning", () => {
  expect(new Ajv2020({ strict: false }).validate(schema, fixture)).toBe(true);
  for (const row of fixture.cases) {
    const db = new Database(":memory:");
    db.exec("CREATE TABLE original (node TEXT PRIMARY KEY, visible INTEGER); CREATE TABLE captured (node TEXT PRIMARY KEY)");
    if (row.presentAtStart) db.exec("INSERT INTO original VALUES ('child', 1); INSERT INTO captured SELECT node FROM original WHERE visible = 1");
    if (row.pruned) db.exec("UPDATE original SET visible = 0");
    if (row.cancelled) db.exec("DELETE FROM captured");
    expect(Boolean(db.query("SELECT node FROM captured WHERE node = 'child'").get())).toBe(row.oldReader);
    expect(Boolean(db.query("SELECT node FROM original WHERE node = 'child' AND visible = 1").get())).toBe(row.newReader);
    db.close();
  }
});
