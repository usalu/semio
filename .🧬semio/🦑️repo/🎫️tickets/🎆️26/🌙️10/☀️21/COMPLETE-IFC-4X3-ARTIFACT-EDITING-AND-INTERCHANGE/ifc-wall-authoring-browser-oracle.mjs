import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";

const expected = JSON.parse(await readFile(new URL("./ifc-wall-authoring-browser.json", import.meta.url), "utf8"));
const web = createRequire(resolve(process.argv[2], "package.json"))("web-ifc");
const api = new web.IfcAPI();
await api.Init();
try {
  const file = await readFile(new URL("./🗑️generated/prototype-authored-wall.ifc", import.meta.url));
  const model = api.OpenModel(file);
  assert.equal(api.GetModelSchema(model), "IFC4X3_ADD2");
  const ids = type => {
    const rows = api.GetLineIDsWithType(model, type);
    return Array.from({ length: rows.size() }, (_, offset) => rows.get(offset));
  };
  const sole = type => {
    const rows = ids(type);
    assert.equal(rows.length, 1);
    return rows[0];
  };
  const project = sole(web.IFCPROJECT), site = sole(web.IFCSITE), building = sole(web.IFCBUILDING);
  const storey = sole(web.IFCBUILDINGSTOREY), wall = sole(web.IFCWALL);
  const containment = sole(web.IFCRELCONTAINEDINSPATIALSTRUCTURE);
  const aggregation = ids(web.IFCRELAGGREGATES);
  const line = id => api.GetLine(model, id);
  assert.equal(line(wall).Name.value, expected.name);
  assert.equal(line(containment).RelatingStructure.value, storey);
  assert.deepEqual(line(containment).RelatedElements.map(target => target.value), [wall]);
  assert.deepEqual(aggregation.map(id => [line(id).RelatingObject.value, ...line(id).RelatedObjects.map(target => target.value)]), [[project, site], [site, building], [building, storey]]);
  const globalIds = [project, site, building, storey, wall, containment, ...aggregation].map(id => line(id).GlobalId.value);
  assert.equal(new Set(globalIds).size, 9);
  assert.ok(globalIds.every(id => /^[0-3][0-9A-Za-z_$]{21}$/u.test(id)));
  const units = line(line(project).UnitsInContext.value).Units;
  assert.deepEqual(units.map(unit => line(unit.value).Name.value), ["METRE"]);
  const placed = api.GetFlatMesh(model, wall);
  assert.equal(placed.geometries.size(), 1);
  const geometry = api.GetGeometry(model, placed.geometries.get(0).geometryExpressID);
  try {
    assert.equal(geometry.GetIndexDataSize() / 3, expected.triangles);
    const data = api.GetVertexArray(geometry.GetVertexData(), geometry.GetVertexDataSize());
    const lengths = [0, 1, 2].map(axis => {
      const positions = data.filter((_, offset) => offset % 6 === axis);
      return Math.max(...positions) - Math.min(...positions);
    }).sort((a, b) => a - b);
    [expected.thickness, expected.height, expected.length].forEach((value, index) => assert.ok(Math.abs(value - lengths[index]) < 1e-5));
    console.log(JSON.stringify({ records: api.GetAllLines(model).size(), wall, triangles: expected.triangles, dimensionsMetres: [expected.length, expected.thickness, expected.height] }));
  } finally { geometry.delete(); }
  api.CloseModel(model);
} finally {
  api.Dispose();
}
