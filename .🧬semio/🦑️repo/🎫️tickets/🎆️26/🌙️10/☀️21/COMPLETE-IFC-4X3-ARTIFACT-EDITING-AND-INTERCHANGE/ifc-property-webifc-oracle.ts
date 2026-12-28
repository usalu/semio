import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any");
const pkg=resolve(import.meta.dirname,"🗑️generated/web-ifc-proof");
const {IfcAPI,IFCLABEL,IFCINTEGER,IFCREAL,IFCBOOLEAN,IFCPROPERTYSINGLEVALUE,IFCPROPERTYSET,IFCRELDEFINESBYPROPERTIES}=createRequire(resolve(pkg,"package.json"))(resolve(pkg,"web-ifc-api-node.js"));
const {parseIfc4x3Step,writeIfc4x3Step}=await import(pathToFileURL(resolve(root,"🚪️io/step.ts")).href);
const {applyIfcDiff}=await import(pathToFileURL(resolve(root,"🧬️schema/🔺️diff/🟦️.ts")).href);
const {runIfcIoSteps}=await import(pathToFileURL(resolve(root,"🚪️io/control.ts")).href);
const {createIfc4x3PropertyDiffSteps}=await import(pathToFileURL(resolve(root,"🧬️schema/🏗️authoring/property.ts")).href);
let snapshot=await parseIfc4x3Step(await readFile(resolve(root,"📚️examples/🎬️demo/🏗️.ifc"),"utf8"));
const command={objectId:16n,setName:"CustomProperties",propertyName:"Mark",value:{type:"IFCLABEL",value:"North"},guids:{set:"0CCCCCCCCCCCCCCCCCCCCC",relation:"0DDDDDDDDDDDDDDDDDDDDD"}};
for(const [propertyName,value] of [["Mark",{type:"IFCLABEL",value:"North"}],["Count",{type:"IFCINTEGER",value:42n}],["Ratio",{type:"IFCREAL",value:1.25}],["Enabled",{type:"IFCBOOLEAN",value:true}]] as const) {
 const change=await runIfcIoSteps(createIfc4x3PropertyDiffSteps(snapshot,{...command,propertyName,value}),{batchSize:128},"property");snapshot=applyIfcDiff(snapshot,change);
}
const api=new IfcAPI();await api.Init();const model=api.OpenModel(Buffer.from(await writeIfc4x3Step(snapshot)));
assert.ok(model>=0);try{
 const lines=Array.from({length:6},(_,i)=>api.GetRawLineData(model,17+i));
 assert.equal(api.GetModelSchema(model),"IFC4X3_ADD2");
 assert.deepEqual(lines.map(line=>line.type),[IFCPROPERTYSINGLEVALUE,IFCPROPERTYSET,IFCRELDEFINESBYPROPERTIES,IFCPROPERTYSINGLEVALUE,IFCPROPERTYSINGLEVALUE,IFCPROPERTYSINGLEVALUE]);
 assert.equal(lines[1].arguments[2].value,"CustomProperties");
 assert.deepEqual(lines[1].arguments[4].map((value:any)=>value.value),[17,20,21,22]);
 assert.deepEqual(lines[2].arguments[4].map((value:any)=>value.value),[16]);
 assert.equal(lines[2].arguments[5].value,18);
 for(const [index,name,type,value] of [[0,"Mark",IFCLABEL,"North"],[3,"Count",IFCINTEGER,42],[4,"Ratio",IFCREAL,"1.25"],[5,"Enabled",IFCBOOLEAN,true]] as const){
  assert.equal(lines[index].arguments[0].value,name);
  assert.equal(lines[index].arguments[2].typecode,type);
  assert.equal(lines[index].arguments[2].value,value);
 }
 console.log(JSON.stringify({schema:api.GetModelSchema(model),set:18,relation:19,object:16,properties:[17,20,21,22],types:["IFCLABEL","IFCINTEGER","IFCREAL","IFCBOOLEAN"],status:"pass"}));
}finally{api.CloseModel(model);api.Dispose();}
