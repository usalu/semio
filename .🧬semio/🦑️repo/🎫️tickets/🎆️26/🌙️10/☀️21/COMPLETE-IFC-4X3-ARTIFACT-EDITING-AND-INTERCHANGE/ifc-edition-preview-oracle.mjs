import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";

const expected = JSON.parse(await readFile(new URL("./ifc-edition-preview.json", import.meta.url), "utf8"));
const { IfcAPI } = createRequire(resolve(process.argv[2], "package.json"))("web-ifc");
const api = new IfcAPI();
await api.Init();
try {
  for (const { schema, fixture, entityId, label } of expected) {
    const model = api.OpenModel(await readFile(fixture));
    const id = Number(entityId);
    assert.equal(api.GetModelSchema(model), schema);
    assert.equal(api.GetLine(model, id).Name.value, label);
    const placed = api.GetFlatMesh(model, id);
    assert.ok(placed.geometries.size() > 0);
    let triangles = 0;
    for (let index = 0; index < placed.geometries.size(); index++) {
      const mesh = api.GetGeometry(model, placed.geometries.get(index).geometryExpressID);
      try { triangles += mesh.GetIndexDataSize() / 3; }
      finally { mesh.delete(); }
    }
    assert.ok(triangles > 0);
    console.log(JSON.stringify({ schema, id, label, triangles }));
    api.CloseModel(model);
  }
} finally {
  api.Dispose();
}
