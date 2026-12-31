'use strict';
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const Ajv = require('ajv');
(async () => {
const { admitTopology, readTopology, MAX_BREP_TOPOLOGY_BYTES } = await import('./topology.mjs');
assert.equal(typeof readTopology, 'function');
assert.equal(MAX_BREP_TOPOLOGY_BYTES, 262144);
const read = name => JSON.parse(fs.readFileSync(path.join(__dirname,name),'utf8'));
const cube = read('unit-cube.json');
const valid = new Ajv().compile(read('schema.json'));
assert.deepEqual(admitTopology(JSON.stringify(cube)), {topologyAdmitted:true,geometryCertified:false});
const cylinder = read('unit-cylinder.json');
assert.ok(valid(cylinder));
assert.deepEqual(admitTopology(JSON.stringify(cylinder)), {topologyAdmitted:true,geometryCertified:false});
for (const name of ['unit-cone.json','unit-torus.json','unit-tetrahedron.json']) { const model=read(name); assert.ok(valid(model)); assert.deepEqual(admitTopology(JSON.stringify(model)), {topologyAdmitted:true,geometryCertified:false}); }
const sphere = read('unit-sphere.json');
assert.ok(valid(sphere));
assert.deepEqual(admitTopology(JSON.stringify(sphere)), {topologyAdmitted:true,geometryCertified:false});
for (const [name,mutate] of [
  ['ordinary zero line', m=>delete m.edges[1].kind],
  ['nonconstant pole', m=>m.curves3[1].direction[0]=1],
  ['wrong pole vertex', m=>m.vertices[0].position[2]=0],
  ['wrong pole geometry', m=>m.curves3[1].origin[2]=1],
  ['regular trim', m=>m.curves2[0].origin[1]=0],
  ['partial trim', m=>m.loops[0].coedges[0].range[1]=Math.PI],
  ['wrong seam trim', m=>m.curves2[1].origin[0]=Math.PI],
  ['wrong seam direction', m=>m.loops[0].coedges[3].forward=true],
  ['missing seam', m=>m.loops[0].coedges.splice(3,1)],
  ['duplicate pole', m=>m.loops[0].coedges.push(structuredClone(m.loops[0].coedges[0]))],
  ['wrong surface', m=>{ delete m.surfaces[0].radius; m.surfaces[0].kind='plane'; }],
]) {
  const model=structuredClone(sphere); mutate(model);
  assert.ok(valid(model), name + ': mutation must remain schema-valid');
  assert.throws(()=>admitTopology(JSON.stringify(model)), name);
}
const reflected = structuredClone(cylinder);
reflected.curves3[0].frame.z[2] = -1;
assert.ok(valid(reflected));
assert.throws(() => admitTopology(JSON.stringify(reflected)), /frame/);
for (const test of read('invalid-topology.json')) {
  const model=structuredClone(cube), parts=test.path.slice(1).split('/'), key=parts.pop();
  const parent=parts.reduce((v,k)=>v[k],model);
  if (test.op === 'replace') parent[key]=test.value;
  else if (test.op === 'append') parent[key].push(test.value);
  else if (test.op === 'reverseLoop') parent[key]=parent[key].reverse().map(c=>({...c,forward:!c.forward}));
  else throw new Error(test.op);
  assert.ok(valid(model), test.name + ': mutation must remain schema-valid');
  assert.throws(()=>admitTopology(JSON.stringify(model)), error=>error.message===test.error, test.name);
}
const disconnected=read('disconnected-shell.json');
assert.ok(valid(disconnected));
assert.throws(()=>admitTopology(JSON.stringify(disconnected)), /shell/);
const shared=read('shared-shell-edges.json');
assert.ok(valid(shared));
assert.throws(()=>admitTopology(JSON.stringify(shared)), /ownership/);
assert.throws(()=>admitTopology(' '.repeat(262145)), /size/);
assert.throws(()=>admitTopology('{'), /json/);
const v1=structuredClone(cube); v1.version=1;
assert.throws(()=>admitTopology(JSON.stringify(v1)), /version/);
console.log('topology: six closed-solid fixtures accepted; invalid graphs and a reflected frame rejected; size, JSON and version rejected');

})().catch(error => { console.error(error); process.exitCode = 1; });
