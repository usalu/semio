import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import fixture from "../../../../../../../✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🎛️change-object-value/🧪️tests/🔣️.json" with { type: "json" };
import schema from "../../../../../../../✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔣️.json" with { type: "json" };
import diffSchema from "../../../../../../../✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🔣️.json" with { type: "json" };
import { parseCurationDiff } from "../../../../../../../✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🟦️.ts";

test("sparse value set and reset use the same schema and independent database result", () => {
  const patchSchema = structuredClone(diffSchema.$defs.CurationObjectValuePatch);
  patchSchema.properties.value.anyOf[0] = schema.$defs.TypologyScalar as never;
  const ajv = new Ajv({ strict: false });
  const validate = ajv.compile(patchSchema);
  const db = new Database(":memory:");
  try {
    db.run("CREATE TABLE value(name TEXT PRIMARY KEY, payload TEXT NOT NULL)");
    for (const mutation of [fixture.set, fixture.reset]) {
      const value = "value" in mutation ? mutation.value : null;
      const patch = { name: mutation.name, value };
      expect(validate(patch)).toBe(true);
      const diff = { stockExtra: { modified: [{ id: fixture.objectId, patch: { valueChanges: [patch] } }] } };
      expect(parseCurationDiff(diff)).toEqual(diff);
      if (value) db.run("INSERT OR REPLACE INTO value VALUES (?, ?)", [mutation.name, JSON.stringify(value)]);
      else db.run("DELETE FROM value WHERE name = ?", [mutation.name]);
      expect(db.query("SELECT payload FROM value WHERE name = ?").get(mutation.name)).toEqual(value ? { payload: JSON.stringify(value) } : null);
    }
    expect(validate({ name: fixture.name })).toBe(false);
    const asDiff = (valueChanges: unknown[]) => ({ stockExtra: { modified: [{ id: fixture.objectId, patch: { valueChanges } }] } });
    expect(() => parseCurationDiff(asDiff([{ name: fixture.name, value: fixture.set.value }, { name: fixture.name, value: null }]))).toThrow();
    expect(() => parseCurationDiff(asDiff([{ name: fixture.name, value: { kind: "text", value: "" } }]))).toThrow();
    expect(() => parseCurationDiff(asDiff([{ name: "", value: null }]))).toThrow();
  } finally { db.close(); }
});
