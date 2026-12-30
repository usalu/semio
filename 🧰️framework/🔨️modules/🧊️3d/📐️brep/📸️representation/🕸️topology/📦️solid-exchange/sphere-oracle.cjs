'use strict';
const assert=require('node:assert/strict');
const THREE=require('three');
const model=require('../🧬️schema/solid-exchange/unit-sphere.json');
const v=a=>new THREE.Vector3(...a);
function agrees(m){
  const face=m.faces[0], sphere=m.surfaces[face.surface], frame=sphere.frame;
  const center=v(frame.origin), x=v(frame.x), y=v(frame.y), z=v(frame.z);
  if(!x.clone().cross(y).equals(z))return false;
  for(const c of m.loops[face.outer].coedges){
    const e=m.edges[c.edge], curve=m.curves3[e.curve], pc=m.curves2[c.pcurve];
    for(const fraction of [0,0.25,0.5,0.75,1]){
      const t=e.range[0]+fraction*(e.range[1]-e.range[0]);
      const u=pc.origin[0]+pc.direction[0]*t, w=pc.origin[1]+pc.direction[1]*t;
      const surface=center.clone().addScaledVector(x,sphere.radius*Math.cos(w)*Math.cos(u)).addScaledVector(y,sphere.radius*Math.cos(w)*Math.sin(u)).addScaledVector(z,sphere.radius*Math.sin(w));
      const point=curve.kind==='line'?v(curve.origin).addScaledVector(v(curve.direction),t):v(curve.frame.origin).addScaledVector(v(curve.frame.x),curve.radius*Math.cos(t)).addScaledVector(v(curve.frame.y),curve.radius*Math.sin(t));
      if(point.distanceTo(surface)>1e-12)return false;
    }
  }
  return true;
}
assert.ok(agrees(model));
for(const mutate of [m=>m.curves3[0].radius=1.1,m=>m.curves2[1].origin[0]=1,m=>m.surfaces[0].radius=1.1]){const bad=structuredClone(model);mutate(bad);assert.equal(agrees(bad),false);}
console.log('sphere oracle: fixture agrees; three geometry mutations rejected');

const law=require('../🧬️schema/solid-exchange/sphere-cut-law.json');
const a=new THREE.Sphere(v(law.subjectCenter),law.radius), b=new THREE.Sphere(v(law.toolCenter),law.radius);
const axis=b.center.clone().sub(a.center), distance=axis.length(); axis.normalize();
const split=(distance*distance+a.radius*a.radius-b.radius*b.radius)/(2*distance);
const rimCenter=a.center.clone().addScaledVector(axis,split), rimSquared=a.radius*a.radius-split*split;
assert.ok(rimCenter.distanceTo(v(law.rimCenter))<1e-12);
assert.ok(Math.abs(rimSquared-law.rimRadiusSquared)<1e-12);
const h=a.radius-split, overlap=2*Math.PI*h*h*(a.radius-h/3);
const remaining=4*Math.PI*a.radius**3/3-overlap;
const area=2*Math.PI*a.radius*(2*a.radius-h)+2*Math.PI*b.radius*h;
assert.ok(Math.abs(remaining/Math.PI-law.remainingVolumeOverPi)<1e-12);
assert.ok(Math.abs(area/Math.PI-law.boundaryAreaOverPi)<1e-12);
assert.ok(a.containsPoint(v(law.inside))&&!b.containsPoint(v(law.inside)));
assert.ok(a.containsPoint(v(law.removed))&&b.containsPoint(v(law.removed)));
assert.ok(!a.containsPoint(v(law.outside)));
