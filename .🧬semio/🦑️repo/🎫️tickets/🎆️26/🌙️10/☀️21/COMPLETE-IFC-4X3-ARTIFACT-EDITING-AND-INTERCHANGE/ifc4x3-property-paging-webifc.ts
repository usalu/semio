/** 🎚️ Confirms the authored order, membership and native values of a paged IFC4.3 set. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {createRequire} from "node:module";
import {resolve} from "node:path";
import vector from "./ifc4x3-property-paging-cases.json";

const generated=resolve(import.meta.dirname,"🗑️generated"), pkg=resolve(generated,"web-ifc-proof");
assert.equal((await Bun.file(resolve(pkg,"package.json")).json()).version,"0.0.81");
const web=createRequire(resolve(pkg,"package.json"))(resolve(pkg,"web-ifc-api-node.js"));
const api=new web.IfcAPI();
await api.Init();
const bytes=new Uint8Array(await Bun.file(resolve(generated,"ifc4x3-property-paging-original.ifc")).arrayBuffer());
const model=api.OpenModel(bytes);
try{
  const set=api.GetLine(model,20),relation=api.GetLine(model,21);
  const ids=set.HasProperties.map((ref:{value:number})=>ref.value);
  const expected=Array.from({length:vector.total},(_,i)=>vector.start+i);
  assert.deepEqual(ids,expected);
  assert.deepEqual(relation.RelatedObjects.map((ref:{value:number})=>ref.value),[Number(vector.product)]);
  assert.equal(relation.RelatingPropertyDefinition.value,set.expressID);
  for(const [index,id] of expected.entries()){
    const property=api.GetLine(model,id);
    assert.equal(property.Name.value,"Property "+String(index).padStart(3,"0"));
    assert.equal(property.NominalValue.name,"IFCREAL");
    assert.equal(property.NominalValue.value,0.25);
    assert.equal(property.Unit,null);
  }
  console.log(JSON.stringify({properties:ids.length,first:ids[0],last:ids.at(-1),product:vector.product,sha256:createHash("sha256").update(bytes).digest("hex")}));
}finally{api.CloseModel(model);api.Dispose();}
