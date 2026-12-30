import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {createRequire} from "node:module";
import {resolve} from "node:path";
import cases from "./ifc-earlier-private-text-cases.json";
import {makeFixture} from "./ifc-earlier-private-label-fixture.ts";
const pkg=resolve(import.meta.dirname,"🗑️generated/web-ifc-proof"),web=createRequire(resolve(pkg,"package.json"))(resolve(pkg,"web-ifc-api-node.js"));
const api=new web.IfcAPI();await api.Init();
const original="IFCLABEL('Reference A')";
const once=(text:string,before:string,after:string)=>{assert.equal(text.split(before).length,2);return text.replace(before,after);};
const hash=(text:string)=>createHash("sha256").update(text).digest("hex");
try{for(const edition of cases.editions as ("IFC4"|"IFC2X3")[]){
 const source=once(await makeFixture(edition),original,cases.before);
 for(const row of cases.cases){
  const decoded="decoded" in row?row.decoded:row.character!.repeat(row.repeat!);
  const token="step" in row?row.step!:"IFCTEXT('"+decoded+"')";
  assert.equal(Buffer.byteLength(token.slice(9,-2)),row.encodedBytes);
  const output=once(source,cases.before,token);assert.equal(once(output,token,cases.before),source);
  const a=api.OpenModel(Buffer.from(source)),b=api.OpenModel(Buffer.from(output));
  try{
   assert.equal(api.GetModelSchema(b),edition);
   const p=api.GetLine(b,9001),raw=api.GetRawLineData(b,9001);
   assert.equal(raw.arguments[2].typecode,web.IFCTEXT);assert.equal(p.NominalValue.value,decoded);assert.equal(p.Unit,null);
   const set=api.GetLine(b,9002),rel=api.GetLine(b,9003);
   assert.equal(set.HasProperties[0].value,9001);assert.equal(set.HasProperties.length,1);assert.equal(rel.RelatedObjects.length,1);assert.equal(rel.RelatedObjects[0].value,edition==="IFC4"?30:17);assert.equal(rel.RelatingPropertyDefinition.value,9002);
   const ids=api.GetAllLines(a),other=api.GetAllLines(b);assert.equal(ids.size(),other.size());
   for(let i=0;i<ids.size();i++){const id=ids.get(i),old=api.GetRawLineData(a,id),current=api.GetRawLineData(b,id);if(id===9001){const expected=structuredClone(old);expected.arguments[2]=current.arguments[2];assert.deepEqual(current,expected);}else assert.deepEqual(current,old);}
   console.log(JSON.stringify({edition,id:row.id,expected:row.expected,encodedBytes:row.encodedBytes,sha256:hash(output),unchangedRecords:ids.size()-1,status:"synthetic-parsed"}));
  }finally{api.CloseModel(a);api.CloseModel(b);}
 }
 for(const kind of cases.negative){
  const text=kind==="property-shared"?once(await makeFixture(edition,"property-shared"),original,cases.before):await makeFixture(edition);
  const model=api.OpenModel(Buffer.from(text));try{
   let refs=0;const visit=(v:any):void=>{if(Array.isArray(v)){for(const x of v)visit(x);return;}if(!v||typeof v!=="object")return;if(v.type===web.REF&&v.value===9001)refs++;for(const x of Object.values(v))if(typeof x==="object")visit(x);};
   const ids=api.GetAllLines(model);for(let i=0;i<ids.size();i++)visit(api.GetRawLineData(model,ids.get(i)).arguments);
   const type=api.GetRawLineData(model,9001).arguments[2].typecode;
   if(kind==="property-shared"){assert.equal(refs,2);assert.equal(type,web.IFCTEXT);}else{assert.equal(refs,1);assert.notEqual(type,web.IFCTEXT);}
   console.log(JSON.stringify({edition,kind,refs,sha256:hash(text),status:"refusal-condition"}));
  }finally{api.CloseModel(model);}
 }
}}finally{api.Dispose();}
