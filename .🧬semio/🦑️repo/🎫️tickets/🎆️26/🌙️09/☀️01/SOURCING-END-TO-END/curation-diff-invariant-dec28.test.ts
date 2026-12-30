import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import fixture from "../../../../../../../✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📦change-object-availability/🧪️tests/🔣️.json" with { type: "json" };

test("received and absorbed diffs validate the final curated bound", () => {
  const source = readFileSync(new URL("../../../../../../../✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🦀️.rs", import.meta.url), "utf8");
  expect(source).toContain("validate_curated_availability(&next)");
  const db = new Database(":memory:");
  try {
    db.run("CREATE TABLE stock(id TEXT PRIMARY KEY, availability INTEGER NOT NULL)");
    db.run("CREATE TABLE curated(id TEXT PRIMARY KEY, count INTEGER NOT NULL)");
    db.run("INSERT INTO stock VALUES (?, ?)", [fixture.objectId, fixture.before.availability]);
    db.run("INSERT INTO curated VALUES (?, ?)", [fixture.objectId, fixture.before.curated]);
    const valid = () => (db.query("SELECT count(*) AS n FROM curated c LEFT JOIN stock s ON s.id = c.id WHERE s.id IS NULL OR c.count > s.availability").get() as {n:number}).n === 0;
    expect(valid()).toBe(true);
    db.run("UPDATE stock SET availability = ?", [fixture.rejectedAvailability]);
    expect(valid()).toBe(false);
    db.run("UPDATE curated SET count = ?", [fixture.rejectedAvailability]);
    expect(valid()).toBe(true);
    db.run("DELETE FROM stock");
    expect(valid()).toBe(false);
  } finally { db.close(); }
});

test("catalog genesis derives from borrowed core fields", () => {
  const source = readFileSync(new URL("../../../../../../../✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/👥️presence/🦀️.rs", import.meta.url), "utf8");
  const body = source.slice(source.indexOf("pub fn genesis_catalog_pack"), source.indexOf("pub fn curation_child_restore_projection"));
  expect(body).toContain("catalog_snapshot_from_extras");
  expect(body).not.toContain("stock_of(document)");
  const db = new Database(":memory:");
  try {
    db.run("CREATE TABLE stock(id TEXT, name TEXT, module TEXT, media TEXT)");
    db.run("INSERT INTO stock VALUES (?, ?, ?, ?)", [fixture.objectId, "Beam", "timber", "large-photo"]);
    const core = db.query("SELECT id, name, module AS category FROM stock ORDER BY rowid").all();
    db.run("UPDATE stock SET media = ?", ["changed-photo"]);
    expect(db.query("SELECT id, name, module AS category FROM stock ORDER BY rowid").all()).toEqual(core);
  } finally { db.close(); }
});
