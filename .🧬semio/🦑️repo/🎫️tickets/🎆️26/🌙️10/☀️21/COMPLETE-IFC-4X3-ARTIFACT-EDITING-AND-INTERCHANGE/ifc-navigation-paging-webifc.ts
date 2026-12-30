/** 🏢 Verifies searchable IFC groups and aggregated storeys independently. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {createRequire} from "node:module";
import {resolve} from "node:path";
import vector from "./ifc-navigation-paging-cases.json";

const dir=resolve(import.meta.dirname,"🗑️generated"), pkg=resolve(dir,"web-ifc-proof");
assert.equal((await Bun.file(resolve(pkg,"package.json")).json()).version,"0.0.81");
const web=createRequire(resolve(pkg,"package.json"))(resolve(pkg,"web-ifc-api-node.js"));
const api=new web.IfcAPI();
await api.Init();
const bytes=new Uint8Array(await Bun.file(resolve(dir,"ifc-navigation-paging-original.ifc")).arrayBuffer());
const model=api.OpenModel(bytes);
try{
  const verified=(type:number,expected:{start:number;total:number},name:string)=>{
    const rows=api.GetLineIDsWithType(model,type);
    const ids=Array.from({length:rows.size()},(_,i)=>rows.get(i) as number);
    assert.deepEqual(ids,Array.from({length:expected.total},(_,i)=>expected.start+i));
    for(const id of ids)assert.equal(api.GetLine(model,id).Name.value,name+id);
    return ids;
  };
  const groups=verified(web.IFCGROUP,vector.search,"Paged group ");
  const storeys=verified(web.IFCBUILDINGSTOREY,vector.spatial,"Paged storey ");
  const relation=api.GetLine(model,30);
  assert.equal(relation.RelatingObject.value,8);
  assert.deepEqual(relation.RelatedObjects.map((ref:{value:number})=>ref.value),storeys);
  assert.equal(api.GetLineType(model,16),web.IFCWALL);
  console.log(JSON.stringify({groups:groups.length,storeys:storeys.length,project:8,wall:16,sha256:createHash("sha256").update(bytes).digest("hex")}));
}finally{api.CloseModel(model);api.Dispose();}
