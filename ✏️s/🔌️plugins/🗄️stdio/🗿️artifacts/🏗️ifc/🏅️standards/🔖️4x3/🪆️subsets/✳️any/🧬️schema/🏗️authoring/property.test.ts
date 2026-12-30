import { expect,test } from "bun:test";
import Ajv from "ajv/dist/2020";
import { readFile } from "node:fs/promises";
import cases from "./property-cases.json";
import logical from "./property-logical-cases.json";
import textValues from "./property-text-cases.json";
import schema from "./property.schema.json";
import { parseIfc4x3Step,writeIfc4x3Step } from "../../🚪️io/step.ts";
import { runIfcIoSteps } from "../../🚪️io/control.ts";
import { applyIfcDiff,inverseIfcDiff } from "../🔺️diff/🟦️.ts";
import { createIfc4x3PropertyDiffSteps,type Ifc4x3PropertyAuthoring } from "./property.ts";
import { ifcAttributeDeclarations } from "../📚️catalog/🟦️.ts";
import type { IfcValue } from "../📸️snapshot/🟦️.ts";
const source=async()=>parseIfc4x3Step(await readFile(new URL("../../📚️examples/🎬️demo/🏗️.ifc",import.meta.url),"utf8"));
const input=():Ifc4x3PropertyAuthoring=>({...cases,objectId:BigInt(cases.objectId),value:{type:"IFCLABEL",value:cases.value.value}});
const diff=(snapshot:Awaited<ReturnType<typeof source>>,command:Ifc4x3PropertyAuthoring)=>runIfcIoSteps(createIfc4x3PropertyDiffSteps(snapshot,command),{batchSize:16},"property-authoring");
test("neutral property command is closed and discriminated",()=>{
  const validate=new Ajv({strict:true}).compile(schema);
  expect(validate(cases)).toBe(true);
  expect(validate({...cases,extra:true})).toBe(false);
  expect(validate({...cases,value:{type:"IFCINTEGER",value:"01"}})).toBe(false);
});
test("new set creates one reversible sparse property relation",async()=>{
  const snapshot=await source(),before=structuredClone(snapshot),change=await diff(snapshot,input()),next=applyIfcDiff(snapshot,change);
  expect(change.entities?.added).toHaveLength(3);
  expect(change.entities?.modified??[]).toHaveLength(0);
  expect(snapshot).toEqual(before);
  expect(next.entities.filter(e=>e.name==="IFCPROPERTYSINGLEVALUE")).toHaveLength(1);
  expect(next.entities.filter(e=>e.name==="IFCPROPERTYSET")).toHaveLength(1);
  expect(next.entities.filter(e=>e.name==="IFCRELDEFINESBYPROPERTIES")).toHaveLength(1);
  expect(applyIfcDiff(next,inverseIfcDiff(snapshot,change))).toEqual(snapshot);
  expect(await parseIfc4x3Step(await writeIfc4x3Step(next))).toEqual(next);
});
test("append different typed values to an exclusive existing set with exact undo",async()=>{
  let snapshot=applyIfcDiff(await source(),await diff(await source(),input()));
  for(const [name,value] of [
    ["Count",{type:"IFCINTEGER",value:42n}],
    ["Ratio",{type:"IFCREAL",value:1.25}],
    ["Enabled",{type:"IFCBOOLEAN",value:true}]
  ] as const){
    const command={...input(),propertyName:name,value},change=await diff(snapshot,command),next=applyIfcDiff(snapshot,change);
    expect(change.entities?.added).toHaveLength(1);
    expect(change.entities?.modified).toHaveLength(1);
    expect(applyIfcDiff(next,inverseIfcDiff(snapshot,change))).toEqual(snapshot);
    snapshot=next;
  }
  expect(snapshot.entities.filter(e=>e.name==="IFCPROPERTYSET")).toHaveLength(1);
  expect(snapshot.entities.filter(e=>e.name==="IFCPROPERTYSINGLEVALUE")).toHaveLength(4);
  await expect(diff(snapshot,input())).rejects.toThrow();
});
test("invalid inputs, duplicate GUIDs and shared occurrence sets are refused",async()=>{
  const original=await source();
  await expect(diff(original,{...input(),objectId:8n})).rejects.toThrow();
  await expect(diff(original,{...input(),setName:""})).rejects.toThrow();
  await expect(diff(original,{...input(),guids:{set:input().guids.set,relation:input().guids.set}})).rejects.toThrow();
  await expect(diff(original,{...input(),value:{type:"IFCREAL",value:Infinity}})).rejects.toThrow();
  const created=applyIfcDiff(original,await diff(original,input()));
  const relation=created.entities.find(e=>e.name==="IFCRELDEFINESBYPROPERTIES")!;
  const related=relation.args[4]!;
  if(related.kind!=="aggregate")throw Error("fixture");
  related.value.push({kind:"reference",value:8n});
  await expect(diff(created,{...input(),propertyName:"Other"})).rejects.toThrow();
});
test("authoring scan yields and honors cancellation",async()=>{
  const snapshot=await source(),controller=new AbortController();let reached=false;
  await expect(runIfcIoSteps(createIfc4x3PropertyDiffSteps(snapshot,input()),{batchSize:1,signal:controller.signal,progress:e=>{if(e.phase==="property-authoring"&&e.completed>1){reached=true;controller.abort();}}},"property-authoring")).rejects.toThrow("io.cancelled");
  expect(reached).toBe(true);
});

test("inherited type set collisions and ambiguous type relations refuse",async()=>{
  const base=await source(),created=applyIfcDiff(base,await diff(base,input()));
  const set=created.entities.find(e=>e.name==="IFCPROPERTYSET")!, original=created.entities.findIndex(e=>e.name==="IFCRELDEFINESBYPROPERTIES");
  created.entities.splice(original,1);
  const make=(id:bigint,name:string,fields:Record<string,IfcValue>)=>({id,name,complex:[],args:ifcAttributeDeclarations(name)!.map(field=>fields[field.name]??(field.derived?{kind:"derived" as const}:{kind:"unset" as const}))});
  const type=make(100n,"IFCWALLTYPE",{GlobalId:{kind:"string",value:"0EEEEEEEEEEEEEEEEEEEEE"},HasPropertySets:{kind:"aggregate",value:[{kind:"reference",value:set.id}]},PredefinedType:{kind:"enum",value:"NOTDEFINED"}});
  const relation=make(101n,"IFCRELDEFINESBYTYPE",{GlobalId:{kind:"string",value:"0FFFFFFFFFFFFFFFFFFFFF"},RelatedObjects:{kind:"aggregate",value:[{kind:"reference",value:16n}]},RelatingType:{kind:"reference",value:type.id}});
  created.entities.push(type,relation);
  await expect(diff(created,{...input(),propertyName:"Other"})).rejects.toThrow("property.inherited-set");
  type.args[5]={kind:"unset"};
  created.entities.push({...structuredClone(relation),id:102n});
  await expect(diff(created,{...input(),propertyName:"Other"})).rejects.toThrow("property.type-ownership");
});

test("custom sets cannot claim standard property or quantity namespace",async()=>{
  const snapshot=await source(),validate=new Ajv({strict:true}).compile(schema);
  for(const setName of ["Pset_WallCommon","Qto_WallBaseQuantities"]){
    expect(validate({...cases,setName})).toBe(false);
    await expect(diff(snapshot,{...input(),setName})).rejects.toThrow("property.reserved-set");
  }
});

test("author logical true, false and unknown as distinct reversible IFC nominal values",async()=>{
  const validate=new Ajv({strict:true}).compile(schema);
  const original=await source();
  let snapshot=original;
  const changes=[];
  for(const entry of logical.valid){
    const value={type:"IFCLOGICAL",value:entry.value as "T"|"F"|"U"} as const;
    expect(validate({...cases,value})).toBe(true);
    const change=await diff(snapshot,{...input(),propertyName:"Decision "+entry.value,value});
    const inverse=inverseIfcDiff(snapshot,change);
    const next=applyIfcDiff(snapshot,change);
    expect(await writeIfc4x3Step(next)).toContain(entry.wire);
    changes.push(inverse);
    snapshot=next;
  }
  expect(await parseIfc4x3Step(await writeIfc4x3Step(snapshot))).toEqual(snapshot);
  for(const inverse of changes.reverse()) snapshot=applyIfcDiff(snapshot,inverse);
  expect(snapshot).toEqual(original);
  for(const raw of logical.invalid){
    const value={type:"IFCLOGICAL",value:raw};
    expect(validate({...cases,value})).toBe(false);
    await expect(diff(original,{...input(),value:value as Ifc4x3PropertyAuthoring["value"]})).rejects.toThrow("property.value");
  }
  expect(validate({...cases,value:{type:"IFCBOOLEAN",value:"U"}})).toBe(false);
});

test("author native multiline text and identifiers with declared IFC domains",async()=>{
  const validate=new Ajv({strict:true}).compile(schema);
  const original=await source();
  let snapshot=original;
  const changes=[];
  for(const entry of textValues.valid){
    const value={type:entry.type as "IFCTEXT"|"IFCIDENTIFIER",value:entry.value} as const;
    expect(validate({...cases,value})).toBe(true);
    const change=await diff(snapshot,{...input(),propertyName:entry.name,value});
    const inverse=inverseIfcDiff(snapshot,change);
    const next=applyIfcDiff(snapshot,change);
    const row=next.entities.find(entity=>entity.name==="IFCPROPERTYSINGLEVALUE"&&entity.args[0]?.kind==="string"&&entity.args[0].value===entry.name);
    expect(row?.args[2]).toEqual({kind:"typedValue",value:{name:entry.type,items:[{kind:"string",value:entry.value}]}});
    changes.push(inverse);
    snapshot=next;
  }
  expect(await parseIfc4x3Step(await writeIfc4x3Step(snapshot))).toEqual(snapshot);
  for(const inverse of changes.reverse()) snapshot=applyIfcDiff(snapshot,inverse);
  expect(snapshot).toEqual(original);
  const boundary={type:"IFCIDENTIFIER",value:"🏗".repeat(textValues.identifierWidth)} as const;
  expect(validate({...cases,value:boundary})).toBe(true);
  await expect(diff(original,{...input(),value:boundary})).resolves.toBeDefined();
  const over={...boundary,value:boundary.value+"X"};
  expect(validate({...cases,value:over})).toBe(false);
  await expect(diff(original,{...input(),value:over})).rejects.toThrow("property.identifier-width");
  for(const type of ["IFCTEXT","IFCIDENTIFIER"] as const){
    const value={type,value:textValues.invalidUnicode};
    expect(validate({...cases,value})).toBe(false);
    await expect(diff(original,{...input(),value})).rejects.toThrow("property.text-unicode");
  }
});
