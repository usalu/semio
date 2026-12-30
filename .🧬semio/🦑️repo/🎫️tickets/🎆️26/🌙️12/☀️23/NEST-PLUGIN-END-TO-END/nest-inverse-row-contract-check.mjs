import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { join, resolve } from "node:path";

const { default: Ajv } = createRequire(resolve("package.json"))("ajv");
const valid = new Ajv().compile({
  type: "object",
  properties: { fixed: { const: 1 } },
  required: ["fixed"],
  additionalProperties: false,
});
const workspace = process.argv[2] || ".";
const artifacts = join(workspace, "✏️s/🔌️plugins/🪺️nest/🗿️artifacts");
const path = (dimension, kind) => join(artifacts, dimension, "🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations", kind, "🧬️schema/🔣️.json");
for (const [dimension, kinds] of [
  ["◻️2d", ["🧩️create-part", "🗑️delete-part", "🟫️create-stock", "🧨️delete-stock"]],
  ["🧊️3d", ["🧩️create-part", "🗑️delete-part", "📦️create-container", "🧹️delete-container"]],
]) {
  for (const kind of kinds) {
    const schema = JSON.parse(readFileSync(path(dimension, kind), "utf8"));
    const inverse = schema["x-semio-inverse-rows"];
    assert.ok(valid(inverse), `${dimension} ${kind}: ${JSON.stringify(valid.errors)}`);
  }
}
console.log("Eight inventory schema leaves declare one fixed inverse row.");
