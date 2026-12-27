/** 🔬 Checks the native fixture contract against the independent WebIFC reader and tessellator. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const [standardRoot, scenarioFile, packageRoot] = process.argv.slice(2);
const { IfcAPI, FILE_NAME } = createRequire(resolve(packageRoot, "package.json"))("web-ifc");
const { parseIfc4x3Step, writeIfc4x3Step } = await import(pathToFileURL(resolve(standardRoot, "🚪️io/step.ts")));
const scenario = JSON.parse(await readFile(scenarioFile, "utf8"));
const api = new IfcAPI();
await api.Init();
const open = (source) => {
  const model = api.OpenModel(Buffer.from(source));
  assert.ok(model >= 0);
  assert.equal(api.GetModelSchema(model), "IFC4X3_ADD2");
  return model;
};

try {
  const blank = await parseIfc4x3Step(await readFile(resolve(standardRoot, "✏️editor/blank.ifc"), "utf8"));
  const empty = open(await writeIfc4x3Step(blank));
  assert.equal(api.GetAllLines(empty).size(), 0);
  assert.equal(api.GetHeaderLine(empty, FILE_NAME).arguments[0].value, "model.ifc");
  api.CloseModel(empty);

  const source = await readFile(scenario.sample, "utf8");
  const original = open(source);
  const wallId = Number(scenario.wall.record.match(/^#([0-9]+)=/u)[1]);
  assert.equal(api.GetLine(original, wallId).Name.value, scenario.wall.originalName);
  api.CloseModel(original);
  const model = await parseIfc4x3Step(source);
  const entities = model.entities.map(entity => {
    if (entity.id !== BigInt(wallId)) return entity;
    const args = [...entity.args];
    args[2] = { kind: "string", value: scenario.wall.editedName };
    return { ...entity, args };
  });
  const edited = open(await writeIfc4x3Step({ ...model, entities }));
  assert.equal(api.GetLine(edited, wallId).Name.value, scenario.wall.editedName);
  const mesh = api.GetFlatMesh(edited, wallId);
  assert.equal(mesh.geometries.size(), 1);
  const geometry = api.GetGeometry(edited, mesh.geometries.get(0).geometryExpressID);
  try {
    assert.equal(geometry.GetIndexDataSize(), 36);
    const vertices = api.GetVertexArray(geometry.GetVertexData(), geometry.GetVertexDataSize());
    const extents = [0, 1, 2].map(axis => {
      const positions = vertices.filter((_, index) => index % 6 === axis);
      return Math.max(...positions) - Math.min(...positions);
    }).sort((a, b) => a - b);
    [0.2, 3, 4].forEach((extent, index) => assert.ok(Math.abs(extent - extents[index]) < 1e-5));
  } finally {
    geometry.delete();
  }
  api.CloseModel(edited);
} finally {
  api.Dispose();
}
console.log("WebIFC accepted the empty STEP document and read the edited wall with 12 triangles and the expected 4 × 0.2 × 3 m extents.");
