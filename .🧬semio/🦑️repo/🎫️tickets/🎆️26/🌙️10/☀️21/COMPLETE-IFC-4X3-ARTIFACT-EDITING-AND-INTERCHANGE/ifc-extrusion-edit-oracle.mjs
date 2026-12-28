import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import Decimal from "decimal.js";

const expected = JSON.parse(await readFile(new URL("./ifc-extrusion-edit.json", import.meta.url), "utf8"));
const { IfcAPI, REAL } = createRequire(resolve(process.argv[4], "package.json"))("web-ifc");
const api = new IfcAPI();
await api.Init();

function normalize(value) {
  if (Array.isArray(value)) return value.map(normalize);
  if (!value || typeof value !== "object") return value;
  if (value.type === REAL && typeof value.value === "string") return { ...value, value: new Decimal(value.value).valueOf() };
  return Object.fromEntries(Object.entries(value).map(([key, member]) => [key, normalize(member)]));
}

function records(model) {
  const rows = api.GetAllLines(model);
  const keys = Array.from({ length: rows.size() }, (_, offset) => rows.get(offset));
  return new Map(keys.map(id => [id, normalize(api.GetRawLineData(model, id))]));
}

function mesh(model, length) {
  const placement = api.GetFlatMesh(model, Number(expected.product));
  assert.equal(placement.geometries.size(), 1);
  const geometry = api.GetGeometry(model, placement.geometries.get(0).geometryExpressID);
  try {
    assert.equal(geometry.GetIndexDataSize() / 3, expected.triangles);
    const data = api.GetVertexArray(geometry.GetVertexData(), geometry.GetVertexDataSize());
    const lengths = [0, 1, 2].map(axis => {
      const positions = data.filter((_, offset) => offset % 6 === axis);
      return Math.max(...positions) - Math.min(...positions);
    }).sort((a, b) => a - b);
    [expected.thickness, expected.width, length].sort((a, b) => a - b).forEach((value, index) => assert.ok(Math.abs(value - lengths[index]) < 1e-5));
  } finally { geometry.delete(); }
}

try {
  const original = api.OpenModel(await readFile(process.argv[2]));
  const edited = api.OpenModel(await readFile(process.argv[3]));
  assert.equal(api.GetModelSchema(original), "IFC4X3_ADD2");
  assert.equal(api.GetModelSchema(edited), "IFC4X3_ADD2");
  const before = records(original);
  const extrusion = before.get(expected.item).arguments[3];
  assert.equal(Number(extrusion.value), expected.original);
  extrusion.value = String(expected.changed);
  assert.deepEqual(records(edited), before);
  mesh(original, expected.original);
  mesh(edited, expected.changed);
  console.log(JSON.stringify({ records: before.size, item: expected.item, geometryMetres: [expected.width, expected.thickness, expected.changed] }));
  api.CloseModel(original);
  api.CloseModel(edited);
} finally {
  api.Dispose();
}
