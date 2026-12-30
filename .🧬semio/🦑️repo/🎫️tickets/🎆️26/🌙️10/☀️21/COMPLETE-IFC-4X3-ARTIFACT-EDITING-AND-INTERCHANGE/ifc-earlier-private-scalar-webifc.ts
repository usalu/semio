import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { createRequire } from "node:module";
import { resolve } from "node:path";
import cases from "./ifc-earlier-private-scalar-cases.json";
import { makeFixture } from "./ifc-earlier-private-label-fixture.ts";

const pkg=resolve(import.meta.dirname,"🗑️generated/web-ifc-proof");
const web=createRequire(resolve(pkg,"package.json"))(resolve(pkg,"web-ifc-api-node.js"));
const api=new web.IfcAPI(); await api.Init();
const initial="IFCLABEL('Reference A')";
const once=(text:string,before:string,after:string)=>{assert.equal(text.split(before).length,2);return text.replace(before,after);};
const hash=(text:string)=>createHash("sha256").update(text).digest("hex");
try {
 for(const edition of cases.editions as ("IFC4"|"IFC2X3")[]) for(const row of cases.cases){
  const source=once(await makeFixture(edition),initial,row.before), edited=once(source,row.before,row.after);
  assert.equal(once(edited,row.after,row.before),source);
  const a=api.OpenModel(Buffer.from(source)),b=api.OpenModel(Buffer.from(edited));
  try{
   assert.equal(api.GetModelSchema(a),edition);assert.equal(api.GetModelSchema(b),edition);
   const p=api.GetLine(a,9001),q=api.GetLine(b,9001),raw=api.GetRawLineData(a,9001),next=api.GetRawLineData(b,9001);
   assert.equal(raw.arguments[2].typecode,web[row.type]);assert.equal(next.arguments[2].typecode,web[row.type]);
   assert.equal(p.NominalValue.value,row.beforeValue);assert.equal(q.NominalValue.value,row.afterValue);
   assert.equal(p.Unit,null);assert.equal(q.Unit,null);
   const set=api.GetLine(a,9002),rel=api.GetLine(a,9003);
   assert.equal(set.HasProperties.length,1);assert.equal(set.HasProperties[0].value,9001);
   assert.equal(rel.RelatedObjects.length,1);assert.equal(rel.RelatedObjects[0].value,edition==="IFC4"?30:17);assert.equal(rel.RelatingPropertyDefinition.value,9002);
   const ids=api.GetAllLines(a),other=api.GetAllLines(b);assert.equal(ids.size(),other.size());
   for(let i=0;i<ids.size();i++){const id=ids.get(i),old=api.GetRawLineData(a,id),current=api.GetRawLineData(b,id);if(id===9001){const expected=structuredClone(old);expected.arguments[2]=current.arguments[2];assert.deepEqual(current,expected);}else assert.deepEqual(current,old);}
   console.log(JSON.stringify({edition,id:row.id,before:hash(source),after:hash(edited),unchangedRecords:ids.size()-1,status:"synthetic-pass"}));
  }finally{api.CloseModel(a);api.CloseModel(b);}
  const shared=once(await makeFixture(edition,"property-shared"),initial,row.before), wrong=once(await makeFixture(edition),initial,row.id==="boolean"?"IFCINTEGER(7)":"IFCBOOLEAN(.T.)");
  for(const [kind,text] of [["property-shared",shared],["wrong-type",wrong]] as const){
   const model=api.OpenModel(Buffer.from(text));try{
    let refs=0;const visit=(v:any):void=>{if(Array.isArray(v)){for(const x of v)visit(x);return;}if(!v||typeof v!=="object")return;if(v.type===web.REF&&v.value===9001)refs++;for(const x of Object.values(v))if(typeof x==="object")visit(x);};
    const ids=api.GetAllLines(model);for(let i=0;i<ids.size();i++)visit(api.GetRawLineData(model,ids.get(i)).arguments);
    const type=api.GetRawLineData(model,9001).arguments[2].typecode;
    if(kind==="property-shared"){assert.equal(refs,2);assert.equal(type,web[row.type]);}else{assert.equal(refs,1);assert.notEqual(type,web[row.type]);}
    console.log(JSON.stringify({edition,id:row.id,kind,refs,hash:hash(text),status:"refusal-condition"}));
   }finally{api.CloseModel(model);}
  }
 }
}finally{api.Dispose();}
