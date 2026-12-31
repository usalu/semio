import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
const { Validator } = createRequire(process.cwd() + "/package.json")("jsonschema");
const base = "✏️s/🔌️plugins/🧱️block/🗿️artifacts/";
const fixture = JSON.parse(readFileSync(new URL("./🧫️obj-marker.json", import.meta.url)));
const schema = { type: "object", required: ["command", "id", "kind", "presentation", "required"], additionalProperties: false, properties: { command: { const: "importMesh" }, id: { const: "fileObjSetAsGlb" }, kind: { const: "boolean" }, presentation: { const: "hidden" }, required: { const: false } } };
assert.ok(new Validator().validate(fixture, schema).valid);
for (const [dimension, file, fn] of [["🧊️3d", "📋️manifest/🦀️.rs", "block3d_mesh_args"], ["🖐️5d", "🦀️.rs", "block5d_mesh_args"]]) {
  const source = readFileSync(base + dimension + "/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/" + file, "utf8");
  assert.ok(source.includes(`.command_args("${fixture.command}", ${fn}())`));
  const declaration = source.split("\n").find(line => line.includes(`ActionArgDef::toggle("${fixture.id}"`));
  assert.ok(declaration?.includes(".hidden()"));
}
console.log("OBJ marker source declarations match the neutral hidden-boolean fixture");
