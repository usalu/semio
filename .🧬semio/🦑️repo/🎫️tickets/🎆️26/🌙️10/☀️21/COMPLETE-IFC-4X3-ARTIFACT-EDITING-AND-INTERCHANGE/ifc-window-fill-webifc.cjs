const fs = require('node:fs');
const assert = require('node:assert/strict');
const web = require('./🗑️generated/web-ifc-proof/web-ifc-api-node.js');
(async () => {
  const api = new web.IfcAPI(); await api.Init();
  const model = api.OpenModel(new Uint8Array(fs.readFileSync(`${__dirname}/🗑️generated/ifc-window-filled.ifc`)));
  const get = id => api.GetLine(model, id);
  assert.equal(get(34).RelatingBuildingElement.value, 21); assert.equal(get(34).RelatedOpeningElement.value, 33);
  assert.equal(get(50).RelatingOpeningElement.value, 33); assert.equal(get(50).RelatedBuildingElement.value, 49);
  assert.equal(get(49).OverallWidth.value, 1); assert.equal(get(49).OverallHeight.value, 1); assert.equal(get(37).PlacementRelTo.value, 28);
  assert.equal(get(40).XDim.value, 1); assert.equal(get(40).YDim.value, 0.03); assert.equal(get(42).Depth.value, 1);
  assert.equal(get(46).Item.value, 42); assert.equal(get(46).Styles[0].value, 45); assert.equal(get(45).Styles[0].value, 44);
  assert.equal(get(44).Transparency.value, 0.65); assert.equal(get(44).SurfaceColour.value, 43);
  assert.deepEqual([get(43).Red.value, get(43).Green.value, get(43).Blue.value], [0.65, 0.8, 0.9]);
  const ids = api.GetLineIDsWithType(model, web.IFCRELCONTAINEDINSPATIALSTRUCTURE);
  assert.ok(get(ids.get(0)).RelatedElements.some(x => x.value === 49));
  console.log('web-ifc 0.0.81 verifies window fill, panel and direct transparent surface style');
})().catch(error => { console.error(error); process.exitCode = 1; });
