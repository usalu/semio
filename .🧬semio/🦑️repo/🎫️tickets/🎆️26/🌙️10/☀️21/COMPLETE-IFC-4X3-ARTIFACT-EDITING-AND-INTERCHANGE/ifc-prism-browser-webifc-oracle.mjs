import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";

const web = createRequire(resolve(process.argv[2], "package.json"))("web-ifc");
const scenario = JSON.parse(await readFile(new URL("./ifc-prism-browser.json", import.meta.url), "utf8"));
const api = new web.IfcAPI();
await api.Init();
const model = api.OpenModel(await readFile(process.argv[3] ?? new URL("./🗑️generated/ifc-authored-prism-browser.ifc", import.meta.url)));
try {
  assert.equal(api.GetModelSchema(model), scenario.schema);
  const containment = api.GetLine(model, scenario.containment);
  assert.equal(containment.RelatingStructure.value, scenario.storey);
  assert.deepEqual(containment.RelatedElements.map(row => row.value), scenario.shapes.map(shape => shape.id));
  const storeyPlacement = api.GetLine(model, scenario.storey).ObjectPlacement.value;
  for (const shape of scenario.shapes) {
    const ids = api.GetLineIDsWithType(model, web[shape.entity]);
    assert.equal(ids.size(), 1);
    assert.equal(ids.get(0), shape.id);
    const line = api.GetLine(model, shape.id);
    assert.equal(line.Name.value, shape.fields.name);
    const placement = api.GetLine(model, line.ObjectPlacement.value);
    assert.equal(placement.PlacementRelTo.value, storeyPlacement);
    const axis = api.GetLine(model, placement.RelativePlacement.value);
    const location = api.GetLine(model, axis.Location.value);
    assert.deepEqual(location.Coordinates.map(component => component.value), [shape.fields.x, shape.fields.y, 0]);
    const mesh = api.GetFlatMesh(model, shape.id);
    assert.equal(mesh.geometries.size(), 1);
    const instance = mesh.geometries.get(0);
    const geometry = api.GetGeometry(model, instance.geometryExpressID);
    try {
      assert.equal(geometry.GetIndexDataSize() / 3, 12);
      const vertices = api.GetVertexArray(geometry.GetVertexData(), geometry.GetVertexDataSize()), matrix = instance.flatTransformation;
      const minimum = [Infinity, Infinity, Infinity], maximum = [-Infinity, -Infinity, -Infinity];
      for (let i = 0; i < vertices.length; i += 6) {
        const [x, y, z] = [0, 1, 2].map(n => matrix[n + 12] + vertices[i] * matrix[n] + vertices[i + 1] * matrix[n + 4] + vertices[i + 2] * matrix[n + 8]);
        [x, -z, y].forEach((value, n) => {
          minimum[n] = Math.min(minimum[n], value);
          maximum[n] = Math.max(maximum[n], value);
        });
      }
      const { x, y, length, thickness, height } = shape.fields;
      const expected = [[x - length / 2, y - thickness / 2, 0], [x + length / 2, y + thickness / 2, height]];
      [minimum, maximum].forEach((point, index) => point.forEach((value, n) => assert.ok(Math.abs(value - expected[index][n]) < 0.00001)));
    } finally { geometry.delete(); }
  }
  console.log("WebIFC verified independent IFC slab and column classes, storey placement, mesh dimensions, and containment.");
} finally {
  api.CloseModel(model);
}
