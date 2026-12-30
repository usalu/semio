import assert from "node:assert/strict";
import { mkdirSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { join } from "node:path";
import cases from "./ifc-earlier-measurement-context-cases.json";
import { contextualIfc } from "./ifc-earlier-measurement-context-fixtures.ts";

const generated = join(import.meta.dirname, "🗑️generated");
const require = createRequire(import.meta.url);
const { IfcAPI } = require(join(generated, "web-ifc-proof", "web-ifc-api-node.js"));
const api = new IfcAPI();
await api.Init();
const output = join(generated, "ifc-context-measurement-inputs");
mkdirSync(output);

function mesh(model: number, product: number) {
  const shape = api.GetFlatMesh(model, product).geometries;
  assert.ok(shape.size());
  const bodies: unknown[] = [];
  for (let i = 0; i < shape.size(); i++) {
    const placed = shape.get(i);
    const geometry = api.GetGeometry(model, placed.geometryExpressID);
    try {
      bodies.push({
        matrix: [...placed.flatTransformation],
        vertices: [...api.GetVertexArray(geometry.GetVertexData(), geometry.GetVertexDataSize())],
        triangles: [...api.GetIndexArray(geometry.GetIndexData(), geometry.GetIndexDataSize())],
      });
    } finally { geometry.delete(); }
  }
  return bodies;
}

for (const edition of cases.editions) {
  const original = contextualIfc(edition, "single-root");
  const extra = contextualIfc(edition, "extra-plan");
  const originalHandle = api.OpenModel(Buffer.from(original));
  const amendedHandle = api.OpenModel(Buffer.from(extra));
  const name = edition.edition.toLowerCase() + "-model-and-plan.ifc";
  try {
    assert.deepEqual(api.GetLine(amendedHandle, edition.project).RepresentationContexts.map((row: { value: number }) => row.value), [edition.root, 9102]);
    assert.equal(api.GetLine(amendedHandle, 9102).CoordinateSpaceDimension.value, 2);
    assert.deepEqual(mesh(amendedHandle, edition.product), mesh(originalHandle, edition.product));
    const records = api.GetAllLines(amendedHandle).size();
    assert.equal(records, api.GetAllLines(originalHandle).size() + 3);
    writeFileSync(join(output, name), extra, { flag: "wx" });
    writeFileSync(join(output, edition.edition.toLowerCase() + "-mixed-frames.ifc"), contextualIfc(edition, "different-shape-frame"), { flag: "wx" });
    console.log(JSON.stringify({ name, records, root: edition.root, plan: 9102, geometryMatched: true }));
  } finally { api.CloseModel(amendedHandle); api.CloseModel(originalHandle); }
}
