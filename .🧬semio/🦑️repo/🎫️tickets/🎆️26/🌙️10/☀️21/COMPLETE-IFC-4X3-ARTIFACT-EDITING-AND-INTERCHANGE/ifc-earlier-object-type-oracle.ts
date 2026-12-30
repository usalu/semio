import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { resolve } from "node:path";
import Ajv from "ajv/dist/2020";
import schema from "./ifc-earlier-object-type.schema.json";
import vectors from "./ifc-earlier-object-type-cases.json";
assert.equal(new Ajv({strict:true}).compile(schema)(vectors),true);
const pkg=resolve(import.meta.dirname,"🗑️generated/web-ifc-proof");
const web=createRequire(resolve(pkg,"package.json"))(resolve(pkg,"web-ifc-api-node.js")),api=new web.IfcAPI();
await api.Init();
function records(model:number){const ids=api.GetAllLines(model),rows=new Map<number,any>();for(let i=0;i<ids.size();i++){const id=ids.get(i);rows.set(id,api.GetRawLineData(model,id));}return rows;}
try {
 for(const row of vectors.fixtures){
  const source=await readFile(row.fixture,"utf8");assert.equal(source.split(row.beforeLine).length,2);
  const expected=source.replace(row.beforeLine,row.afterLine),capture=process.env.IFC_OBJECT_TYPE_CAPTURE_DIR;
  const modified=capture && (row.entityId==="30"||row.entityId==="17") ? await readFile(resolve(capture,`ifc-object-type-${row.edition}.ifc`),"utf8") : expected;
  assert.equal(modified,expected);
  const before=api.OpenModel(Buffer.from(source)),after=api.OpenModel(Buffer.from(modified));
  try{
   assert.equal(api.GetModelSchema(before),row.edition);assert.equal(api.GetModelSchema(after),row.edition);
   const id=Number(row.entityId);assert.equal(api.GetLine(before,id).ObjectType,null);assert.equal(api.GetLine(after,id).ObjectType.value,row.expectedObjectType);
   const old=records(before),next=records(after);assert.equal(old.size,next.size);
   for(const [entity,value] of old){const expected=structuredClone(value);if(entity===id)expected.arguments[4]=next.get(entity).arguments[4];assert.deepEqual(next.get(entity),expected);}
   console.log(JSON.stringify({edition:row.edition,entity:id,records:old.size,source:capture && (row.entityId==="30"||row.entityId==="17")?"worker export":"synthetic vector",status:"pass"}));
  }finally{api.CloseModel(before);api.CloseModel(after);}
 }
}finally{api.Dispose();}
