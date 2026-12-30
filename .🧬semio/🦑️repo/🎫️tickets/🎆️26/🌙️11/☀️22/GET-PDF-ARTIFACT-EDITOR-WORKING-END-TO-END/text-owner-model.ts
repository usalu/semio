import assert from "node:assert/strict";
import { readFileSync,writeFileSync,mkdirSync } from "node:fs";
import { createRequire } from "node:module";
const read=p=>JSON.parse(readFileSync(p,"utf8"));
const data=read(new URL("./text-owner-cases.json",import.meta.url));
const Ajv=createRequire(process.cwd()+"/package.json")("ajv"),validate=new Ajv().compile(read(new URL("./text-owner.schema.json",import.meta.url)));
assert.ok(validate(data),JSON.stringify(validate.errors));
const out=[];
for(const c of data.cases){
 let lease:null|{token:string;target:string}=null,accepted=0;
 for(const s of c.steps){
  if(s.op==="enter")lease={token:s.token,target:s.target};
  else if(s.op==="reset")lease=null;
  else if(s.op==="release"&&lease?.token===s.token)lease=null;
  else if(s.op==="action"&&lease?.token===s.token)accepted++;
 }
 const row={id:c.id,target:lease?.target??null,accepted};out.push(row);
 assert.equal(row.target,c.expected,c.id);assert.equal(row.accepted,c.accepted,c.id);
}
assert.equal(data.revisions[0].slice(0,16),data.revisions[1].slice(0,16));assert.notEqual(data.revisions[0],data.revisions[1]);
mkdirSync(new URL("./🗑️generated/text-window/",import.meta.url),{recursive:true});
writeFileSync(new URL("./🗑️generated/text-window/owner-observed.json",import.meta.url),JSON.stringify(out));
console.log("hypothetical token-guarded owner: "+out.length+" cases passed");
