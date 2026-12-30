/** 🔢 Verifies browser-authored IFC4.3 real values and property ownership with WebIFC. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {createRequire} from "node:module";
import {resolve} from "node:path";
import vector from "./ifc4x3-local-decimal-cases.json";

const generated=resolve(import.meta.dirname,"🗑️generated"), pkg=resolve(generated,"web-ifc-proof");
assert.equal((await Bun.file(resolve(pkg,"package.json")).json()).version,"0.0.81");
const web=createRequire(resolve(pkg,"package.json"))(resolve(pkg,"web-ifc-api-node.js"));
const api=new web.IfcAPI();
await api.Init();
const bytes=async(name:string)=>new Uint8Array(await Bun.file(resolve(generated,name)).arrayBuffer());
const original=await bytes("ifc4x3-local-decimal-original.ifc"),edited=await bytes(process.argv[2]??"ifc4x3-local-decimal-edited.ifc");
const before=api.OpenModel(original),after=api.OpenModel(edited);
try{
  assert.deepEqual(api.GetModelSchema(before),api.GetModelSchema(after));
  const line=(model:number,id:number)=>api.GetLine(model,id);
  const collection=(refs:{value:number}[])=>refs.map(ref=>ref.value);
  const ids=(model:number,type:number)=>{
    const rows=api.GetLineIDsWithType(model,type);
    return Array.from({length:rows.size()},(_,i)=>rows.get(i) as number);
  };
  assert.equal(line(before,17).NominalValue.value,0.25);
  assert.equal(line(before,18).NominalValue,null);
  const created=ids(after,web.IFCPROPERTYSINGLEVALUE).map(id=>line(after,id)).find(row=>row.Name.value===vector.create.name);
  assert.ok(created);
  for(const [row,value] of [[line(after,17),vector.existing.value],[line(after,18),vector.unset.value],[created,vector.create.value]]){
    assert.equal(row.NominalValue.name,"IFCREAL");
    assert.equal(row.NominalValue.value,value);
    assert.equal(row.Unit,null);
  }
  assert.deepEqual(collection(line(after,20).HasProperties),[17,18]);
  assert.deepEqual(collection(line(after,21).RelatedObjects),[16]);
  const set=ids(after,web.IFCPROPERTYSET).map(id=>line(after,id)).find(row=>row.Name.value===vector.create.set);
  assert.ok(set);
  assert.deepEqual(collection(set.HasProperties),[created.expressID]);
  const relation=ids(after,web.IFCRELDEFINESBYPROPERTIES).map(id=>line(after,id)).find(row=>row.RelatingPropertyDefinition.value===set.expressID);
  assert.ok(relation);
  assert.deepEqual(collection(relation.RelatedObjects),[Number(vector.product)]);
  for(const id of [...Array.from({length:16},(_,i)=>i+1),20,21])assert.deepEqual(line(before,id),line(after,id));
  console.log(JSON.stringify({values:[vector.existing.value,vector.unset.value,vector.create.value],unchanged:18,product:16,created:created.expressID,sha256:createHash("sha256").update(edited).digest("hex")}));
}finally{api.CloseModel(before);api.CloseModel(after);api.Dispose();}
