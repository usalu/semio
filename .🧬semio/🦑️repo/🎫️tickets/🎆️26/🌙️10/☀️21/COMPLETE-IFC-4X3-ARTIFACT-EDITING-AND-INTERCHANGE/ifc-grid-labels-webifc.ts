import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {createRequire} from "node:module";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import cases from "./ifc-grid-axes-cases.json";
import expected from "./ifc-grid-labels-cases.json";
const web=createRequire(import.meta.url)(resolve(import.meta.dirname,"🗑️generated/web-ifc-proof/web-ifc-api-node.js"));
const api=new web.IfcAPI();
const fixture=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official/grid-placement.ifc"),bytes=await readFile(fixture);
assert.equal(createHash("sha256").update(bytes).digest("hex"),cases.sourceSha256);
await api.Init();
const model=api.OpenModel(bytes);
try{
 const grid=api.GetLine(model,cases.product);
 const actual=[...grid.UAxes,...grid.VAxes].map((x:{value:number})=>{
  const axis=api.GetLine(model,x.value);
  assert.equal(axis.type,web.IFCGRIDAXIS);
  return {axis:x.value,curve:axis.AxisCurve.value,tag:axis.AxisTag.value};
 });
 assert.deepEqual(actual,expected);
 console.log(JSON.stringify({axes:actual,sourceSha256:cases.sourceSha256}));
}finally{api.CloseModel(model);}
