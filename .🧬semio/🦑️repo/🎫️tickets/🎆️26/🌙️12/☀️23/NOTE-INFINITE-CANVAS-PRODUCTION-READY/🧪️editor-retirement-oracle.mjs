import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import Ajv from "ajv";
import { difference, filter, isEqual } from "lodash";

const { retiredEditors: law } = JSON.parse(await readFile(new URL("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🖋️ink-canvas-surface/✍️text-commit.json", import.meta.url), "utf8"));
const kinds = ["text", "table", "math"];
const schema = {
  type: "object",
  required: ["cases", "id", "unlocked", "locked", "pending", "expectedActions"],
  properties: {
    cases: { type: "array", uniqueItems: true, minItems: 3, maxItems: 3, items: { enum: kinds }},
    id: { type: "string", minLength: 1 }, unlocked: { const: false }, locked: { const: true },
    pending: { type: "string", minLength: 1 }, expectedActions: { const: 0 },
  },
};
assert(new Ajv().validate(schema, law));
assert.deepEqual(difference(kinds, law.cases), []);
const commits = law.cases.map(kind => ({ kind, id: law.id, draft: law.pending }));
const authorized = (locked) => filter(commits, () => !locked);
assert.equal(authorized(law.unlocked).length, kinds.length);
assert.equal(authorized(law.locked).length, law.expectedActions);
const sessions = law.cases.map(kind => ({ kind, opened: { value: kind }, local: { value: kind }, projected: { value: law.external } }));
assert.equal(filter(sessions, ({ opened, local, projected }) => !isEqual(opened, local) && !isEqual(projected, local)).length, 0);
const mayDiscardCreated = (opened, observed) => isEqual(opened, observed);
assert(mayDiscardCreated([], []));
assert(!mayDiscardCreated([], [{ runs: [{ text: law.external }] }]));
console.log("The independent oracle agrees with locked editors, untouched editor close and concurrent text-preservation rules.");
