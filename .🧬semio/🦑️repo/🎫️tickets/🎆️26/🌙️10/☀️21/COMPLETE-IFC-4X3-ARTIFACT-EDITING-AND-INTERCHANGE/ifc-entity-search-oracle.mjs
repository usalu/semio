import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";

const [modelPath, webIfcPackage] = process.argv.slice(2);
const expected = JSON.parse(await readFile(new URL("./ifc-entity-search.json", import.meta.url), "utf8"));
const { IfcAPI, IFCGROUP } = createRequire(resolve(webIfcPackage, "package.json"))("web-ifc");
const api = new IfcAPI();
await api.Init();
try {
  const model = api.OpenModel(await readFile(modelPath));
  assert.equal(api.GetModelSchema(model), "IFC4X3_ADD2");
  const groups = api.GetLineIDsWithType(model, IFCGROUP);
  assert.deepEqual(Array.from({ length: groups.size() }, (_, offset) => groups.get(offset)), Array.from({ length: expected.count }, (_, offset) => expected.firstAddedId + offset));
  assert.equal(api.GetLine(model, expected.baseEntityId).Name.value, expected.baseEntityName);
  assert.equal(api.GetLine(model, expected.desiredId).Name.value, expected.desiredName);
  console.log(JSON.stringify({ groups: groups.size(), wall: expected.baseEntityId, lastGroup: expected.desiredId }));
  api.CloseModel(model);
} finally {
  api.Dispose();
}
