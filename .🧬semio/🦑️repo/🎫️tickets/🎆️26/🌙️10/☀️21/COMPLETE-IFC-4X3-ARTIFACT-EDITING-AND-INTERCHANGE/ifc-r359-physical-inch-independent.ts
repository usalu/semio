/** 📐 Links the physical system WebKit download to independent WebIFC geometry. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { resolve } from "node:path";
import Ajv from "ajv";
import Decimal from "decimal.js";
import spec from "./IFC4-INCH-MEASUREMENT-CASE.json";
import schema from "./IFC4-INCH-MEASUREMENT-CASE.schema.json";
import { readPinnedStandaloneIfcSite } from "./ifc-pinned-standalone-site.ts";

const manifest = "8d58854687d745134bce67aac6680e7689d597c27bebbd0f34ed6b44e7de344e";
const checkout = "/Users/ueli/Documents/ifc.semio-tech.com";
const generated = resolve(import.meta.dirname, "🗑️generated");
const digest = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");
assert.equal(new Ajv({ strict: true }).validate(schema, spec), true);
const site = await readPinnedStandaloneIfcSite(checkout, manifest);
const exported = await readFile(resolve(generated, "wk-r359-physical-inch-native.ifc"));
const original = await readFile(resolve(spec.fixture));
assert.equal(digest(original), spec.sha256);
assert.deepEqual(exported, original);
const web = createRequire(import.meta.url)(resolve(generated, "web-ifc-proof/web-ifc-api-node.js"));
const api = new web.IfcAPI();
await api.Init();
const model = api.OpenModel(exported);
try {
  assert.equal(api.GetModelSchema(model), "IFC4");
  const unit = api.GetLine(model, 15), scale = api.GetLine(model, 13);
  assert.equal(unit.ConversionFactor.value, 13);
  assert.equal(scale.ValueComponent.value, Number(spec.scale));
  const mesh = api.GetFlatMesh(model, spec.product);
  assert.equal(mesh.geometries.size(), 1);
  const placed = mesh.geometries.get(0);
  const part = api.GetGeometry(model, placed.geometryExpressID);
  try {
    const data = api.GetVertexArray(part.GetVertexData(), part.GetVertexDataSize());
    const matrix = placed.flatTransformation;
    const spans = [0, 1, 2].map(axis => {
      const coordinates = Array.from({ length: data.length / 6 }, (_, index) => {
        const offset = index * 6;
        return matrix[axis + 12] + data[offset] * matrix[axis] +
          data[offset + 1] * matrix[axis + 4] + data[offset + 2] * matrix[axis + 8];
      });
      return Math.max(...coordinates) - Math.min(...coordinates);
    }).sort((a, b) => a - b);
    spans.forEach((value, index) => assert.ok(Math.abs(value - spec.spansMetres[index]) < 0.00001));
    assert.equal(new Decimal(spec.spanInches).mul(spec.scale).toNumber(), spec.spansMetres[2]);
    assert.equal((await readPinnedStandaloneIfcSite(checkout, manifest)).size, site.size);
    console.log(JSON.stringify({ manifest, assets: site.size, product: spec.product, spansMetres: spans, fileSha256: digest(exported) }));
  } finally {
    part.delete();
  }
} finally {
  api.CloseModel(model);
  api.Dispose();
}
