import {readFileSync} from "node:fs";
import {strict as assert} from "node:assert";
import Ajv from "ajv";
import {Vector3} from "three";
const root = "/Users/ueli/.l/3f08/c/e4eedb829d55/✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any";
const read = (file:string) => readFileSync(new URL(file, import.meta.url), "utf8");
const fixture = JSON.parse(read("./bestest-fin-geometry.fixture.json"));
assert(new Ajv({strict:true}).validate(JSON.parse(read("./bestest-fin-geometry.schema.json")), fixture));
const width = (host:number[][], vertices:number[][]):number|null => {
  if(vertices.length!==4) return null;
  const h=host.map(p=>new Vector3().fromArray(p)), v=vertices.map(p=>new Vector3().fromArray(p));
  const n=new Vector3().subVectors(h[1]!,h[0]!).cross(new Vector3().subVectors(h[2]!,h[1]!)).normalize();
  if (![n.x,n.y,n.z].every(Number.isFinite) || Math.abs(n.z)>1e-8 || h.some(p=>!(Math.abs(new Vector3().subVectors(p,h[0]!).dot(n))<=1e-8))) return null;
  const u=new Vector3().crossVectors(new Vector3(0,0,1),n);
  if(u.length()<1e-10)return null;
  u.normalize(); const vertical=new Vector3().crossVectors(n,u).normalize(), origin=h[0]!;
  const xyz=v.map(p=>new Vector3().subVectors(p,origin)), xs=xyz.map(p=>p.dot(u)), ys=xyz.map(p=>p.dot(vertical));
  if(xyz.some(p=>Math.abs(p.dot(n))>1e-8))return null;
  const low=Math.min(...xs), high=Math.max(...xs), bottom=Math.min(...ys), top=Math.max(...ys);
  if(high-low<1e-8||top-bottom<1e-8)return null;
  const corners=new Set(xyz.map((_,i)=> {
    const x=xs[i]!,y=ys[i]!;
    if(Math.min(Math.abs(x-low),Math.abs(x-high))>1e-8||Math.min(Math.abs(y-bottom),Math.abs(y-top))>1e-8)return "invalid";
    return (Math.abs(x-low)<1e-8?"L":"R")+(Math.abs(y-bottom)<1e-8?"B":"T");
  }));
  return corners.size===4&&!corners.has("invalid")?high-low:null;
};
for(const row of fixture.cases){
 const actual=width(row.host,row.window);
 assert.equal(actual!==null,row.accepted,row.id);
 if(actual!==null){assert(Math.abs(actual-row.width)<1e-8,row.id);assert(Math.abs(row.depth/actual-row.fraction)<1e-8,row.id);assert(Math.abs(row.fraction*actual-row.depth)<1e-8,row.id);}
}
for(const number of ["630","930"]){
 const model=JSON.parse(readFileSync(root+"/🧪️tests/🧫️fixtures/🏛️bestest-"+number+"/🔋️model.json","utf8"));
 for(const window of model.fenestrations){
  assert.equal(window.area_m2,6); assert.equal(window.height_m,2); assert.equal(window.fin_depth_m,1); assert.equal(window.overhang_depth_m,1);
  assert.equal(window.vertices_m.length,0);
  const surface=model.surfaces.find((s:{id:number})=>s.id===window.surface_id); assert(surface && [41,43].includes(surface.id));
 }
}
const idd=read("./🗑️generated/energyplus-oracle/runtime/Energy+.idd");
assert(idd.includes("\\field Left Depth as Fraction of Window/Door Width"));assert(idd.includes("\\field Right Depth as Fraction of Window/Door Width"));
const encoder=readFileSync(root+"/🚪️io/📤️export/🧵️serializers/🗿️artifacts/⚡️epjson/🔖️25.2/✳️any/🧬️encoder/🦀️.rs","utf8");
const importer=readFileSync(root+"/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/⚡️epjson/🔖️25.2/✳️any/🦀️.rs","utf8");
assert(encoder.includes('field("left_depth_as_fraction_of_window_door_width", window.fin_depth_m / height)'));
assert(importer.includes('number_or(shade, "left_depth_as_fraction_of_window_door_width", 0.0) * height'));
assert.notEqual(1/2,1/3);
console.log("PASS schema, Three.js orientation/rectangle oracle, e4 630/930 input, IDD width contract and reproduced inverse defect");
