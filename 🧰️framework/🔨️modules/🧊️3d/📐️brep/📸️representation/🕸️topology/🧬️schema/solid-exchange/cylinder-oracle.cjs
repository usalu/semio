'use strict';
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const Ajv = require('ajv');
const THREE = require('three');
const read = n => JSON.parse(fs.readFileSync(path.join(__dirname,n),'utf8'));
const m=read('unit-cylinder.json');
const valid=new Ajv().compile(read('schema.json'));
assert.ok(valid(m), JSON.stringify(valid.errors));
const v3 = a => new THREE.Vector3(...a), v2 = a => new THREE.Vector2(...a);
const world = (frame,x,y,z=0) => v3(frame.origin).addScaledVector(v3(frame.x),x).addScaledVector(v3(frame.y),y).addScaledVector(v3(frame.z),z);
const curve = (c,t) => c.kind === 'line' ? v3(c.origin).addScaledVector(v3(c.direction),t) : world(c.frame,c.radius*Math.cos(t),c.radius*Math.sin(t));
const pcurve = (c,t) => c.kind === 'line' ? v2(c.origin).addScaledVector(v2(c.direction),t) : v2(c.center).add(new THREE.Vector2(Math.cos(t),Math.sin(t)).multiplyScalar(c.radius));
const surface = (s,p) => s.kind === 'plane' ? world(s.frame,p.x,p.y) : world(s.frame,s.radius*Math.cos(p.x),s.radius*Math.sin(p.x),p.y);
const native=structuredClone(m);
native.edges[2].range=[0,1]; native.curves3[2].direction=[0,0,2];
for (const i of [1,3]) native.loops[2].coedges[i].range=[0,1];
for (const i of [2,4]) native.curves2[i].direction=[0,2];
assert.ok(valid(native), JSON.stringify(valid.errors));
let checked=0, maximum=0;
for (const body of [m,native]) for(const face of body.faces) for(const loopId of [face.outer,...face.inners]) for(const use of body.loops[loopId].coedges) {
  const e=body.edges[use.edge];
  for(const fraction of [0,0.25,0.5,0.75,1]) {
    const t=THREE.MathUtils.lerp(e.range[0],e.range[1],fraction), p=THREE.MathUtils.lerp(use.range[0],use.range[1],fraction);
    maximum=Math.max(maximum,curve(body.curves3[e.curve],t).distanceTo(surface(body.surfaces[face.surface],pcurve(body.curves2[use.pcurve],p)))); checked++;
  }
}
const seam=m.loops[2].coedges.filter(c=>c.edge===2);
assert.equal(seam.length,2); assert.notEqual(seam[0].forward,seam[1].forward); assert.notEqual(seam[0].pcurve,seam[1].pcurve);
assert.equal(checked,60); assert.ok(maximum<1e-12, String(maximum));
console.log(JSON.stringify({samples:checked,seamUses:seam.length,maximumDeviation:maximum}));
