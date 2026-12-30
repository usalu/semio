const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const Ajv = require('ajv');
const read = name => JSON.parse(fs.readFileSync(path.join(__dirname, name), 'utf8'));
const model = read('unit-cube.json');
const ajv = new Ajv({allErrors: true});
const valid = ajv.compile(read('schema.json'));
assert.ok(valid(model), JSON.stringify(valid.errors));
for (const mutate of [m => m.version = 1, m => delete m.solids, m => delete m.loops[0].coedges[0].pcurve]) {
  const invalid = structuredClone(model);
  mutate(invalid);
  assert.equal(valid(invalid), false);
}
const add = (a,b) => a.map((v,i) => v+b[i]);
const scale = (a,t) => a.map(v => v*t);
const dot = (a,b) => a.reduce((s,v,i) => s+v*b[i],0);
const cross = (a,b) => [a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]];
const near = (a,b) => assert.ok(a.length === b.length && a.every((v,i) => Math.abs(v-b[i]) < 1e-9), String(a)+' != '+String(b));
const uses = Array.from(model.edges, () => []);
let volume = 0;
for (const face of model.faces) {
  const surface = model.surfaces[face.surface];
  assert.equal(surface.kind, 'plane');
  const {origin,x,y,z} = surface.frame;
  near(cross(x,y),z);
  const loop = model.loops[face.outer];
  const polygon = [];
  for (let i=0; i<loop.coedges.length; i++) {
    const use = loop.coedges[i], next = loop.coedges[(i+1)%loop.coedges.length];
    const edge = model.edges[use.edge], nextEdge = model.edges[next.edge];
    const start = use.forward ? edge.start : edge.end, end = use.forward ? edge.end : edge.start;
    assert.equal(end, next.forward ? nextEdge.start : nextEdge.end);
    uses[use.edge].push(use.forward);
    polygon.push(model.vertices[start].position);
    const curve = model.curves3[edge.curve], pcurve = model.curves2[use.pcurve];
    assert.equal(curve.kind, 'line'); assert.equal(pcurve.kind, 'line');
    for (let k=0; k<2; k++) {
      const vertex = model.vertices[k ? edge.end : edge.start].position;
      near(add(curve.origin,scale(curve.direction,edge.range[k])),vertex);
      const uv = add(pcurve.origin,scale(pcurve.direction,use.range[k]));
      near(add(origin,add(scale(x,uv[0]),scale(y,uv[1]))),vertex);
    }
  }
  for (let i=1;i+1<polygon.length;i++) volume += dot(polygon[0],cross(polygon[i],polygon[i+1]))/6;
}
for (const pair of uses) assert.deepEqual(pair.slice().sort(), [false,true]);
const summary = Object.fromEntries(['vertices','curves3','curves2','surfaces','edges','loops','faces','shells','solids'].map(k => [k,model[k].length]));
summary.volume = Math.round(volume * 1e9) / 1e9;
const oracle = ajv.compile(read('unit-cube-oracle.schema.json'));
assert.ok(oracle(summary), JSON.stringify(oracle.errors));
console.log(JSON.stringify(summary));
