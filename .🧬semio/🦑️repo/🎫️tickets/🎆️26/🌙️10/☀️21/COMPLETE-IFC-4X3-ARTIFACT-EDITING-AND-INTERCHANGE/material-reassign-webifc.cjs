const fs = require('node:fs');
const assert = require('node:assert/strict');
const web = require('./🗑️generated/web-ifc-proof/web-ifc-api-node.js');
(async () => {
  const api = new web.IfcAPI(); await api.Init();
  const model = api.OpenModel(new Uint8Array(fs.readFileSync(`${__dirname}/🗑️generated/material-reassigned.ifc`)));
  const relation = api.GetLine(model, 18);
  assert.equal(relation.RelatingMaterial.value, 19);
  assert.deepEqual(relation.RelatedObjects.map(x => x.value), [16]);
  assert.equal(api.GetLine(model, 19).Name.value, 'Replacement stone');
  assert.equal(api.GetLine(model, 17).Name.value, 'Architectural concrete');
  console.log('web-ifc 0.0.81 confirms retained #18, occurrence #16, replacement #19 and original #17');
})().catch(error => { console.error(error); process.exitCode = 1; });
