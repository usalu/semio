import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";

const { IfcAPI, IFCWALL, IFCRELCONTAINEDINSPATIALSTRUCTURE } = createRequire(resolve(process.argv[2], "package.json"))("web-ifc");
const wire = JSON.parse(await readFile(new URL("./ifc-wireframe-browser.json", import.meta.url), "utf8"));
const author = JSON.parse(await readFile(new URL("./ifc-author-source-browser.json", import.meta.url), "utf8"));
const api = new IfcAPI();
await api.Init();
const sample = api.OpenModel(await readFile(resolve(process.argv[3], wire.sample)));
const authored = api.OpenModel(await readFile(new URL("./🗑️generated/ifc-authored-source-updated.ifc", import.meta.url)));
const triangleCount = (model, id) => {
  const mesh = api.GetFlatMesh(model, id);
  assert.equal(mesh.geometries.size(), 1);
  const geometry = api.GetGeometry(model, mesh.geometries.get(0).geometryExpressID);
  try { return geometry.GetIndexDataSize() / 3; } finally { geometry.delete(); }
};
try {
  assert.equal(triangleCount(sample, Number(wire.product)), wire.triangles);
  const walls = api.GetLineIDsWithType(authored, IFCWALL);
  assert.equal(walls.size(), 2);
  assert.deepEqual([walls.get(0), walls.get(1)], [author.baseWall, author.lastNew]);
  assert.equal(api.GetLine(authored, author.lastNew).Name.value, author.revisedName);
  assert.equal(triangleCount(authored, author.lastNew), wire.triangles);
  const relations = api.GetLineIDsWithType(authored, IFCRELCONTAINEDINSPATIALSTRUCTURE);
  assert.equal(relations.get(0), author.containment);
  assert.deepEqual(api.GetLine(authored, author.containment).RelatedElements.map(ref => ref.value), [author.baseWall, author.lastNew]);
  console.log("WebIFC verified the wireframe triangle count and the authored wall bytes, name and containment");
} finally {
  api.CloseModel(sample);
  api.CloseModel(authored);
}
