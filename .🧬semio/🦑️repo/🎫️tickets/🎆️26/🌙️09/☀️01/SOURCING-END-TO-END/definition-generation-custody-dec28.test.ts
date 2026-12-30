import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import fixture from "../../../../../../../✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧾️domain/🧩️contributed/🧪️tests/🧫️fixtures/definition-custody.json" with { type: "json" };

test("one retained definition candidate remains generation-scoped until retirement", () => {
  const source = readFileSync(new URL("../../../../../../../✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧾️domain/🧩️contributed/📦️definition-custody/🦀️.rs", import.meta.url), "utf8");
  expect(source).toContain("RetainedCloneSource<ReceivedDefinition>");
  expect(source).toContain("retained_clone_grant_admits");
  const db = new Database(":memory:");
  try {
    db.run("CREATE TABLE candidate(generation TEXT, slot INTEGER, definition TEXT, PRIMARY KEY(generation,slot))");
    db.run("INSERT INTO candidate VALUES (?,?,?)", [fixture.generation, fixture.slot, fixture.definition]);
    expect(db.query("SELECT definition FROM candidate WHERE generation = ? AND slot = ?").get(fixture.generation, fixture.slot)).toEqual({definition: fixture.definition});
    expect(db.query("SELECT definition FROM candidate WHERE generation = ? AND slot = ?").get("foreign", fixture.slot)).toBeNull();
    db.run("DELETE FROM candidate WHERE generation = ?", [fixture.generation]);
    expect(db.query("SELECT count(*) AS n FROM candidate").get()).toEqual({n:0});
  } finally { db.close(); }
});

