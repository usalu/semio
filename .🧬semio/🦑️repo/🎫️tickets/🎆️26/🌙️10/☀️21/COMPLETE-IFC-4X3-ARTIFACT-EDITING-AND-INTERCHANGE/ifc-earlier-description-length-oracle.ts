import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { resolve } from "node:path";
import Ajv from "ajv/dist/2020";
import schema from "./ifc-earlier-description-length.schema.json";
import rows from "./ifc-earlier-description-cases.json";
import lengths from "./ifc-earlier-description-length-cases.json";
assert.equal(new Ajv({strict:true}).compile(schema)(lengths),true);
const pkg=resolve(import.meta.dirname,"🗑️generated/web-ifc-proof"),web=createRequire(resolve(pkg,"package.json"))(resolve(pkg,"web-ifc-api-node.js"));
const api=new web.IfcAPI();await api.Init();
try {
 for(const row of rows.cases){
  const source=await readFile(row.fixture,"utf8");
  for(const vector of lengths.cases.filter(item=>item.accept)){
   const value=vector.character.repeat(vector.repeat)+vector.suffix;
   const payload=value.replaceAll("'","''");
   assert.equal(Buffer.byteLength(payload),vector.encodedPayloadBytes);
   assert.equal(vector.encodedPayloadBytes,lengths.limit);
   const replacement=row.afterLine.replace("'"+row.after+"'","'"+payload+"'");
   const model=api.OpenModel(Buffer.from(source.replace(row.beforeLine,replacement)));
   try {
    assert.equal(api.GetModelSchema(model),row.edition);
    assert.equal(api.GetLine(model,Number(row.entityId)).Description.value,value);
    console.log(JSON.stringify({edition:row.edition,case:vector.id,encodedBytes:vector.encodedPayloadBytes,status:"pass"}));
   } finally {api.CloseModel(model);}
  }
 }
} finally {api.Dispose();}
