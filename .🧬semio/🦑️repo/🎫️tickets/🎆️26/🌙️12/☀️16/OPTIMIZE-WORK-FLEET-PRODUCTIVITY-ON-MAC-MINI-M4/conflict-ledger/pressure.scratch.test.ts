import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {mkdirSync,mkdtempSync,readFileSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {conflictHardLimitV1,conflictLimitV1,ledgerTextV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/📣️conflicts/🟦️.ts";
import {runReplicaCommandV1} from "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️16/OPTIMIZE-WORK-FLEET-PRODUCTIVITY-ON-MAC-MINI-M4/conflict-ledger/command-pressure/🟦️.ts";
import {joinV1,seedV1,type ReplicaOptionsV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🟦️.ts";
const temp=(label:string):string=>mkdtempSync(join(tmpdir(),`cli-${label}-`));
const sha=(text:string)=>createHash("sha256").update(text).digest("hex");
const fast={pollMilliseconds:10,scanSeconds:1,debounceMilliseconds:5,persistMilliseconds:0};
type Machine={options:ReplicaOptionsV1};
const machine=(name:string,store:string):Machine=>({options:{worktree:temp(name),storeRoot:store,originId:name,groupId:"g1",...fast}});
let tick=1_700_000_000;
function write(who:Machine,path:string,text:string):void{const file=join(who.options.worktree,...path.split("/"));mkdirSync(dirname(file),{recursive:true});writeFileSync(file,text);utimesSync(file,tick,tick++);}
test("`repo replica conflicts`, `touch` and `status` name a worker whose conflict ledger is under pressure or at the hard limit, in both languages",async()=>{
 const store=temp("store"),a=machine("a",store),b=machine("b",store);
 write(a,".gitignore",".cache/\n.git/\n");
 await seedV1(a.options);await joinV1(b.options);
 const one=(origin:string)=>({path:"x.txt",loserOrigin:origin,loserSha256:sha(origin),loserBytes:1,retrievable:false,winnerOrigin:"a",winnerHlc:"1700000000000-000000-a",winnerOperation:"put" as const,winnerSha256:null,atMs:1});
 for(const [origin,count] of [["r",conflictHardLimitV1],["s",conflictLimitV1+7]] as const){
  mkdirSync(join(store,"v1","origins",origin),{recursive:true});
  writeFileSync(join(store,"v1","origins",origin,"conflicts.json"),ledgerTextV1(origin,[one(origin)],-1,count));
 }
 const run=async(args:string[],language:"en"|"de")=>{
  const lines:string[]=[],notices:string[]=[],result=await runReplicaCommandV1([...args,"--language",language],{root:b.options.worktree,environment:{},signal:new AbortController().signal,write:line=>lines.push(line),notice:line=>notices.push(line)});
  return {code:result.exitCode,lines,text:notices.join("\n")};
 };
 const common=["--worktree",b.options.worktree,"--store",store];
 for(const verb of [["conflicts"],["touch","c.txt"],["status"]]){
  const flags=verb[0]==="touch"?common.slice(0,2):common,english=(await run([...verb,...flags],"en")).text,german=(await run([...verb,...flags],"de")).text;
  expect(english,verb.join(" ")).toContain("conflict ledger of r holds 5000 unacknowledged lost edits (limit 5000)");
  expect(english,verb.join(" ")).toContain("conflict ledger of s holds 1007 unacknowledged lost edits (soft limit 1000, hard limit 5000)");
  expect(german,verb.join(" ")).toContain("Konfliktbuch von r enthält 5000 nicht quittierte");
 }
 expect((await run(["conflicts","--json",...common],"en")).text).not.toContain("conflict ledger of");
});
