import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";

const web = createRequire(resolve(process.argv[2], "package.json"))("web-ifc");
const vector = JSON.parse(await readFile(new URL("./ifc-prism-rotated-storey.json", import.meta.url)));
const api = new web.IfcAPI();
await api.Init();
const model = api.OpenModel(await readFile(new URL("./🗑️generated/ifc-prism-rotated-authored.ifc", import.meta.url)));
try {
  assert.equal(api.GetModelSchema(model), vector.schema);
  const relation = api.GetLine(model, vector.containment);
  assert.equal(relation.RelatingStructure.value, vector.storey);
  assert.deepEqual(relation.RelatedElements.map(value => value.value), [vector.existing, vector.authored]);
  const ids = api.GetLineIDsWithType(model, web.IFCCOLUMN);
  assert.equal(ids.size(), 1);
  assert.equal(ids.get(0), vector.authored);
  const column = api.GetLine(model, vector.authored);
  assert.equal(column.Name.value, vector.fields.name);
  const placement = api.GetLine(model, column.ObjectPlacement.value);
  assert.equal(placement.PlacementRelTo.value, api.GetLine(model, vector.storey).ObjectPlacement.value);
  const axis = api.GetLine(model, placement.RelativePlacement.value);
  assert.deepEqual(api.GetLine(model, axis.Location.value).Coordinates.map(value => value.value), vector.localCenter);
  const mesh = api.GetFlatMesh(model, vector.authored);
  assert.equal(mesh.geometries.size(), 1);
  const instance = mesh.geometries.get(0), geometry = api.GetGeometry(model, instance.geometryExpressID);
  try {
    const vertices = api.GetVertexArray(geometry.GetVertexData(), geometry.GetVertexDataSize());
    const indices = api.GetIndexArray(geometry.GetIndexData(), geometry.GetIndexDataSize());
    const matrix = instance.flatTransformation, points = [];
    for (let i = 0; i < vertices.length; i += 6) {
      const p = [0, 1, 2].map(n => matrix[n + 12] + vertices[i] * matrix[n] + vertices[i + 1] * matrix[n + 4] + vertices[i + 2] * matrix[n + 8]);
      points.push([p[0], -p[2], p[1]]);
    }
    for (let axis = 0; axis < 3; axis++) {
      const coordinates = points.map(p => p[axis]);
      assert.ok(Math.abs(Math.min(...coordinates) - vector.worldBounds[0][axis]) < 0.00001);
      assert.ok(Math.abs(Math.max(...coordinates) - vector.worldBounds[1][axis]) < 0.00001);
    }
    let volume = 0;
    for (let i = 0; i < indices.length; i += 3) {
      const [a, b, c] = [indices[i], indices[i + 1], indices[i + 2]].map(index => points[index]);
      volume += a[0] * (b[1] * c[2] - b[2] * c[1]) + a[1] * (b[2] * c[0] - b[0] * c[2]) + a[2] * (b[0] * c[1] - b[1] * c[0]);
    }
    assert.ok(Math.abs(Math.abs(volume / 6) - vector.volume) < 0.00001);
  } finally { geometry.delete(); }
  console.log("WebIFC verified rotated storey containment, local placement, world bounds and triangulated volume.");
} finally { api.CloseModel(model); }
