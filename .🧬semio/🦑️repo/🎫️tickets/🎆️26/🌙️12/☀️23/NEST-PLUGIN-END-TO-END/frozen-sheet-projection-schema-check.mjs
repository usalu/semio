import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { join, resolve } from "node:path";

const { default: Ajv } = createRequire(resolve("package.json"))("ajv");
const ajv = new Ajv({ strict: false, validateFormats: false, allErrors: true });
const folder = join("✏️s/🔌️plugins/🪺️nest/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/", "✏️editor/🫧️transient");
const read = (file) => JSON.parse(readFileSync(join(folder, file), "utf8"));
const state = ajv.compile(read("🧬️schema/🔣️.json"));
const set = ajv.compile(read("🧬️schema/🧬️mutations/🆕️set-projection/🧬️schema/🔣️.json"));
const fixture = read("🧪️tests/🧫️fixtures/🔣️.json");
for (const group of Object.values(fixture)) {
  if (!Array.isArray(group)) continue;
  for (const row of group) {
    for (const value of [row.before, row.after].filter(Boolean)) {
      assert.equal(state(value), true, JSON.stringify(state.errors));
      assert.equal(value.projectionOffsets.length, value.projectionCopy.length * 2);
    }
    const projection = row.mutation?.SetProjection;
    if (!projection) continue;
    assert.equal(set(projection), true, JSON.stringify(set.errors));
    const { projectionOffsets, ...missing } = projection;
    assert.equal(set(missing), false);
    assert.equal(set({ ...projection, projectionOffsets: ["0"] }), false);
  }
}
console.log("Passed Ajv held-projection transient and command fixture validation.");
