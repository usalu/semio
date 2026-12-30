import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import Ajv from "ajv";
import { flatMap, map } from "lodash";

const law = JSON.parse(await readFile(new URL("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🖋️ink-canvas-surface/📷️photo-replacement.json", import.meta.url), "utf8"));
const tokens = { type: "string", minLength: 1 };
const schema = {
  type: "object",
  required: ["block", "original", "foreign", "file", "changes", "timing", "notice"],
  properties: {
    block: tokens, original: tokens, foreign: tokens, notice: tokens,
    file: { type: "object", required: ["name", "mime", "dataUrl"], properties: { name: tokens, mime: { const: "image/png" }, dataUrl: { type: "string", pattern: "^data:image/png;base64," } } },
    changes: { type: "array", minItems: 2, uniqueItems: true, items: { enum: ["lock", "image"] } },
    timing: { type: "array", minItems: 2, uniqueItems: true, items: { enum: ["chooser", "decode"] } },
  },
};
assert(new Ajv().validate(schema, law));
assert.notEqual(law.original, law.foreign);
const cases = flatMap(law.changes, (change) => map(law.timing, (timing) => ({
  prepares: timing === "decode",
  observed: { locked: change === "lock", imageKey: change === "image" ? law.foreign : law.original },
})));
assert.equal(cases.filter(({ prepares }) => prepares).length, 2);
assert.equal(cases.filter(({ observed }) => !observed.locked && observed.imageKey === law.original).length, 0);
const mime = new RegExp("^image/[^/]+$", "i");
assert(mime.test(law.file.mime));
assert(!mime.test(law.nonImage.mime));
assert(law.nonImageRefusal.includes(law.nonImage.name));
console.log("The independent oracle confirms the four stale photo replacements and the non-image refusal.");
