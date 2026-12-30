import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {createRequire} from "node:module";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import cases from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧬️schema/🏗️authoring/property-text-cases.json";

const defaultLibrary=resolve(import.meta.dirname,"🗑️generated/web-ifc-proof");
const ids=(v:any):number[]=>{const out:number[]=[];for(let i=0;i<v.size();i++)out.push(v.get(i));return out};
const ref=(v:any):number=>{assert.equal(v?.type,5,"Expected IFC reference");assert.ok(Number.isSafeInteger(v.value)&&v.value>0);return v.value};

/** 🧾 Independently read the exact two authored properties and their private occurrence relation. */
export async function verifyIfcTextProperties(bytes:Uint8Array,library=defaultLibrary){
 assert.ok(bytes.byteLength>0&&bytes.byteLength<=64*1024*1024,"IFC input exceeds bound");
 const metadata=JSON.parse(await readFile(resolve(library,"package.json"),"utf8"));assert.equal(metadata.version,"0.0.81","Pinned WebIFC version required");
 const web=createRequire(resolve(library,"package.json"))(resolve(library,"web-ifc-api-node.js")),api=new web.IfcAPI();await api.Init();
 let model:number|undefined;
 try{
  model=api.OpenModel(bytes);assert.equal(api.GetModelSchema(model),"IFC4X3_ADD2","Exact IFC schema required");
  const all=api.GetAllLines(model);assert.ok(all.size()<=1_000_000,"IFC line limit exceeded");
  const occurrence=api.GetLine(model,16);assert.equal(occurrence?.type,web.IFCWALL,"Occurrence #16 must be IFCWALL");
  const allSets=ids(api.GetLineIDsWithType(model,web.IFCPROPERTYSET)),sets=allSets.map(id=>api.GetLine(model,id));
  const matching=sets.filter(s=>s?.Name?.value==="ExchangeText");assert.equal(matching.length,1,"Exactly one ExchangeText set required");
  const set=matching[0],setId=set.expressID;
  const relations=ids(api.GetLineIDsWithType(model,web.IFCRELDEFINESBYPROPERTIES)).map(id=>api.GetLine(model,id)).filter(r=>r?.RelatingPropertyDefinition?.type===5&&r.RelatingPropertyDefinition.value===setId);
  assert.equal(relations.length,1,"Set requires one occurrence relationship");
  const related=relations[0].RelatedObjects.map(ref);assert.deepEqual(related,[16],"Set must be private to occurrence #16");
  const types=ids(api.GetLineIDsWithType(model,web.IFCTYPEOBJECT,true)).map(id=>api.GetLine(model,id));
  assert.ok(types.every(t=>!(t.HasPropertySets??[]).some((x:any)=>x.type===5&&x.value===setId)),"Set is also assigned to a type");
  const memberIds=set.HasProperties.map(ref);assert.equal(memberIds.length,2,"Exactly two properties required");assert.equal(new Set(memberIds).size,2,"Distinct property IDs required");
  for(const other of sets)if(other.expressID!==setId)assert.ok((other.HasProperties??[]).every((x:any)=>x.type!==5||!memberIds.includes(x.value)),"Property is shared with another set");
  const members=memberIds.map(id=>api.GetLine(model,id));
  for(const expected of cases.valid){
   const rows=members.filter(p=>p?.Name?.value===expected.name);assert.equal(rows.length,1,"Expected property name must occur once");
   const row=rows[0];assert.equal(row.type,web.IFCPROPERTYSINGLEVALUE,"Single-value property required");assert.equal(row.NominalValue?.name,expected.type,"Declared IFC wrapper mismatch");assert.equal(row.NominalValue?.value,expected.value,"Decoded text mismatch");assert.equal(row.Unit,null,"Unexpected property unit");
  }
  return {parser:"WebIFC 0.0.81",schema:"IFC4X3_ADD2",sha256:createHash("sha256").update(bytes).digest("hex"),occurrenceId:16,setId,propertyIds:memberIds};
 }finally{if(model!==undefined)api.CloseModel(model);api.Dispose()}
}
if(import.meta.main){
 const path=process.argv[2];assert.ok(path,"Provide an IFC file path");
 console.log(JSON.stringify(await verifyIfcTextProperties(await readFile(resolve(path)),process.argv[3]?resolve(process.argv[3]):undefined)));
}
