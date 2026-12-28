import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";

const { IfcAPI } = createRequire(resolve(process.argv[2], "package.json"))("web-ifc");
const api = new IfcAPI();
await api.Init();
const model = api.OpenModel(await readFile(new URL("./🗑️generated/ifc-edited-takeoff.ifc", import.meta.url)));
try {
  assert.equal(api.GetModelSchema(model), "IFC4X3_ADD2");
  const quantities = api.GetLine(model, 92);
  assert.deepEqual(quantities.Quantities.map(value => value.value), [90, 91]);
  assert.equal(api.GetLine(model, 90).LengthValue.value, 5.25);
  assert.equal(api.GetLine(model, 90).Unit.value, 6);
  assert.deepEqual(api.GetLine(model, 7).Units.map(value => value.value), [6, 98]);
  assert.equal(api.GetLine(model, 98).Prefix.value, "MILLI");
  assert.equal(api.GetLine(model, 98).Name.value, "CUBIC_METRE");
  assert.equal(api.GetLine(model, 91).Formula.value, "Length * Thickness * Height");
  assert.equal(api.GetLine(model, 91).VolumeValue.value, 2.4);
  assert.equal(api.GetLine(model, 93).CountValue.value, 2);
  assert.deepEqual(api.GetLine(model, 97).RelatedObjects.map(value => value.value), [16, 96]);
  console.log("WebIFC verified native quantities, selected length, explicit metre override, formula and shared count");
} finally {
  api.CloseModel(model);
}
