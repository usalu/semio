/** 🔬 Independently reopens the actual WebKit held-label export. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { createRequire } from "node:module";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { assertWebIfcIntegrityV1 } from "./native-source-webifc-integrity.ts";
import lock from "./ifc-webifc-oracle-lock.json";

const pkg = resolve(import.meta.dirname, "🗑️generated/web-ifc-proof");
for (const name of Object.keys(lock.files)) assertWebIfcIntegrityV1(name, await readFile(resolve(pkg, name)));
const source = resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️2x3/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/📐️geometry/official-architecture.ifc");
const download = Bun.argv[2] ?? "wk-r364-held-label.ifc";
assert.match(download, /^wk-r[0-9]+-(?:physical-)?held-label[.]ifc$/u);
const exported = resolve(import.meta.dirname, "🗑️generated", download);
const oldBytes = await readFile(source);
const newBytes = await readFile(exported);
const sha = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");
assert.equal(sha(oldBytes), "c4db65ba847f6b369a95d6c54fa11f4750cbe6d59f021934e8923d8d578e5885");
assert.equal(sha(newBytes), "a23913661ae55dbaf8292964196314be18a8173204c43f9dc79c8ad17e02ea9a");
const web = createRequire(resolve(pkg, "package.json"))(resolve(pkg, "web-ifc-api-node.js"));
const api = new web.IfcAPI();
await api.Init();
const read = (bytes: Uint8Array) => {
  const model = api.OpenModel(bytes);
  try {
    assert.equal(api.GetModelSchema(model), "IFC2X3");
    const placed = api.GetFlatMesh(model, 44).geometries;
    const geometry = [];
    for (let index = 0; index < placed.size(); index++) {
      const item = placed.get(index), part = api.GetGeometry(model, item.geometryExpressID);
      try {
        geometry.push({
          placement: item.flatTransformation,
          index: [...api.GetIndexArray(part.GetIndexData(), part.GetIndexDataSize())],
          vertex: [...api.GetVertexArray(part.GetVertexData(), part.GetVertexDataSize())],
        });
      } finally { part.delete(); }
    }
    const label = api.GetLine(model, 47);
    const assignment = api.GetLine(model, 50);
    return {
      product: api.GetLine(model, 44).GlobalId.value,
      geometry,
      property: label.NominalValue.value,
      material: api.GetLine(model, 52).Name.value,
      owners: assignment.RelatedObjects.map((ref: { value: number }) => ref.value),
    };
  } finally { api.CloseModel(model); }
};
try {
  const before = read(oldBytes), after = read(newBytes);
  assert.equal(before.property, "REI30");
  assert.equal(before.material, "concrete_reinforced_in-situ");
  assert.deepEqual(after, { ...before, property: "Pending fire rating", material: "Changed concrete" });
  assert.deepEqual(after.owners, [44]);
  const triangles = after.geometry.reduce((sum, item) => sum + item.index.length / 3, 0);
  assert.ok(triangles > 0);
  console.log(JSON.stringify({ fileSha256: sha(newBytes), product: after.product, triangles, geometryExact: true, property: 47, material: 52 }));
} finally { api.Dispose(); }
