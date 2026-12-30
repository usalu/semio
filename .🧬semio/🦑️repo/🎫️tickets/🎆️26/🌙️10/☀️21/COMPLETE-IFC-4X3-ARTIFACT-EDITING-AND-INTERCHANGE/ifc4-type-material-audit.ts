/** 🛁 Inspect actual IFC4 bath type material ownership through native parser and WebIFC. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {createRequire} from "node:module";
import {resolve} from "node:path";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc"),file=resolve(root,"📐️geometry/🧊️boolean/🧪️tests/official-bath.ifc"),bytes=new Uint8Array(await Bun.file(file).arrayBuffer()),source=new TextDecoder().decode(bytes);
const {decodeIfc4}=await import(resolve(root,"🏅️standards/4️⃣4/🪆️subsets/✳️any/🚪️io/🟦️.ts")),snapshot=decodeIfc4(source),entities=snapshot.entities,byId=new Map(entities.map((x:any)=>[x.id,x]));
const refs=(v:any):bigint[]=>v?.kind==="reference"?[v.value]:v?.kind==="aggregate"?v.value.flatMap(refs):v?.kind==="typedValue"?v.value.items.flatMap(refs):[];
const incoming=(id:bigint)=>entities.flatMap((e:any)=>e.args.flatMap(refs).filter((x:bigint)=>x===id).map(()=>({id:e.id,type:e.name})));
const type=byId.get(214n) as any,rel=byId.get(213n) as any,mat=byId.get(212n) as any;
assert.equal(type.name,"IFCSANITARYTERMINALTYPE");assert.equal(rel.name,"IFCRELASSOCIATESMATERIAL");assert.deepEqual(refs(rel.args[4]),[214n]);assert.deepEqual(refs(rel.args[5]),[212n]);assert.equal(mat.name,"IFCMATERIAL");assert.equal(mat.args[0].value,"Ceramic");assert.deepEqual(incoming(212n),[{id:213n,type:"IFCRELASSOCIATESMATERIAL"}]);assert.deepEqual(incoming(213n),[]);
const assignments=entities.filter((e:any)=>e.name==="IFCRELDEFINESBYTYPE"&&refs(e.args[5]).includes(214n)).map((e:any)=>({id:String(e.id),occurrences:refs(e.args[4]).map(String)}));
const pkg=resolve(import.meta.dirname,"🗑️generated/web-ifc-proof"),web=createRequire(resolve(pkg,"package.json"))(resolve(pkg,"web-ifc-api-node.js")),api=new web.IfcAPI();assert.equal((await Bun.file(resolve(pkg,"package.json")).json()).version,"0.0.81");await api.Init();const model=api.OpenModel(bytes);try{const r=api.GetLine(model,213),m=api.GetLine(model,212);assert.deepEqual(r.RelatedObjects.map((x:any)=>x.value),[214]);assert.equal(r.RelatingMaterial.value,212);assert.equal(m.Name.value,"Ceramic");console.log(JSON.stringify({sha256:createHash("sha256").update(bytes).digest("hex"),owner:{id:214,type:type.name},material:212,relation:213,name:m.Name.value,assignments,materialIncoming:incoming(212n).map(x=>({id:String(x.id),type:x.type})),webifc:"0.0.81"}))}finally{api.CloseModel(model);api.Dispose()}
