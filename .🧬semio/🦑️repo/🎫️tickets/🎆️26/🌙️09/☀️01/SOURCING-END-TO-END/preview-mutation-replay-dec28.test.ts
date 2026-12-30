import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import artifactSchema from "../../../../../../../✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔣️.json" with { type: "json" };
import diffSchema from "../../../../../../../✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🔣️.json" with { type: "json" };
import { readFileSync } from "node:fs";
import { parseCurationDiff } from "../../../../../../../✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🟦️.ts";
import fixture from "../../../../../../../✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📸create-image/🧪️tests/🔣️preview.json" with { type: "json" };

test("preview mutations publish replayable create and inverse operations", () => {
  const schema = JSON.parse(readFileSync(new URL("../../../../../../../✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🔣️.json", import.meta.url), "utf8"));
  for (const id of ["create-image", "delete-image", "create-representation", "delete-representation", "activate-representation"]) expect(schema.oneOf.some((x: any) => x.$ref.endsWith("/" + id + "/schema.json"))).toBe(true);
  const diff = { stockExtra: { modified: [{ id: fixture.objectId, patch: { images: { inserted: [{ index: 0, row: fixture.image }] }, representations: { inserted: [{ index: 1, row: fixture.representation }] }, activeRepresentationId: fixture.representation.id } }] } };
  expect(parseCurationDiff(diff)).toEqual(diff);
  const patchSchema = { $defs: diffSchema.$defs, $ref: "#/$defs/CurationObjectKindExtraPatchEntry" };
  const ajv = new Ajv({ strict: false });
  ajv.addSchema({ $id: artifactSchema.$id, $defs: artifactSchema.$defs });
  expect(ajv.compile(patchSchema)(diff.stockExtra.modified[0].patch)).toBe(true);
  for (const [file, value] of [["📸create-image", { mutation: "createImage", objectId: fixture.objectId, image: fixture.image }], ["🧊create-representation", { mutation: "createRepresentation", objectId: fixture.objectId, representation: fixture.representation }]] as const) {
    const leaf = JSON.parse(readFileSync(new URL("../../../../../../../✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/" + file + "/🧬️schema/🔣️.json", import.meta.url), "utf8"));
    expect(ajv.compile(leaf)(value)).toBe(true);
  }
  expect(() => parseCurationDiff({ stockExtra: { modified: [{ id: fixture.objectId, patch: { images: { inserted: [{ index: -1, row: fixture.image }] } } }] } })).toThrow();
  const db = new Database(":memory:");
  try {
    db.run("CREATE TABLE preview(kind TEXT, id TEXT, active INTEGER, payload TEXT, PRIMARY KEY(kind,id))");
    db.run("INSERT INTO preview VALUES (?, ?, ?, ?)", ["representation", fixture.activeBefore, 1, "{}"]);
    db.run("INSERT INTO preview VALUES (?, ?, ?, ?)", ["image", fixture.image.id, 0, JSON.stringify(fixture.image)]);
    db.run("INSERT INTO preview VALUES (?, ?, ?, ?)", ["representation", fixture.representation.id, 0, JSON.stringify(fixture.representation)]);
    db.run("UPDATE preview SET active = (id = ?) WHERE kind = ?", [fixture.representation.id, "representation"]);
    expect(db.query("SELECT id FROM preview WHERE active = 1").get()).toEqual({id: fixture.representation.id});
    db.run("UPDATE preview SET active = (id = ?) WHERE kind = ?", [fixture.activeBefore, "representation"]);
    db.run("DELETE FROM preview WHERE id IN (?, ?)", [fixture.image.id, fixture.representation.id]);
    expect(db.query("SELECT id FROM preview").all()).toEqual([{id: fixture.activeBefore}]);
  } finally { db.close(); }
});
