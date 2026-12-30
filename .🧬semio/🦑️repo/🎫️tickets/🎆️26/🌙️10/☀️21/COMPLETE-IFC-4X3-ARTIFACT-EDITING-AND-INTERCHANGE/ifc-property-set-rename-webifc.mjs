import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { createRequire } from "node:module";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { propertySetRenameFixture } from "./ifc-property-set-rename-fixture.mjs";

const directory = import.meta.dirname;
const scalar = JSON.parse(await readFile(join(directory, "ifc-scalar-property-edit.json"), "utf8"));
const scenario = JSON.parse(await readFile(join(directory, "ifc-property-set-rename.json"), "utf8"));
const input = await readFile("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/📚️examples/🎬️demo/🏗️.ifc");
const sha = bytes => createHash("sha256").update(bytes).digest("hex");
assert.equal(sha(input), "4b8830fe56611e804a5469dfe099a6d4a0f40f421d733cfaae8b0311b1c430d0");
const { original, edited } = propertySetRenameFixture(input.toString("utf8"), scalar, scenario);
const web = createRequire(import.meta.url)(join(directory, "🗑️generated/web-ifc-proof/web-ifc-api-node.js"));
const api = new web.IfcAPI();
await api.Init();
const models = [];
try {
  const rows = [];
  for (const [bytes, expected] of [[original, scenario.before], [edited, scenario.after]]) {
    const model = api.OpenModel(bytes);
    assert.ok(model >= 0);
    models.push(model);
    assert.equal(api.GetModelSchema(model), "IFC4X3_ADD2");
    const set = api.GetLine(model, scenario.set), relation = api.GetLine(model, scenario.relation);
    assert.equal(set.type, web.IFCPROPERTYSET);
    assert.equal(set.Name.value, expected);
    assert.deepEqual(set.HasProperties.map(handle => handle.value), scenario.properties);
    assert.equal(relation.type, web.IFCRELDEFINESBYPROPERTIES);
    assert.deepEqual(relation.RelatedObjects.map(handle => handle.value), [scenario.product]);
    assert.equal(relation.RelatingPropertyDefinition.value, scenario.set);
    const ids = api.GetAllLines(model), records = new Map();
    for (let i = 0; i < ids.size(); i++) {
      const id = ids.get(i);
      records.set(id, api.GetRawLineData(model, id));
    }
    rows.push(records);
  }
  assert.deepEqual([...rows[0].keys()], [...rows[1].keys()]);
  const changed = [...rows[0].keys()].filter(id => JSON.stringify(rows[0].get(id)) !== JSON.stringify(rows[1].get(id)));
  assert.deepEqual(changed, [scenario.set]);
  const before = structuredClone(rows[0].get(scenario.set));
  before.arguments[2].value = scenario.after;
  assert.deepEqual(before, rows[1].get(scenario.set));
  console.log(JSON.stringify({ records: rows[0].size, changed, product: scenario.product, set: scenario.set, relation: scenario.relation, properties: scenario.properties, before: scenario.before, after: scenario.after, originalSha256: sha(original), expectedAfterSha256: sha(edited) }));
} finally {
  for (const model of models) api.CloseModel(model);
  api.Dispose();
}
