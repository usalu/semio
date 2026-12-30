const assert=require('node:assert/strict');
const fs=require('node:fs');
const path=require('node:path');
const Ajv=require('ajv');
const THREE=require('three');
const root=path.join(process.cwd(),'🧰️framework/🔨️modules/🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange');
const read=name=>JSON.parse(fs.readFileSync(path.join(root,name),'utf8'));
const valid=new Ajv().compile(read('schema.json'));
const v3=a=>new THREE.Vector3(...a),v2=a=>new THREE.Vector2(...a);
const world=(f,x,y,z=0)=>v3(f.origin).addScaledVector(v3(f.x),x).addScaledVector(v3(f.y),y).addScaledVector(v3(f.z),z);
const curve=(c,t)=>c.kind==='line'?v3(c.origin).addScaledVector(v3(c.direction),t):world(c.frame,c.radius*Math.cos(t),c.radius*Math.sin(t));
const trim=(c,t)=>c.kind==='line'?v2(c.origin).addScaledVector(v2(c.direction),t):v2(c.center).add(new THREE.Vector2(Math.cos(t),Math.sin(t)).multiplyScalar(c.radius));
const surface=(s,p)=>{const u=p.x,v=p.y;if(s.kind==='plane')return world(s.frame,u,v);if(s.kind==='cylinder')return world(s.frame,s.radius*Math.cos(u),s.radius*Math.sin(u),v);if(s.kind==='cone'){const r=v*Math.tan(s.halfAngle);return world(s.frame,r*Math.cos(u),r*Math.sin(u),v);}if(s.kind==='sphere')return world(s.frame,s.radius*Math.cos(v)*Math.cos(u),s.radius*Math.cos(v)*Math.sin(u),s.radius*Math.sin(v));const r=s.majorRadius+s.minorRadius*Math.cos(v);return world(s.frame,r*Math.cos(u),r*Math.sin(u),s.minorRadius*Math.sin(v));};
function agrees(m){if(!valid(m))return false;for(const f of m.faces)for(const id of [f.outer,...f.inners])for(const c of m.loops[id].coedges){const e=m.edges[c.edge];for(const k of [0,0.5,1]){const t=THREE.MathUtils.lerp(e.range[0],e.range[1],k),u=THREE.MathUtils.lerp(c.range[0],c.range[1],k);if(curve(m.curves3[e.curve],t).distanceTo(surface(m.surfaces[f.surface],trim(m.curves2[c.pcurve],u)))>1e-8)return false;}}return true;}
for(const name of ['unit-cube.json','unit-cylinder.json','unit-cone.json','unit-sphere.json','unit-torus.json'])assert.ok(agrees(read(name)),name);
const bad=read('unit-cube.json');bad.curves2[bad.loops[0].coedges[0].pcurve].origin[0]+=0.5;assert.equal(agrees(bad),false);
if(process.argv[2])assert.ok(agrees(JSON.parse(fs.readFileSync(process.argv[2],'utf8'))));
console.log('primitive trim oracle: five fixtures accepted and altered trim rejected');
