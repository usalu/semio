import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import fixture from "../../../../../../../✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧱create-object/🧪️tests/🔣️ordered.json" with { type: "json" };

test("ordered stock replacement and insertion retain the curated position", () => {
  const aggregate = readFileSync(new URL("../../../../../../../✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🔣️.json", import.meta.url), "utf8");
  expect(aggregate).toContain("/create-object/schema.json");
  expect(aggregate).toContain("/delete-object/schema.json");
  const db = new Database(":memory:");
  try {
    db.run("CREATE TABLE stock(id TEXT PRIMARY KEY, position INTEGER NOT NULL)");
    db.run("CREATE TABLE curated(id TEXT PRIMARY KEY, count INTEGER NOT NULL, position INTEGER NOT NULL)");
    fixture.before.forEach((id, i) => db.run("INSERT INTO stock VALUES (?, ?)", [id, i]));
    db.run("INSERT INTO curated VALUES (?, ?, ?)", [fixture.curated.objectId, fixture.curated.count, fixture.curated.index]);
    const position = (db.query("SELECT position FROM stock WHERE id = ?").get(fixture.remove) as { position: number }).position;
    db.run("DELETE FROM stock WHERE id = ?", [fixture.remove]);
    db.run("INSERT INTO stock VALUES (?, ?)", [fixture.replacement, position]);
    db.run("UPDATE curated SET id = ? WHERE id = ?", [fixture.replacement, fixture.remove]);
    db.run("INSERT INTO stock VALUES (?, ?)", [fixture.newRow, fixture.before.length]);
    expect(db.query("SELECT id FROM stock ORDER BY position").all().map((row: any) => row.id)).toEqual(["alpha", fixture.replacement, "gamma", fixture.newRow]);
    expect(db.query("SELECT * FROM curated").get()).toEqual({ id: fixture.replacement, count: fixture.curated.count, position: fixture.curated.index });
  } finally { db.close(); }
});
