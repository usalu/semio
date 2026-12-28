import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { readFile } from "node:fs/promises";
import { join } from "node:path";

const generated = join(import.meta.dirname, "🗑️generated");
const vector = JSON.parse(await readFile(join(import.meta.dirname, "ifc-multiple-wall-authoring.json"), "utf8"));
const web = createRequire(import.meta.url)(join(generated, "web-ifc-proof/web-ifc-api-node.js"));
const api = new web.IfcAPI();
await api.Init();
const model = api.OpenModel(await readFile(join(generated, "ifc-spatial-authored.ifc")));
try {
  const line = id => api.GetLine(model, id);
  const containment = line(vector.containment);
  assert.equal(containment.RelatingStructure.value, vector.storey);
  assert.deepEqual(containment.RelatedElements.map(element => element.value), vector.walls);
  assert.deepEqual(vector.walls.map(id => line(id).Name.value), [vector.first.name, vector.second.name]);
  const parentById = new Map();
  const relations = api.GetLineIDsWithType(model, web.IFCRELAGGREGATES);
  for (let index = 0; index < relations.size(); index++) {
    const relation = line(relations.get(index));
    for (const child of relation.RelatedObjects) parentById.set(child.value, relation.RelatingObject.value);
  }
  const path = [vector.storey];
  while (parentById.has(path.at(-1))) {
    assert.ok(path.length <= 4);
    path.push(parentById.get(path.at(-1)));
  }
  assert.deepEqual(path.map(id => line(id).type), [web.IFCBUILDINGSTOREY, web.IFCBUILDING, web.IFCSITE, web.IFCPROJECT]);
  console.log(JSON.stringify({ path: path.reverse(), walls: vector.walls }));
} finally {
  api.CloseModel(model);
  api.Dispose();
}
