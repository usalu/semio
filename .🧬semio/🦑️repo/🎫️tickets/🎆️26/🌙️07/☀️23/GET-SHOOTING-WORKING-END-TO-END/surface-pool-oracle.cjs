const fs=require('node:fs');
const path=require('node:path');
const assert=require('node:assert/strict');
const Ajv=require('ajv');
const THREE=require('three');
const root=path.join(process.cwd(),'🧰️framework/🔨️modules/🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange');
const read=name=>JSON.parse(fs.readFileSync(path.join(root,name),'utf8'));
const schema=read('schema.json');
const validate=new Ajv().compile({definitions:schema.definitions,$ref:'#/definitions/surface'});
const vector=v=>new THREE.Vector3(...v);
function agrees(s) {
  if (!validate(s)) return false;
  const {origin,x,y,z}=s.frame, a=vector(x), b=vector(y), c=vector(z);
  if (![...origin,...x,...y,...z].every(Number.isFinite) || Math.abs(a.length()-1)>1e-10 || Math.abs(b.length()-1)>1e-10 || Math.abs(c.length()-1)>1e-10 || Math.abs(a.dot(b))>1e-10 || a.clone().cross(b).distanceTo(c)>1e-10) return false;
  if (s.kind==='cone' && !(s.halfAngle>0 && s.halfAngle<Math.PI/2)) return false;
  if (s.kind==='torus' && !(s.majorRadius>s.minorRadius && s.minorRadius>0)) return false;
  const u=0.37,v=0.28;
  const r=s.kind==='cylinder'||s.kind==='sphere'?s.radius:s.kind==='cone'?v*Math.tan(s.halfAngle):s.kind==='torus'?s.majorRadius+s.minorRadius*Math.cos(v):0;
  const height=s.kind==='sphere'?s.radius*Math.sin(v):s.kind==='torus'?s.minorRadius*Math.sin(v):v;
  const radial=s.kind==='sphere'?r*Math.cos(v):r;
  const point=vector(origin).addScaledVector(a,s.kind==='plane'?u:radial*Math.cos(u)).addScaledVector(b,s.kind==='plane'?v:radial*Math.sin(u)).addScaledVector(c,s.kind==='plane'?0:height).sub(vector(origin));
  const axial=point.dot(c), distance=point.clone().addScaledVector(c,-axial).length();
  return s.kind==='plane'?Math.abs(axial)<1e-10:s.kind==='sphere'?Math.abs(point.length()-s.radius)<1e-10:s.kind==='torus'?Math.abs(Math.hypot(distance-s.majorRadius,axial)-s.minorRadius)<1e-10:Math.abs(distance-r)<1e-10;
}
const seen=new Set();
for(const name of ['unit-cube.json','unit-cylinder.json','unit-cone.json','unit-sphere.json','unit-torus.json']) for(const s of read(name).surfaces) {assert.ok(agrees(s),name); seen.add(s.kind);}
assert.deepEqual([...seen].sort(),['cone','cylinder','plane','sphere','torus']);
const bad=structuredClone(read('unit-cylinder.json').surfaces.find(s=>s.kind==='cylinder')); bad.frame.x[0]=2; assert.equal(agrees(bad),false);
if(process.argv[2]) {const payload=JSON.parse(fs.readFileSync(process.argv[2],'utf8')); assert.ok(payload.surfaces.length>0 && payload.surfaces.every(agrees));}
console.log('surface oracle: five fixture kinds and hostile frame passed');
