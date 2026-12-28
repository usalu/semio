import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";

const { IfcAPI, IFCWALL, IFCRELCONTAINEDINSPATIALSTRUCTURE } = createRequire(resolve(process.argv[2], "package.json"))("web-ifc");
const api = new IfcAPI();
await api.Init();
const read = name => readFile(new URL("./🗑️generated/ifc-deletion-source-" + name + ".ifc", import.meta.url));
const models = [api.OpenModel(await read("once")), api.OpenModel(await read("twice"))];
try {
  assert.equal(api.GetLineIDsWithType(models[0], IFCWALL).size(), 1);
  assert.equal(api.GetLineIDsWithType(models[0], IFCWALL).get(0), 19);
  assert.deepEqual(api.GetLine(models[0], 17).RelatedElements.map(ref => ref.value), [19]);
  assert.equal(api.GetLine(models[0], 17).RelatingStructure.value, 18);
  assert.equal(api.GetLineIDsWithType(models[1], IFCWALL).size(), 0);
  assert.equal(api.GetLineIDsWithType(models[1], IFCRELCONTAINEDINSPATIALSTRUCTURE).size(), 0);
  assert.deepEqual(api.GetRawLineData(models[1], 18), api.GetRawLineData(models[0], 18));
  console.log("WebIFC verified retained neighbor and relationship, then empty storey after its last wall");
} finally {
  for (const model of models) api.CloseModel(model);
}
