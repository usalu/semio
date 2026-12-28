import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { join } from "node:path";

const generated = join(import.meta.dirname, "🗑️generated");
const vector = JSON.parse(await readFile(join(import.meta.dirname, "ifc-local-placement.json"), "utf8"));
const { IfcAPI } = createRequire(import.meta.url)(join(generated, "web-ifc-proof/web-ifc-api-node.js"));
const api = new IfcAPI();
await api.Init();
const [original, edited] = await Promise.all(["original", "edited"].map(async revision =>
  api.OpenModel(await readFile(join(generated, "ifc-placement-" + revision + ".ifc")))));

function lineIds(model) {
  const lines = api.GetAllLines(model);
  return Array.from({ length: lines.size() }, (_, index) => lines.get(index)).sort((a, b) => a - b);
}

function vertices(model, product) {
  const placed = api.GetFlatMesh(model, product).geometries;
  assert.equal(placed.size(), 1);
  const mesh = placed.get(0);
  const geometry = api.GetGeometry(model, mesh.geometryExpressID);
  try {
    const transform = mesh.flatTransformation;
    const data = api.GetVertexArray(geometry.GetVertexData(), geometry.GetVertexDataSize());
    const points = [];
    for (let index = 0; index < data.length; index += 6) {
      const [x, y, z] = data.slice(index, index + 3);
      const axes = [0, 1, 2].map(axis => transform[axis] * x + transform[4 + axis] * y + transform[8 + axis] * z + transform[12 + axis]);
      points.push([axes[0], -axes[2], axes[1]]);
    }
    return points;
  } finally { geometry.delete(); }
}

function compareMovement(original, edited, product, movement) {
  const before = vertices(original, product);
  const after = vertices(edited, product);
  assert.ok(before.length > 0);
  assert.equal(after.length, before.length);
  for (const [position, point] of after.entries()) {
    for (const [axis, coordinate] of point.entries()) {
      assert.ok(Math.abs(coordinate - before[position][axis] - movement[axis]) < 1e-8);
    }
  }
  return before.length;
}

try {
  const ids = lineIds(original);
  assert.deepEqual(lineIds(edited), ids);
  const changed = ids.filter(id => JSON.stringify(api.GetRawLineData(original, id)) !== JSON.stringify(api.GetRawLineData(edited, id)));
  assert.deepEqual(changed, [vector.point]);
  const product = Number(vector.product);
  const moved = compareMovement(original, edited, product, vector.worldMovement);
  assert.deepEqual(vertices(edited, 26), vertices(original, 26));
  console.log(JSON.stringify({ records: ids.length, changed, vertices: moved, worldMovement: vector.worldMovement }));
} finally {
  api.CloseModel(original);
  api.CloseModel(edited);
}

const [shared, copied] = await Promise.all(["source", "copy"].map(async revision =>
  api.OpenModel(await readFile(join(generated, "ifc-placement-shared-" + revision + ".ifc")))));
try {
  const ids = lineIds(shared);
  assert.deepEqual(lineIds(copied), [...ids, 17, 18]);
  const original = id => api.GetLine(shared, id);
  const edited = id => api.GetLine(copied, id);
  assert.equal(original(9).RelativePlacement.value, 4);
  assert.equal(edited(9).RelativePlacement.value, 18);
  assert.equal(edited(5).WorldCoordinateSystem.value, 4);
  assert.equal(edited(5).Precision.value, original(5).Precision.value);
  assert.equal(edited(13).Position.value, 4);
  for (const id of ids.filter(id => id !== 5 && id !== 9)) assert.deepEqual(api.GetRawLineData(copied, id), api.GetRawLineData(shared, id));
  assert.deepEqual(edited(18).Location.value, 17);
  assert.deepEqual(edited(17).Coordinates.map(value => value.value), vector.copyWorldMovement);
  const moved = compareMovement(shared, copied, Number(vector.product), vector.copyWorldMovement);
  console.log(JSON.stringify({ originalRecords: ids.length, copied: [17, 18], updatedPlacement: 9, vertices: moved, worldMovement: vector.copyWorldMovement }));
} finally {
  api.CloseModel(shared);
  api.CloseModel(copied);
  api.Dispose();
}
