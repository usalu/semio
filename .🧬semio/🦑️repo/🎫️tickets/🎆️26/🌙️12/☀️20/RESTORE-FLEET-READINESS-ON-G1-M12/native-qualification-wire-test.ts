import assert from "node:assert/strict";
import {createRequire} from "node:module";
import {mkdtemp,readFile,rm,writeFile} from "node:fs/promises";
import {join} from "node:path";
import {nativeSelfCheckV1} from "./🗑️generated/native-gate-candidate.mjs";

const require=createRequire(import.meta.url),Ajv=require("ajv");
const generated=join(import.meta.dir,"🗑️generated");
const schema=JSON.parse(await readFile(join(generated,"native-selfcheck-candidate-schema.json"),"utf8"));
const validate=new Ajv({strict:false}).compile({$ref:"#/definitions/SelfCheck",definitions:schema.definitions});
const fixture=JSON.parse(await readFile(join(import.meta.dir,"native-qualification-wire-cases.json"),"utf8"));
const root=await mkdtemp(join(generated,"wire-"));
try {
 for(const row of fixture){
  const report=JSON.parse(row.json);
  assert.equal(validate(report),row.schema,row.name);
  const executable=join(root,"repo-"+row.name);
  await writeFile(executable,'#!/bin/sh\nprintf \'%s\\n\' "$SELF_REPORT"\nexit "$SELF_EXIT"\n',{mode:0o755});
  const result=await nativeSelfCheckV1(executable,{SELF_REPORT:row.json,SELF_EXIT:String(row.exit)},{gateMs:2000});
  assert.equal(result.ok,row.native,row.name);
  if(result.ok)assert.equal(result.digest,row.digest??null,row.name);
 }
 console.log(JSON.stringify({schema:"Ajv",actualLauncher:"nativeSelfCheckV1",cases:fixture.length}));
}finally{await rm(root,{recursive:true,force:true});}
