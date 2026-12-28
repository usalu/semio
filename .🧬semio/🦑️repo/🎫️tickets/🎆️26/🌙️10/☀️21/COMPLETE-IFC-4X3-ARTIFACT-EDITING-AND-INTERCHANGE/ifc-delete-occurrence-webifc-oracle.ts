import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any"),pkg=resolve(import.meta.dirname,"🗑️generated/web-ifc-proof");
const web=createRequire(resolve(pkg,"package.json"))(resolve(pkg,"web-ifc-api-node.js"));
const {parseIfc4x3Step,writeIfc4x3Step}=await import(pathToFileURL(resolve(root,"🚪️io/step.ts")).href);
const {applyIfcDiff,inverseIfcDiff}=await import(pathToFileURL(resolve(root,"🧬️schema/🔺️diff/🟦️.ts")).href);
const {ifcAttributeDeclarations}=await import(pathToFileURL(resolve(root,"🧬️schema/📚️catalog/🟦️.ts")).href);
const {createIfc4x3WallDiff}=await import(pathToFileURL(resolve(root,"🧬️schema/🏗️authoring/wall.ts")).href);
const {duplicateIfc4x3WallDiff}=await import(pathToFileURL(resolve(root,"🧪️prototype/duplicate-wall.ts")).href);
const {deleteIfc4x3OccurrenceDiff}=await import(pathToFileURL(resolve(root,"🧪️prototype/delete-occurrence.ts")).href);
const wallCases=JSON.parse(await readFile(resolve(root,"🧬️schema/🏗️authoring/wall-cases.json"),"utf8"));
const blank=await parseIfc4x3Step(await readFile(resolve(root,"✏️editor/blank.ifc"),"utf8"));
let original=applyIfcDiff(blank,createIfc4x3WallDiff(blank,{...wallCases,firstId:BigInt(wallCases.firstId)}));
const target=original.entities.find((e:any)=>e.name==="IFCWALL").id;
original=applyIfcDiff(original,await duplicateIfc4x3WallDiff(original,{wallId:target,guid:"0ZZZZZZZZZZZZZZZZZZZZZ",offset:{x:2,y:1}}));
const other=original.entities.find((e:any)=>e.name==="IFCWALL"&&e.id!==target).id;
const ref=(value:bigint)=>({kind:"reference",value}),text=(value:string)=>({kind:"string",value}),list=(ids:bigint[])=>({kind:"aggregate",value:ids.map(ref)}),gid=(c:string)=>"0"+c.repeat(21);
const entity=(id:bigint,name:string,fields:any)=>({id,name,complex:[],args:ifcAttributeDeclarations(name).map((field:any)=>fields[field.name]??(field.derived?{kind:"derived"}:{kind:"unset"}))});
original.entities.push(entity(1000n,"IFCPROPERTYSINGLEVALUE",{Name:text("Value"),NominalValue:{kind:"typedValue",value:{name:"IFCLABEL",items:[text("A")]}}}));
original.entities.push(entity(1001n,"IFCPROPERTYSET",{GlobalId:text(gid("A")),Name:text("Custom"),HasProperties:list([1000n])}));
original.entities.push(entity(1002n,"IFCRELDEFINESBYPROPERTIES",{GlobalId:text(gid("B")),RelatedObjects:list([target,other]),RelatingPropertyDefinition:ref(1001n)}));
original.entities.push(entity(1003n,"IFCWALLTYPE",{GlobalId:text(gid("C")),PredefinedType:{kind:"enum",value:"NOTDEFINED"}}));
original.entities.push(entity(1004n,"IFCRELDEFINESBYTYPE",{GlobalId:text(gid("D")),RelatedObjects:list([target,other]),RelatingType:ref(1003n)}));
original.entities.push(entity(1005n,"IFCMATERIAL",{Name:text("Material")}));
original.entities.push(entity(1006n,"IFCRELASSOCIATESMATERIAL",{GlobalId:text(gid("E")),RelatedObjects:list([target,other]),RelatingMaterial:ref(1005n)}));
const change=await deleteIfc4x3OccurrenceDiff(original,target),next=applyIfcDiff(original,change),undo=applyIfcDiff(next,inverseIfcDiff(original,change));
assert.deepEqual(undo,original);
const secondChange=await deleteIfc4x3OccurrenceDiff(next,other),empty=applyIfcDiff(next,secondChange);
const api=new web.IfcAPI();await api.Init();
const read=async(snapshot:any)=>{
 const model=api.OpenModel(Buffer.from(await writeIfc4x3Step(snapshot)));
 try{
  assert.equal(api.GetModelSchema(model),"IFC4X3_ADD2");const ids=api.GetAllLines(model),rows=new Map<number,any>();
  for(let i=0;i<ids.size();i++){const id=ids.get(i);rows.set(id,api.GetRawLineData(model,id));}
  for(const row of rows.values()){const visit=(value:any):void=>{if(Array.isArray(value)){for(const item of value)visit(item);}else if(value&&typeof value==="object"){if(value.type===5)assert.ok(rows.has(value.value),"dangling #"+value.value);for(const item of Object.values(value))visit(item);}};visit(row.arguments);}
  return rows;
 }finally{api.CloseModel(model);}
};
try{
 const before=await read(original),after=await read(next),last=await read(empty),restored=await read(undo);
 assert.deepEqual(restored,before);assert.equal(after.has(Number(target)),false);assert.equal(after.has(Number(other)),true);
 const modified=new Set(change.entities.modified.map((entry:any)=>Number(entry.id)));
 for(const [id,line] of before){if(id===Number(target))continue;const current=after.get(id);assert.ok(current);if(modified.has(id)){const expected=structuredClone(line);expected.arguments[4]=expected.arguments[4].filter((value:any)=>value.value!==Number(target));assert.deepEqual(current,expected);}else assert.deepEqual(current,line);}
 for(const id of [1001,1003,1005]){assert.equal(after.has(id),true);assert.equal(last.has(id),true);}
 for(const id of [1002,1004,1006]){assert.equal(after.has(id),true);assert.equal(last.has(id),false);}
 assert.equal(last.has(Number(other)),false);
 console.log(JSON.stringify({before:before.size,after:after.size,last:last.size,target:Number(target),other:Number(other),modified:[...modified],status:"pass"}));
}finally{api.Dispose();}
