import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {lstatSync,mkdirSync,mkdtempSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import {SemioStoreV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔧️tools/🐙️semio/🗄️store/🟦️.ts";
import schema from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔧️tools/🐙️semio/🧬️schema/🔣️.json" with {type:"json"};
import values from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔧️tools/🐙️semio/🧪️tests/action-receipt.json" with {type:"json"};
import arguments_ from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/📋️status/🎬️tasks/🧪️tests/🔣️.json" with {type:"json"};

const db=new Database(":memory:"),scratch=mkdtempSync(join(realpathSync(process.argv[2]!),"receipt-"));
const validate=new Ajv({strict:false}).compile({...schema,$ref:"#/definitions/ActionReceiptRequest"});
const sha=createHash("sha256").update("[]").digest("hex");
assert.equal(schema.definitions.ActionReceiptPolicy.const.emptyOutputsDigest,sha);
const selected=db.query("select json_extract(?1,'$.task') = ?2 and json_extract(?1,'$.key') = ?3 and json_extract(?1,'$.digest') = ?4 and json_array_length(?1,'$.files')=0 and json_extract(?1,'$.version')=1 and (select count(*) from json_each(?1))=5 as matched");
try{
 const store=new SemioStoreV1(scratch),entry=store.entry(values.query.key);
 mkdirSync(dirname(entry),{recursive:true});
 for(const row of values.cases){
  rmSync(entry,{force:true});
  if(row.value!==null)writeFileSync(entry,typeof row.value==="string"?row.value:JSON.stringify(row.value));
  let value:unknown;
  try{value=typeof row.value==="string"?JSON.parse(row.value):row.value;}catch{value=null;}
  const projection=selected.get(JSON.stringify(value),values.query.task,values.query.key,sha) as {matched:number|null};
  assert.equal(projection.matched===1,row.status==="matched",row.name);
  const ahead=lstatSync(entry,{bigint:true,throwIfNoEntry:false});
  assert.equal((await store.actionReceipt(values.query)).status,row.status,row.name);
  const after=lstatSync(entry,{bigint:true,throwIfNoEntry:false});
  assert.equal(after?.ctimeNs,ahead?.ctimeNs,row.name);
  assert.equal(after?.mtimeNs,ahead?.mtimeNs,row.name);
 }
 let controls=0;
 for(const row of arguments_.arguments){
  const task=row.argv.find(word=>word.startsWith("--task="))?.slice(7);
  if(task&&!/^[\x20-\x7e]*$/u.test(task)){
   const query={...values.query,task};
   assert.equal(validate(query),row.native);
   if(row.native)assert.equal((await store.actionReceipt(query)).status,"missing");
   else await assert.rejects(store.actionReceipt(query),/Valid action receipt/);
   controls++;
  }
 }
 console.log(JSON.stringify({entries:values.cases.length,controls}));
}finally{db.close();rmSync(scratch,{recursive:true,force:true});}
