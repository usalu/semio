const fs = require('node:fs');
const assert = require('node:assert/strict');
const web = require('./🗑️generated/web-ifc-proof/web-ifc-api-node.js');
(async () => {
  const api = new web.IfcAPI(); await api.Init();
  const model = api.OpenModel(new Uint8Array(fs.readFileSync(`${__dirname}/🗑️generated/ifc-door-filled.ifc`)));
  const get = id => api.GetLine(model, id);
  assert.equal(get(34).RelatingBuildingElement.value, 21); assert.equal(get(34).RelatedOpeningElement.value, 33);
  assert.equal(get(46).RelatingOpeningElement.value, 33); assert.equal(get(46).RelatedBuildingElement.value, 45);
  assert.equal(get(45).Name.value, 'Door panel'); assert.equal(get(45).OverallWidth.value, 1); assert.equal(get(45).OverallHeight.value, 1);
  assert.equal(get(37).PlacementRelTo.value, 28); assert.equal(get(40).XDim.value, 1); assert.equal(get(40).YDim.value, 0.05); assert.equal(get(42).Depth.value, 1);
  const ids = api.GetLineIDsWithType(model, web.IFCRELCONTAINEDINSPATIALSTRUCTURE);
  assert.equal(ids.size(), 1); assert.ok(get(ids.get(0)).RelatedElements.some(x => x.value === 45));
  console.log('web-ifc 0.0.81 confirms wall, void, door panel, relative placement and storey containment');
})().catch(error => { console.error(error); process.exitCode = 1; });
