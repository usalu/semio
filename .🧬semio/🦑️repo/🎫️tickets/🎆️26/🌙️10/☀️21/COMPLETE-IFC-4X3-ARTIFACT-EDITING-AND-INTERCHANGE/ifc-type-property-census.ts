/** 🔎 Verify a retained type-owned property and its consumers with independent WebIFC. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { createRequire } from "node:module";
import { resolve } from "node:path";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc"),pkg=resolve(import.meta.dirname,"🗑️generated/web-ifc-proof");
const fixture=resolve("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🏢️ifc4/🏷️psets/🏷️psets.ifc"),bytes=new Uint8Array(await Bun.file(fixture).arrayBuffer());
assert.equal(createHash("sha256").update(bytes).digest("hex"),"0fc7870a8c2a9a7883836b3e7445c1a11fe0d8c9f12dccce617754c7341d7e78");
const web=createRequire(resolve(pkg,"package.json"))(resolve(pkg,"web-ifc-api-node.js")),api=new web.IfcAPI();assert.equal((await Bun.file(resolve(pkg,"package.json")).json()).version,"0.0.81");await api.Init();const m=api.OpenModel(bytes);
try{
 const all=api.GetAllLines(m),incoming=new Map<number,number[]>();
 for(let i=0;i<all.size();i++){const id=all.get(i),line=api.GetRawLineData(m,id);const visit=(v:any):void=>{if(!v||typeof v!=="object")return;if(Array.isArray(v)){v.forEach(visit);return}if(v.type===5){const x=incoming.get(v.value)??[];x.push(id);incoming.set(v.value,x);return}Object.values(v).forEach(visit)};visit(line.arguments)}
 const type=api.GetLine(m,169),set=api.GetLine(m,168),property=api.GetLine(m,166),relation=api.GetLine(m,901);
 assert.ok(type.HasPropertySets.some((v:any)=>v.value===168));assert.ok(set.HasProperties.some((v:any)=>v.value===166));assert.deepEqual(incoming.get(166),[168]);assert.deepEqual(incoming.get(168),[169]);
 assert.equal(property.Name.value,"Reference");assert.equal(property.NominalValue.value,"W-120");assert.equal(relation.RelatingType.value,169);assert.deepEqual(relation.RelatedObjects.map((v:any)=>v.value),[437,467,488]);
 console.log(JSON.stringify({fixture:fixture.split("/").at(-1),sha256:createHash("sha256").update(bytes).digest("hex"),type:169,set:168,property:166,value:property.NominalValue.value,occurrences:[437,467,488],webifc:"0.0.81"}));
}finally{api.CloseModel(m);api.Dispose()}
const {Ifc4NameOwner}=await import(resolve(root,"🏅️standards/4️⃣4/🪆️subsets/✳️any/🚪️io/name-owner.ts"));const {owner}=Ifc4NameOwner.openSource(new TextDecoder().decode(bytes));
for(const id of [169n,437n]){const rows=await owner.readProperties(owner.revision,id,"census",()=>{}),row=rows.rows.find((x:any)=>x.property===166n);assert.ok(row);assert.equal(row.ownership.kind,"type");assert.equal(row.editable,false);console.log(JSON.stringify({selected:String(id),ownership:row.ownership.kind,editable:row.editable,value:row.value.value}))}
