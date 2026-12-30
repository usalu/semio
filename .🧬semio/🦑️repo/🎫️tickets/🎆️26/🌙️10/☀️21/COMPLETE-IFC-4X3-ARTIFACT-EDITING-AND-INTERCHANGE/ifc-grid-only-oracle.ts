import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {createRequire} from "node:module";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import cases from "./ifc-grid-axes-cases.json";
const web=createRequire(import.meta.url)(resolve(import.meta.dirname,"🗑️generated/web-ifc-proof/web-ifc-api-node.js"));
const api=new web.IfcAPI();
const file=resolve(process.argv[2]??resolve(import.meta.dirname,"🗑️generated/ifc-grid-only-native.ifc"));
const bytes=await readFile(file);
await api.Init();
const model=api.OpenModel(bytes);
try{
 const grid=api.GetLine(model,cases.product);
 assert.equal(grid.type,web.IFCGRID);
 const roster=[...grid.UAxes,...grid.VAxes].map((x:{value:number})=>x.value);
 assert.deepEqual(roster,cases.axisIds);
 assert.deepEqual(roster.map((id:number)=>api.GetLine(model,id).AxisCurve.value),cases.segments.map(x=>x.item));
 let products=0;
 for(const type of [web.IFCCOLUMN,web.IFCBEAM]){
  const ids=api.GetLineIDsWithType(model,type);
  products+=ids.size();
  for(let i=0;i<ids.size();i++)assert.equal(api.GetLine(model,ids.get(i)).Representation,null);
 }
 assert.equal(products,35);
 console.log(JSON.stringify({sha256:createHash("sha256").update(bytes).digest("hex"),grid:cases.product,curves:roster.length,unrepresentedProducts:products}));
}finally{api.CloseModel(model);}
