/** 🧪️ Checks the authored terrain format aggregate's neutral wiring contract. */
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";

const root = "✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🏔️gisterrain";
const aggregate = path.join(root, "🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/🧩️deserializers");
const expected = [["gltf", "🧊️gltf/🔖️2.0"], ["obj", "🗿️obj/🔖️3.0"], ["stl", "🔺️stl/🔖️ascii"], ["ply", "🧱️ply/🔖️1.0"], ["las", "☁️las/🔖️1.0"], ["dwg", "🖊️dwg/🔖️ac1024"], ["dxf", "📐️dxf/🔖️r12"]];
const source = fs.readFileSync(path.join(aggregate, "🦀️.rs"), "utf8");
const manifest = fs.readFileSync(path.join(aggregate, "📦️packages/🦀️rust/Cargo.toml"), "utf8");
assert.match(manifest, /name = "semio-s-artifact-gis-gisterrain-import-formats"/);
assert.match(manifest, /semio-s-artifact-gis-gisterrain-inferences/);
for (const [name, directory] of expected) {
  const leaf = `🗿️artifacts/${directory}/✳️any/🦀️.rs`;
  assert.ok(source.includes(leaf));
  assert.ok(source.includes(`format!(${name},`));
  const body = fs.readFileSync(path.join(aggregate, leaf), "utf8");
  assert.ok(body.includes(`import_snapshot("${name}"`));
}
const panels = path.join(root, "🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels");
const presentation = fs.readFileSync(path.join(panels, "🦀️.rs"), "utf8");
const panelManifest = fs.readFileSync(path.join(panels, "📦️packages/🦀️rust/Cargo.toml"), "utf8");
assert.match(panelManifest, /name = "semio-s-artifact-gis-gisterrain-editor-presentation"/);
assert.ok(presentation.includes('"gis3d-play"'));
for (const leaf of ["🔍️terrain-data/🦀️.rs", "🗿️artifact/🦀️.rs", "../../📚️examples/🎬️demo/🦀️.rs"]) {
  assert.ok(presentation.includes(leaf));
  assert.ok(fs.statSync(path.resolve(panels, leaf)).isFile());
}
console.log("terrain import aggregate structure verified");
