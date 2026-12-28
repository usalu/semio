import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";

const [modelPath, webIfcPackage] = process.argv.slice(2);
const expected = JSON.parse(await readFile(new URL("./ifc-large-preview.json", import.meta.url), "utf8"));
const { IfcAPI, IFCBEAM } = createRequire(resolve(webIfcPackage, "package.json"))("web-ifc");
const api = new IfcAPI();
await api.Init();
try {
  const model = api.OpenModel(await readFile(modelPath));
  assert.equal(api.GetModelSchema(model), "IFC4X3_ADD2");
  const beams = api.GetLineIDsWithType(model, IFCBEAM);
  assert.equal(beams.size(), expected.occurrences);
  const placements = new Set();
  let triangles = 0;
  for (let index = 0; index < beams.size(); index++) {
    const id = beams.get(index);
    const beam = api.GetLine(model, id);
    placements.add(beam.ObjectPlacement.value);
    const placed = api.GetFlatMesh(model, id);
    assert.equal(placed.geometries.size(), 1);
    const geometry = api.GetGeometry(model, placed.geometries.get(0).geometryExpressID);
    try {
      const count = geometry.GetIndexDataSize() / 3;
      assert.equal(count, expected.trianglesPerOccurrence);
      triangles += count;
    } finally {
      geometry.delete();
    }
  }
  assert.equal(placements.size, expected.occurrences);
  assert.equal(triangles, expected.occurrences * expected.trianglesPerOccurrence);
  console.log(JSON.stringify({ beams: beams.size(), distinctPlacements: placements.size, triangles }));
  api.CloseModel(model);
} finally {
  api.Dispose();
}
