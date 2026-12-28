import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";

const scenario = JSON.parse(await readFile(new URL("./ifc-empty-storey-authoring.json", import.meta.url), "utf8"));
const { IfcAPI, IFCWALL, IFCRELCONTAINEDINSPATIALSTRUCTURE } = createRequire(resolve(process.argv[2], "package.json"))("web-ifc");
const api = new IfcAPI();
await api.Init();
const model = api.OpenModel(await readFile(new URL("./🗑️generated/ifc-vacant-storey-authored.ifc", import.meta.url)));
try {
  assert.equal(api.GetModelSchema(model), "IFC4X3_ADD2");
  const wallIds = api.GetLineIDsWithType(model, IFCWALL);
  assert.equal(wallIds.size(), 1);
  assert.equal(wallIds.get(0), scenario.nextWall);
  assert.equal(api.GetLine(model, scenario.nextWall).Name.value, scenario.name);
  const containmentIds = api.GetLineIDsWithType(model, IFCRELCONTAINEDINSPATIALSTRUCTURE);
  assert.equal(containmentIds.size(), 1);
  assert.equal(containmentIds.get(0), scenario.nextRelation);
  const containment = api.GetLine(model, scenario.nextRelation);
  assert.equal(containment.RelatingStructure.value, scenario.storey);
  assert.deepEqual(containment.RelatedElements.map(member => member.value), [scenario.nextWall]);
  console.log("WebIFC verified independent native wall and containment in the vacant storey");
} finally {
  api.CloseModel(model);
}
