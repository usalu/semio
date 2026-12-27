import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { resolve } from "node:path";

const [base, packageRoot] = process.argv.slice(2);
const { IfcAPI, IFCWALL, IFCALIGNMENT } = createRequire(resolve(packageRoot, "package.json"))("web-ifc");
const fixture = JSON.parse(await readFile(resolve(base, "✏️editor/selection-cases.json"), "utf8"));
const api = new IfcAPI();
await api.Init();
const model = api.OpenModel(await readFile(resolve(base, "📚️examples/🎬️demo/🏗️.ifc")));
assert.ok(model >= 0);
function references(value, out = new Set()) {
  if (Array.isArray(value)) for (const item of value) references(item, out);
  else if (value && typeof value === "object") {
    if (value.type === 5) out.add(value.value);
    else for (const item of Object.values(value)) references(item, out);
  }
  return out;
}
try {
  assert.equal(api.GetModelSchema(model), "IFC4X3_ADD2");
  const wall = api.GetRawLineData(model, fixture.entityId);
  assert.equal(wall.ID, fixture.entityId);
  assert.equal(wall.type, IFCWALL);
  assert.equal(wall.arguments[2].value, fixture.name);
  assert.deepEqual([...references(wall.arguments)].sort((a, b) => a - b), fixture.forward);
  const lines = api.GetAllLines(model);
  const back = [];
  for (let i = 0; i < lines.size(); i++) {
    const line = api.GetRawLineData(model, lines.get(i));
    if (references(line.arguments).has(fixture.entityId)) back.push(line.ID);
  }
  assert.deepEqual(back.sort((a, b) => a - b), fixture.back);
  const alignmentModel = api.OpenModel(await readFile(resolve(base, "🧪️fixtures/official/segmented-reference-curve.ifc")));
  assert.ok(alignmentModel >= 0);
  try {
    const alignment = api.GetRawLineData(alignmentModel, fixture.alignment.entityId);
    assert.equal(alignment.type, IFCALIGNMENT);
    assert.equal(alignment.arguments[0].value, fixture.alignment.globalId);
    assert.equal(`#${alignment.arguments[1].value}`, fixture.alignment.ownerHistory);
  } finally { api.CloseModel(alignmentModel); }
  console.log("WebIFC 0.0.81 validated IFCWALL #16 graph and IFCALIGNMENT #20 inherited values");
} finally {
  api.CloseModel(model);
  api.Dispose();
}
