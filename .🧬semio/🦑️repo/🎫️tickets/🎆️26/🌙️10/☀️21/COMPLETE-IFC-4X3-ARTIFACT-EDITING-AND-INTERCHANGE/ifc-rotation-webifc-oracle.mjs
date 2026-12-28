import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { join } from "node:path";

const generated = join(import.meta.dirname, "🗑️generated");
const { IfcAPI } = createRequire(import.meta.url)(join(generated, "web-ifc-proof/web-ifc-api-node.js"));
const api = new IfcAPI();
await api.Init();
const [original, rotated] = await Promise.all(["original", "wall"].map(async name =>
  api.OpenModel(await readFile(join(generated, "ifc-rotation-" + name + ".ifc")))));

function vertices(model) {
  const meshes = api.GetFlatMesh(model, 16).geometries;
  assert.equal(meshes.size(), 1);
  const placed = meshes.get(0);
  const geometry = api.GetGeometry(model, placed.geometryExpressID);
  try {
    const data = api.GetVertexArray(geometry.GetVertexData(), geometry.GetVertexDataSize());
    const matrix = placed.flatTransformation;
    const result = [];
    for (let index = 0; index < data.length; index += 6) {
      const [x, y, z] = data.slice(index, index + 3);
      const axes = [0, 1, 2].map(axis => matrix[axis] * x + matrix[axis + 4] * y + matrix[axis + 8] * z + matrix[axis + 12]);
      result.push([axes[0], -axes[2], axes[1]]);
    }
    return result;
  } finally { geometry.delete(); }
}

try {
  const wall = api.GetLine(original, 16);
  const after = api.GetLine(rotated, 16);
  assert.equal(after.GlobalId.value, wall.GlobalId.value);
  assert.equal(after.ObjectPlacement.value, wall.ObjectPlacement.value);
  assert.deepEqual(api.GetRawLineData(rotated, 4), api.GetRawLineData(original, 4));
  const points = vertices(rotated);
  const expected = vertices(original).map(([x, y, z]) => [-y, x, z]);
  const canonical = values => values.map(point => point.map(axis => Math.round(axis * 1e8)).join(",")).sort();
  assert.deepEqual(canonical(points), canonical(expected));
  console.log(JSON.stringify({ product: 16, placement: wall.ObjectPlacement.value, vertices: points.length, rotationDegrees: 90 }));
} finally {
  api.CloseModel(original);
  api.CloseModel(rotated);
  api.Dispose();
}
