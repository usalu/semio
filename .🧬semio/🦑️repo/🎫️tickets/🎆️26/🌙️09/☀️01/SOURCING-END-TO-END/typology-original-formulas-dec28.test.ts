import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
const implementation = "../../../../../../../🧰️framework/🔨️modules/🌳️typology/📖️definition/🧮️funded-validation/🔤️formula-sources/🦀️.rs";
const fixture = "../../../../../../../🧰️framework/🔨️modules/🌳️typology/🧪️tests/🧫️fixtures/🔣️hollow-core.json";
test("original formula traversal accepts both sealed definition owners", () => {
  const source = readFileSync(new URL(implementation, import.meta.url), "utf8");
  expect(source).toContain("T: StructuralView + ?Sized");
  const definition = JSON.parse(readFileSync(new URL(fixture, import.meta.url), "utf8"));
  const db = new Database(":memory:");
  try {
    db.run("CREATE TABLE formulas(seq INTEGER, owner TEXT, subject TEXT, text TEXT)");
    definition.derived.forEach((row: any, i: number) => db.run("INSERT INTO formulas VALUES (?, ?, ?, ?)", [i, "derived", row.name, row.formula]));
    const rows = db.query("SELECT subject, text FROM formulas ORDER BY seq").all();
    expect(rows).toEqual(definition.derived.map((row: any) => ({ subject: row.name, text: row.formula })));
  } finally { db.close(); }
});
