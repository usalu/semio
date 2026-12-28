import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { readFile } from "node:fs/promises";
import { join } from "node:path";

const generated = join(import.meta.dirname, "🗑️generated");
const vector = JSON.parse(await readFile(join(import.meta.dirname, "ifc-property-browser-values.json"), "utf8"));
const web = createRequire(import.meta.url)(join(generated, "web-ifc-proof/web-ifc-api-node.js"));
const api = new web.IfcAPI();
await api.Init();
const model = api.OpenModel(await readFile(join(generated, "ifc-property-authored.ifc")));
try {
  const line = id => api.GetLine(model, id);
  const relations = api.GetLineIDsWithType(model, web.IFCRELDEFINESBYPROPERTIES);
  assert.equal(relations.size(), 1);
  const relation = line(relations.get(0));
  assert.deepEqual(relation.RelatedObjects.map(object => object.value), [vector.object]);
  const set = line(relation.RelatingPropertyDefinition.value);
  assert.equal(set.Name.value, vector.set);
  const members = set.HasProperties.map(handle => line(handle.value));
  assert.equal(members.length, vector.properties.length);
  const values = new Map(members.map(member => [member.Name.value, member.NominalValue]));
  for (const { name, type, value } of vector.properties) {
    assert.equal(values.get(name).name, type);
    assert.equal(values.get(name).value, value);
  }
  console.log(JSON.stringify({ relation: relation.expressID, object: vector.object, set: set.expressID, members: members.map(member => member.expressID) }));
} finally {
  api.CloseModel(model);
  api.Dispose();
}
