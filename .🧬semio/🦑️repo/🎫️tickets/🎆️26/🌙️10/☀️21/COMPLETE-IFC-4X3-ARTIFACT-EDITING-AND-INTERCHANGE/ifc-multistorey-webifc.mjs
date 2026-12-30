/** 📐 Verifies the browser's multi-storey IFC export in an independent IFC reader. */
import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";

const web = createRequire(resolve(process.argv[2], "package.json"))("web-ifc");
const plan = JSON.parse(await readFile(new URL("./ifc-multistorey-units-cases.json", import.meta.url)));
const bytes = await readFile(new URL("./🗑️generated/ifc-multistorey-authored.ifc", import.meta.url));
const api = new web.IfcAPI();
await api.Init();
const model = api.OpenModel(bytes);
try {
  assert.equal(api.GetModelSchema(model), plan.schema);
  const oldRelation = api.GetLine(model, plan.existingContainment);
  assert.equal(oldRelation.RelatingStructure.value, plan.existingStorey);
  assert.deepEqual(oldRelation.RelatedElements.map(id => id.value), [21]);
  const columns = api.GetLineIDsWithType(model, web.IFCCOLUMN);
  assert.equal(columns.size(), 1);
  assert.equal(columns.get(0), plan.browserAuthoredId);
  const column = api.GetLine(model, columns.get(0));
  assert.equal(column.Name.value, plan.inputMetres.name);
  const relationIds = api.GetLineIDsWithType(model, web.IFCRELCONTAINEDINSPATIALSTRUCTURE);
  const relations = Array.from({ length: relationIds.size() }, (_, i) => api.GetLine(model, relationIds.get(i)));
  const destination = relations.find(relation => relation.RelatingStructure.value === plan.destinationStorey);
  assert.equal(destination.expressID, plan.browserContainmentId);
  assert.deepEqual(destination.RelatedElements.map(id => id.value), [column.expressID]);
  const placement = api.GetLine(model, column.ObjectPlacement.value);
  assert.equal(placement.PlacementRelTo.value, plan.destinationPlacement);
  const axis = api.GetLine(model, placement.RelativePlacement.value);
  const coordinates = api.GetLine(model, axis.Location.value).Coordinates.map(item => item.value);
  const units = plan.expectedSourceUnits;
  assert.deepEqual(coordinates, [units.x, units.y, 0]);
  const definition = api.GetLine(model, column.Representation.value);
  const shape = api.GetLine(model, definition.Representations[0].value);
  const extrusion = api.GetLine(model, shape.Items[0].value);
  const profile = api.GetLine(model, extrusion.SweptArea.value);
  assert.deepEqual([profile.XDim.value, profile.YDim.value, extrusion.Depth.value], [units.length, units.thickness, units.height]);
  const mesh = api.GetFlatMesh(model, column.expressID);
  assert.equal(mesh.geometries.size(), 1);
  const instance = mesh.geometries.get(0);
  const geometry = api.GetGeometry(model, instance.geometryExpressID);
  try {
    const vertices = api.GetVertexArray(geometry.GetVertexData(), geometry.GetVertexDataSize());
    const matrix = instance.flatTransformation;
    const points = [];
    for (let i = 0; i < vertices.length; i += 6) {
      const p = [0, 1, 2].map(n => matrix[n + 12] + vertices[i] * matrix[n] + vertices[i + 1] * matrix[n + 4] + vertices[i + 2] * matrix[n + 8]);
      points.push([p[0], -p[2], p[1]]);
    }
    const { x, y, length, thickness, height } = plan.inputMetres;
    const elevation = plan.destinationElevationMetres;
    const origin = [x - length / 2, y - thickness / 2, elevation];
    const end = [x + length / 2, y + thickness / 2, elevation + height];
    for (const axis of [0, 1, 2]) {
      const values = points.map(point => point[axis]);
      assert.ok(Math.abs(Math.min(...values) - origin[axis]) < 0.00001);
      assert.ok(Math.abs(Math.max(...values) - end[axis]) < 0.00001);
    }
  } finally { geometry.delete(); }
  console.log("WebIFC verified millimetre records, metre-space geometry, destination containment and preserved original storey.");
} finally { api.CloseModel(model); }
