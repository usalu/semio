'use strict';
const assert=require('node:assert/strict');
const THREE=require('three');
const model=require('../🧬️schema/solid-exchange/unit-cube.json');
const vec=a=>new THREE.Vector3(...a);
function agrees(m){
  for(const f of m.faces){const s=m.surfaces[f.surface];const x=vec(s.frame.x),y=vec(s.frame.y),z=vec(s.frame.z);if(!x.clone().cross(y).equals(z))return false;
    for(const c of m.loops[f.outer].coedges){const e=m.edges[c.edge],g=m.curves3[e.curve],p=m.curves2[c.pcurve];
      for(let i=0;i<2;i++){const xyz=vec(g.origin).addScaledVector(vec(g.direction),e.range[i]);const uv=new THREE.Vector2(...p.origin).addScaledVector(new THREE.Vector2(...p.direction),c.range[i]);const surface=vec(s.frame.origin).addScaledVector(x,uv.x).addScaledVector(y,uv.y);if(!xyz.equals(surface)||!xyz.equals(vec(m.vertices[i?e.end:e.start].position)))return false;}
    }
  }return true;
}
assert.ok(agrees(model));
for(const mutate of [m=>m.curves3[0].direction[0]+=0.25,m=>m.curves2[0].direction[0]+=1,m=>m.surfaces[0].frame.z[2]*=-1]){const bad=structuredClone(model);mutate(bad);assert.equal(agrees(bad),false);}
console.log('box oracle: exact fixture accepted; three hostile geometry mutations rejected');
