const fs = require('node:fs');
const assert = require('node:assert/strict');
const web = require('./🗑️generated/web-ifc-proof/web-ifc-api-node.js');
(async () => {
  const api = new web.IfcAPI(); await api.Init();
  const model = api.OpenModel(new Uint8Array(fs.readFileSync(`${__dirname}/🗑️generated/material-removed.ifc`)));
  assert.equal(api.GetLine(model, 16).Name.value, 'Demo Wall');
  assert.equal(api.GetLine(model, 17).Name.value, 'Architectural concrete');
  assert.equal(api.GetLineIDsWithType(model, web.IFCRELASSOCIATESMATERIAL).size(), 0);
  console.log('web-ifc 0.0.81 confirms wall and material survive and the association is removed');
})().catch(error => { console.error(error); process.exitCode = 1; });
