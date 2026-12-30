import assert from "node:assert/strict";
import {createRequire} from "node:module";
import {resolve} from "node:path";
import {Vector2} from "three";
import spec from "./ifc-grid-collinear-cases.json";

const require=createRequire(import.meta.url),library=require(resolve(import.meta.dirname,"🗑️generated/web-ifc-proof/web-ifc-api-node.js"));
const api=new library.IfcAPI();
await api.Init();
const raw=await Bun.file("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official/grid-placement.ifc").text();
const changed=raw.replace(spec.originalPolyline,"#111= IFCPOLYLINE((#103,#3000,#107));\r\n#3000= IFCCARTESIANPOINT((11500.,0.));");
assert.notEqual(changed,raw);
const before=api.OpenModel(new TextEncoder().encode(raw)),after=api.OpenModel(new TextEncoder().encode(changed));
try{
 const original=api.GetAllLines(before);
 assert.equal(api.GetAllLines(after).size(),original.size()+1);
 let unchanged=0;
 for(let i=0;i<original.size();i++){
  const id=original.get(i);
  if(id===111)continue;
  assert.deepEqual(api.GetRawLineData(before,id),api.GetRawLineData(after,id),String(id));
  unchanged++;
 }
 const curve=api.GetRawLineData(after,111);
 assert.equal(curve.type,library.IFCPOLYLINE);
 const points=curve.arguments[0].map((r:{value:number})=>r.value);
 assert.deepEqual(points,[103,3000,107]);
 const [first,mid,last]=points.map((id:number)=>{
  const row=api.GetRawLineData(after,id);
  assert.equal(row.type,library.IFCCARTESIANPOINT);
  const [x,y]=row.arguments[0].map((argument:{value:number})=>Number(argument.value));
  return new Vector2(x,y);
 });
 assert.equal(first.distanceTo(mid)+mid.distanceTo(last),23000);
 assert.equal(first.distanceTo(last)/1000,23);
 assert.equal(mid.clone().sub(first).cross(last.clone().sub(mid)),0);
 console.log(JSON.stringify({reader:"WebIFC and Three.js",unchanged,curve:111,point:3000,lengthMetres:23,sha256:new Bun.CryptoHasher("sha256").update(changed).digest("hex")}));
}finally{api.CloseModel(before);api.CloseModel(after);}
