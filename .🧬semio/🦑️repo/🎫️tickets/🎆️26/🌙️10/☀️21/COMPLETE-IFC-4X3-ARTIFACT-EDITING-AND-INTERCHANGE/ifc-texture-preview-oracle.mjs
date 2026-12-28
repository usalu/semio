import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { PNG } from "pngjs";

const [modelPath, webIfcPackage, scope] = process.argv.slice(2);
const expected = JSON.parse(await readFile(new URL("./ifc-texture-preview.json", import.meta.url), "utf8"));
const { IfcAPI } = createRequire(resolve(webIfcPackage, "package.json"))("web-ifc");
const api = new IfcAPI();
await api.Init();
try {
  const model = api.OpenModel(await readFile(modelPath));
  assert.equal(api.GetModelSchema(model), "IFC4X3_ADD2");
  const geometry = api.GetRawLineData(model, 48).arguments;
  const map = api.GetRawLineData(model, 51).arguments;
  const coordinates = api.GetRawLineData(model, 53).arguments[0];
  const texture = api.GetRawLineData(model, 57).arguments;
  assert.deepEqual([map[0][0].value, map[1].value, map[2].value], [57, 48, 53]);
  assert.deepEqual(geometry[3].map(row => row.map(index => index.value)), [[1, 2, 3], [1, 3, 4]]);
  assert.deepEqual(map[3].map(row => row.map(index => coordinates[index.value - 1].map(uv => Number(uv.value)))), [[[0, 0], [1, 0], [1, 1]], [[0, 0], [1, 1], [0, 1]]]);
  assert.equal(texture[3], null);
  assert.deepEqual(texture.slice(5, 8).map(field => field.value), [2, 2, 4]);
  const rows = new PNG({ width: 2, height: 2 });
  rows.data = Buffer.from(texture[8].flatMap(pixel => [...Buffer.from(pixel.value.slice(1), "hex")]));
  const decoded = PNG.sync.read(PNG.sync.write(rows));
  const pixels = Array.from({ length: 4 }, (_, index) => [...decoded.data.subarray(index * 4, index * 4 + 4)]);
  assert.deepEqual(pixels, expected.expectedPixels.map(pixel => pixel.rgba));
  let placedTriangles;
  if (scope === "placed") {
    const occurrence = api.GetLine(model, 1001);
    assert.equal(occurrence.Name.value, "Textured panel");
    const placed = api.GetFlatMesh(model, 1001);
    assert.equal(placed.geometries.size(), 1);
    const mesh = api.GetGeometry(model, placed.geometries.get(0).geometryExpressID);
    try {
      placedTriangles = mesh.GetIndexDataSize() / 3;
      assert.equal(placedTriangles, 2);
    } finally {
      mesh.delete();
    }
  }
  console.log(JSON.stringify({ retainedCornerUVs: 6, bottomToTopRGBA: pixels, placedTriangles }));
  api.CloseModel(model);
} finally {
  api.Dispose();
}
