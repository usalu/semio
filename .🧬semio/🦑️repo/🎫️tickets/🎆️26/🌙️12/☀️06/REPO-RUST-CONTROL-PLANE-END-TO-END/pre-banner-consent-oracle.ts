import assert from "node:assert/strict";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import expected from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🧪️tests/🚧️consent-blocked/identity-collection.json" with {type:"json"};
import consent from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🧪️tests/🚧️consent-blocked/🔣️.json" with {type:"json"};
const schema={type:"object",additionalProperties:false,required:["version","cases"],properties:{version:{const:1},cases:{type:"array",minItems:4,items:{
 type:"object",additionalProperties:false,required:["case","outcome","identity","identityReads"],properties:{
  case:{type:"integer",minimum:0},outcome:{enum:["ok","denied","timeout"]},identity:{enum:["same","changed","unknown"]},identityReads:{enum:[0,1]}
 }
}}}};
assert.equal(new Ajv().validate(schema,expected),true);
const db=new Database(":memory:");
try{
 db.exec("create table protected(name text primary key); insert into protected values ('Documents'),('Desktop'),('Downloads')");
 const reads=db.query(`select case when ?1='darwin' and ?2 in ('denied','timeout') and exists(
   select 1 from protected where ?3=?4||'/'||name or substr(?3,1,length(?4||'/'||name||'/'))=?4||'/'||name||'/'
  ) then 1 else 0 end as count`);
 for(const row of expected.cases){
  const vector=consent[row.case]!;
  assert.equal(vector.probe.outcome,row.outcome);
  assert.equal(vector.identity,row.identity);
  assert.equal((reads.get(vector.platform,row.outcome,vector.root,vector.home) as {count:number}).count,row.identityReads);
 }
}finally{db.close();}
console.log(JSON.stringify({version:expected.version,cases:expected.cases.length}));
