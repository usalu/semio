/** 🎨️ Reads the authored mixed-style IFC fixture with independent WebIFC geometry. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { resolve } from "node:path";

const [file, caseFile, packageRoot] = process.argv.slice(2);
const [bytes, encoded] = await Promise.all([readFile(file), readFile(caseFile, "utf8")]);
const expected = JSON.parse(encoded);
const { IfcAPI } = createRequire(resolve(packageRoot, "package.json"))("web-ifc");
const api = new IfcAPI();
await api.Init();
const model = api.OpenModel(bytes);
try {
  assert.equal(api.GetModelSchema(model), expected.schema);
  const mesh = api.GetFlatMesh(model, expected.product);
  const groups = [];
  for (let index = 0; index < mesh.geometries.size(); index++) {
    const { color, geometryExpressID } = mesh.geometries.get(index);
    const geometry = api.GetGeometry(model, geometryExpressID);
    try { groups.push({ rgba: [color.x, color.y, color.z, color.w], triangles: geometry.GetIndexDataSize() / 3 }); }
    finally { geometry.delete(); }
  }
  groups.sort((left, right) => left.rgba[0] - right.rgba[0]);
  assert.deepEqual(groups, expected.groups.map(({ rgba, triangles }) => ({ rgba, triangles })));
  console.log(JSON.stringify({ product: expected.product, groups }));
} finally {
  api.CloseModel(model);
}
