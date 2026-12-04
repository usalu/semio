/** 🗂️ Check the launcher registry revision corpus with Ajv's draft-07 validator. */
import assert from "node:assert/strict";
import {createRequire} from "node:module";
import {readFileSync} from "node:fs";
import {join} from "node:path";

const root=process.env.SEMIO_WORKSPACE_ROOT;
const require=createRequire(join(root,"package.json"));
const Ajv=require("ajv");
const registry=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/🗂️registry");
const read=path=>JSON.parse(readFileSync(join(registry,path),"utf8"));
const validate=new Ajv({strict:false}).compile(read("🧬️schema/🔣️.json"));
const rows=read("🧪️tests/🔣️.json");
for(const row of rows){
 const snapshot=read("🔣️.json");
 if(row.op==="set"||row.op==="remove"){
  const parent=row.path.slice(0,-1).reduce((current,key)=>current[key],snapshot);
  const key=row.path.at(-1);
  if(row.op==="set")parent[key]=row.value;
  else delete parent[key];
 }
 assert.equal(validate(snapshot),row.schema,row.name);
}
console.log("Ajv validated",rows.length,"registry revision cases");
