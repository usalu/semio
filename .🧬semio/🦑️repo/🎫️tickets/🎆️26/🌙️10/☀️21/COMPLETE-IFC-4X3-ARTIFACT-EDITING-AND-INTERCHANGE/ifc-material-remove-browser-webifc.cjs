/** 🧰 Checks a direct material removal in the browser's IFC export. */
const assert = require("node:assert/strict");
const { readFileSync } = require("node:fs");
const { join } = require("node:path");
const plan = require("./ifc-material-remove-browser.json");
const web = require("./🗑️generated/web-ifc-proof/web-ifc-api-node.js");

async function validate() {
  const file = process.argv[2] ?? join(__dirname, "🗑️generated/ifc-material-remove-browser.ifc");
  const api = new web.IfcAPI();
  await api.Init();
  const model = api.OpenModel(new Uint8Array(readFileSync(file)));
  assert.ok(model >= 0);
  try {
    assert.equal(api.GetLineIDsWithType(model, web.IFCRELASSOCIATESMATERIAL).size(), 0);
    assert.deepEqual(Array.from({ length: 2 }, (_, index) => api.GetLineIDsWithType(model, web.IFCWALL).get(index)), [plan.product, plan.adjacentProduct]);
    assert.equal(api.GetLine(model, plan.material).Name.value, plan.materialName);
    console.log(JSON.stringify({ removedAssociation: plan.association, products: [plan.product, plan.adjacentProduct], retainedMaterial: plan.material }));
  } finally {
    api.CloseModel(model);
  }
}

validate().catch(error => {
  console.error(error);
  process.exitCode = 1;
});
