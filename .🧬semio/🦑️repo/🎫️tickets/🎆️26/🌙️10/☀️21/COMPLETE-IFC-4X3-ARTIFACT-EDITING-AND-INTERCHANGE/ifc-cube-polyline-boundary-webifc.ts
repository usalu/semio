/** 🔬 Independently reads the retained cube trim through WebIFC 0.0.81. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {createRequire} from "node:module";
import {resolve} from "node:path";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";
import witness from "./ifc-cube-polyline-boundary.json";

const source=await Bun.file(resolve(root,"🧪️fixtures/official/cube-advanced-brep.ifc")).bytes();
assert.equal(createHash("sha256").update(source).digest("hex"),witness.fixtureSha256);
const pkg=resolve(import.meta.dirname,"🗑️generated/web-ifc-proof");
assert.equal((await Bun.file(resolve(pkg,"package.json")).json()).version,"0.0.81");
const web=createRequire(resolve(pkg,"package.json"))(resolve(pkg,"web-ifc-api-node.js"));
const api=new web.IfcAPI();
await api.Init();
const model=api.OpenModel(source);
const independent=new Map<number,number>();
try{
  const get=(id:number)=>api.GetLine(model,id);
  const brep=get(witness.brep);
  assert.equal(brep.type,web.IFCADVANCEDBREP);
  for(const faceRef of get(brep.Outer.value).CfsFaces){
    for(const boundRef of get(faceRef.value).Bounds){
      for(const orientedRef of get(get(boundRef.value).Bound.value).EdgeList){
        const edge=get(get(orientedRef.value).EdgeElement.value);
        const curve=get(edge.EdgeGeometry.value);
        if(curve.type!==web.IFCPOLYLINE)continue;
        const coordinates=(ref:{value:number})=>get(ref.value).Coordinates.length;
        const vertex=(ref:{value:number})=>coordinates(get(ref.value).VertexGeometry);
        const dims=curve.Points.map(coordinates);
        if(dims.every((dimension:number)=>dimension===2)&&vertex(edge.EdgeStart)===3&&vertex(edge.EdgeEnd)===3)independent.set(edge.expressID,curve.expressID);
      }
    }
  }
}finally{api.CloseModel(model);api.Dispose();}
const byEdge=(a:{edge:number},b:{edge:number})=>a.edge-b.edge;
const chains=[...independent].map(([edge,curve])=>({edge,curve})).sort(byEdge);
assert.deepEqual(chains,witness.chains);
console.log(JSON.stringify({version:"0.0.81",...witness,chains}));
