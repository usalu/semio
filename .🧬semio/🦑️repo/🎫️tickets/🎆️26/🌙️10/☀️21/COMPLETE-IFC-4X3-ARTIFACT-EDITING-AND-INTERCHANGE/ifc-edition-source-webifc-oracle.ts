import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { resolve } from "node:path";
import cases from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/edition-source-cases.json";
const pkg=resolve(import.meta.dirname,"🗑️generated/web-ifc-proof"),web=createRequire(resolve(pkg,"package.json"))(resolve(pkg,"web-ifc-api-node.js"));
const api=new web.IfcAPI();await api.Init();
const read=async(bytes:Uint8Array)=>{
 const model=api.OpenModel(bytes);try{
  const header=api.GetHeaderLine(model,web.FILE_NAME),ids=api.GetAllLines(model),rows=new Map<number,any>();
  for(let i=0;i<ids.size();i++){const id=ids.get(i);rows.set(id,api.GetRawLineData(model,id));}
  return{edition:api.GetModelSchema(model),header,rows};
 }finally{api.CloseModel(model);}
};
try{
 for(const row of cases.cases){
  const before=await read(await readFile(row.fixture)),after=await read(await readFile(resolve(import.meta.dirname,"🗑️generated/edition-source-"+row.edition+".ifc")));
  assert.equal(after.edition,row.edition);assert.equal(before.rows.size,after.rows.size);
  assert.equal(before.header.arguments[0].value,row.originalTitle);assert.equal(after.header.arguments[0].value,cases.title);
  const oldHeader=structuredClone(before.header);oldHeader.arguments[0].value=cases.title;assert.deepEqual(after.header,oldHeader);
  for(const [id,line] of before.rows){const expected=structuredClone(line);if(id===Number(row.id)){assert.equal(expected.arguments[2].value,row.originalName);expected.arguments[2].value=cases.newName;}assert.deepEqual(after.rows.get(id),expected);}
  console.log(JSON.stringify({edition:row.edition,records:before.rows.size,entity:Number(row.id),title:cases.title,name:cases.newName,status:"pass"}));
 }
}finally{api.Dispose();}
