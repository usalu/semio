import {readFileSync,mkdirSync,writeFileSync,rmSync} from "node:fs";
import {resolve,dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import {spawnSync} from "node:child_process";
import Ajv from "ajv";

const here=dirname(fileURLToPath(import.meta.url)),cases=JSON.parse(readFileSync(join(here,"sync-switch-cases.json"),"utf8"));
const schema=JSON.parse(readFileSync(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧬️schema/🔣️.json"),"utf8")).definitions.SyncSwitch;
const validate=new Ajv({strict:false}).compile(schema),base=join(here,"🗑️generated","sync-switch-cases");
let failures=0;
for(const [index,row] of cases.entries()){
 const root=join(base,String(index)),local=join(root,"tree",".cache","f"),store=join(root,"store"),file=join(local,"sync.json");
 rmSync(root,{recursive:true,force:true});mkdirSync(local,{recursive:true});mkdirSync(store,{recursive:true});
 writeFileSync(join(local,"machine.json"),JSON.stringify({version:1,originId:"test-origin",groupId:"test",storeRoot:store,key:"0".repeat(32)}));
 if(row.kind==="file")writeFileSync(file,row.text);else if(row.kind==="directory")mkdirSync(file);
 let reference=row.kind==="missing";
 if(row.kind==="file"){try{const value=JSON.parse(row.text);reference=validate(value)&&value.enabled===true;}catch{reference=false;}}
 if(reference!==row.expected)throw Error(row.name+": fixture differs from Ajv");
 const run=spawnSync("repo",["replica","status","--json","--worktree",join(root,"tree")],{encoding:"utf8",timeout:30000});
 if(run.status!==0)throw Error(row.name+": "+run.stderr);
 const actual=JSON.parse(run.stdout).sync;
 console.log(row.name,actual===row.expected?"pass":"FAIL",JSON.stringify({actual,expected:row.expected}));
 if(actual!==row.expected)failures++;
}
if(failures)process.exitCode=1;
