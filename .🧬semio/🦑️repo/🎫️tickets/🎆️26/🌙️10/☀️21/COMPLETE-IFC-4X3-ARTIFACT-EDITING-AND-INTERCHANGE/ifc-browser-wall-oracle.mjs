/** 🧪️ Independently checks the actual browser download against the authored IFC wall. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { resolve } from "node:path";
import Decimal from "decimal.js";
import { Box3, Ray, Vector3 } from "three";

const [scenarioFile, download, packageRoot, name] = process.argv.slice(2);
const scenario = JSON.parse(await readFile(scenarioFile, "utf8"));
const fixtureWall = scenario.wall ?? scenario;
const wallId = fixtureWall.entityId;
const editedName = name ?? fixtureWall.editedName;
const { IfcAPI, REAL } = createRequire(resolve(packageRoot, "package.json"))("web-ifc");
const api = new IfcAPI();
await api.Init();

function normalized(value) {
  if (Array.isArray(value)) return value.map(normalized);
  if (value === null || typeof value !== "object") return value;
  if (value.type === REAL && typeof value.value === "string") {
    return { ...value, value: new Decimal(value.value).valueOf() };
  }
  return Object.fromEntries(Object.entries(value).map(([key, item]) => [key, normalized(item)]));
}

function records(model) {
  const ids = api.GetAllLines(model);
  const keys = Array.from({ length: ids.size() }, (_, offset) => ids.get(offset));
  return keys.sort((a, b) => a - b).map(id => [id, normalized(api.GetRawLineData(model, id))]);
}

try {
  const original = api.OpenModel(await readFile(scenario.sample));
  const edited = api.OpenModel(await readFile(download));
  assert.ok(original >= 0 && edited >= 0);
  assert.equal(api.GetModelSchema(original), "IFC4X3_ADD2");
  assert.equal(api.GetModelSchema(edited), "IFC4X3_ADD2");
  const expected = records(original);
  const wall = expected.find(([id]) => id === wallId);
  assert.ok(wall);
  assert.equal(wall[1].arguments[2].value, fixtureWall.originalName);
  wall[1].arguments[2].value = editedName;
  assert.deepEqual(records(edited), expected);

  const mesh = api.GetFlatMesh(edited, wallId);
  assert.equal(mesh.geometries.size(), 1);
  const geometry = api.GetGeometry(edited, mesh.geometries.get(0).geometryExpressID);
  try {
    assert.equal(geometry.GetIndexDataSize(), 36);
    const vertices = api.GetVertexArray(geometry.GetVertexData(), geometry.GetVertexDataSize());
    const points = Array.from({ length: vertices.length / 6 }, (_, index) => new Vector3().fromArray(vertices, index * 6));
    const center = new Box3().setFromPoints(points).getCenter(new Vector3());
    const origin = center.clone().add(new Vector3(6, -6, 4.8));
    const ray = new Ray(origin, center.clone().sub(origin).normalize());
    const indices = api.GetIndexArray(geometry.GetIndexData(), geometry.GetIndexDataSize());
    let hit = false;
    for (let index = 0; index < indices.length; index += 3) {
      if (ray.intersectTriangle(points[indices[index]], points[indices[index + 1]], points[indices[index + 2]], false, new Vector3())) hit = true;
    }
    assert.ok(hit, "The model centre ray must intersect the selected IFC wall");
    const extents = [0, 1, 2].map(axis => {
      const positions = vertices.filter((_, offset) => offset % 6 === axis);
      return Math.max(...positions) - Math.min(...positions);
    }).sort((a, b) => a - b);
    [0.2, 3, 4].forEach((extent, index) => assert.ok(Math.abs(extent - extents[index]) < 1e-5));
  } finally {
    geometry.delete();
  }
  api.CloseModel(original);
  api.CloseModel(edited);
  console.log(JSON.stringify({ schema: "IFC4X3_ADD2", records: expected.length, wallId, editedName, triangles: 12, dimensionsMetres: [4, 0.2, 3] }));
} finally {
  api.Dispose();
}
