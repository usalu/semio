import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import fixture from "../../../../../../../✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📦change-object-availability/🧪️tests/🔣️.json" with { type: "json" };
import { parseCurationDiff } from "../../../../../../../✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🟦️.ts";

test("availability patches parse and preserve the curated bound in ordered replay", () => {
  const patch = (availability: number) => ({ stockExtra: { modified: [{ id: fixture.objectId, patch: { availability } }] } });
  expect(parseCurationDiff(patch(fixture.after.availability))).toEqual(patch(fixture.after.availability));
  expect(() => parseCurationDiff(patch(-1))).toThrow();
  const db = new Database(":memory:");
  try {
    db.run("CREATE TABLE stock(availability INTEGER, curated INTEGER, CHECK(curated <= availability))");
    db.run("INSERT INTO stock VALUES (?, ?)", [fixture.before.availability, fixture.before.curated]);
    expect(() => db.run("UPDATE stock SET availability = ?", [fixture.rejectedAvailability])).toThrow();
    db.run("UPDATE stock SET curated = ?", [fixture.after.curated]);
    db.run("UPDATE stock SET availability = ?", [fixture.after.availability]);
    expect(db.query("SELECT * FROM stock").get()).toEqual(fixture.after);
    db.run("UPDATE stock SET availability = ?", [fixture.before.availability]);
    db.run("UPDATE stock SET curated = ?", [fixture.before.curated]);
    expect(db.query("SELECT * FROM stock").get()).toEqual(fixture.before);
  } finally { db.close(); }
});
