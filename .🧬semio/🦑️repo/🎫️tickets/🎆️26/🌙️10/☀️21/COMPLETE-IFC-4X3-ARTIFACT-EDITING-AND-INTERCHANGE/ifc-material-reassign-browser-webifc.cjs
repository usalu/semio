/** 🧱 Checks the parsed reassignment in an IFC file exported by the browser. */
const assert = require("node:assert/strict");
const { readFileSync } = require("node:fs");
const { join } = require("node:path");
const plan = require("./ifc-material-reassign-browser.json");
const web = require("./🗑️generated/web-ifc-proof/web-ifc-api-node.js");

async function validate() {
  const file = process.argv[2] ?? join(__dirname, "🗑️generated/ifc-material-reassign-browser.ifc");
  const api = new web.IfcAPI();
  await api.Init();
  const model = api.OpenModel(new Uint8Array(readFileSync(file)));
  assert.ok(model >= 0);
  try {
    const relation = api.GetLine(model, plan.association);
    assert.deepEqual(relation.RelatedObjects.map(member => member.value), [plan.product]);
    assert.equal(relation.RelatingMaterial.value, plan.nextMaterial);
    assert.equal(api.GetLine(model, plan.originalMaterial).Name.value, plan.originalName);
    assert.equal(api.GetLine(model, plan.nextMaterial).Name.value, plan.nextName);
    assert.equal(api.GetLineIDsWithType(model, web.IFCRELASSOCIATESMATERIAL).size(), 1);
    console.log(JSON.stringify({ retainedAssociation: plan.association, product: plan.product, oldMaterial: plan.originalName, newMaterial: plan.nextName }));
  } finally {
    api.CloseModel(model);
  }
}

validate().catch(error => {
  console.error(error);
  process.exitCode = 1;
});
