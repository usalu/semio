import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";

const vector = JSON.parse(await readFile(new URL("./ifc-multiple-wall-authoring.json", import.meta.url), "utf8"));
const web = createRequire(resolve(process.argv[2], "package.json"))("web-ifc");
const api = new web.IfcAPI();
await api.Init();

function bounds(model, id) {
  const mesh = api.GetFlatMesh(model, id);
  assert.equal(mesh.geometries.size(), 1);
  const instance = mesh.geometries.get(0);
  const geometry = api.GetGeometry(model, instance.geometryExpressID);
  try {
    assert.equal(geometry.GetIndexDataSize() / 3, vector.trianglesPerWall);
    const coordinates = api.GetVertexArray(geometry.GetVertexData(), geometry.GetVertexDataSize());
    const matrix = instance.flatTransformation;
    const min = [Infinity, Infinity, Infinity], max = [-Infinity, -Infinity, -Infinity];
    for (let i = 0; i < coordinates.length; i += 6) {
      const axes = [0, 1, 2].map(axis => matrix[axis + 12] + coordinates[i] * matrix[axis] +
        coordinates[i + 1] * matrix[axis + 4] + coordinates[i + 2] * matrix[axis + 8]);
      const point = [axes[0], -axes[2], axes[1]];
      point.forEach((value, axis) => {
        min[axis] = Math.min(min[axis], value);
        max[axis] = Math.max(max[axis], value);
      });
    }
    return [min, max];
  } finally { geometry.delete(); }
}

try {
  const read = name => readFile(new URL("./🗑️generated/" + name, import.meta.url));
  const one = api.OpenModel(await read("prototype-authored-first-wall.ifc"));
  const two = api.OpenModel(await read("prototype-authored-two-walls.ifc"));
  for (const model of [one, two]) assert.equal(api.GetModelSchema(model), vector.schema);
  const original = api.GetAllLines(one);
  for (let i = 0; i < original.size(); i++) {
    const id = original.get(i);
    const row = api.GetRawLineData(one, id);
    if (id === vector.containment) row.arguments[4].push({ ...row.arguments[4][0], value: vector.walls[1] });
    assert.deepEqual(api.GetRawLineData(two, id), row);
  }
  assert.equal(api.GetAllLines(two).size() - original.size(), 11);
  const line = id => api.GetLine(two, id);
  const containment = line(vector.containment);
  assert.equal(containment.RelatingStructure.value, vector.storey);
  assert.deepEqual(containment.RelatedElements.map(element => element.value), vector.walls);
  const storeyPlacement = line(vector.storey).ObjectPlacement.value;
  const wallBounds = [];
  for (const [index, wall] of [vector.first, vector.second].entries()) {
    const id = vector.walls[index], wallEntity = line(id);
    assert.equal(wallEntity.Name.value, wall.name);
    const placement = line(wallEntity.ObjectPlacement.value);
    assert.equal(placement.PlacementRelTo.value, storeyPlacement);
    const position = line(line(placement.RelativePlacement.value).Location.value);
    assert.deepEqual(position.Coordinates.map(value => value.value), [wall.x, wall.y, 0]);
    const measured = bounds(two, id);
    const expected = [[wall.x - wall.length / 2, wall.y - wall.thickness / 2, 0],
      [wall.x + wall.length / 2, wall.y + wall.thickness / 2, wall.height]];
    measured.forEach((corner, end) => corner.forEach((value, axis) => assert.ok(Math.abs(value - expected[end][axis]) < 1e-5)));
    wallBounds.push(expected);
  }
  console.log(JSON.stringify({ records: api.GetAllLines(two).size(), walls: vector.walls, storey: vector.storey, wallBounds }));
  api.CloseModel(one);
  api.CloseModel(two);
} finally {
  api.Dispose();
}
