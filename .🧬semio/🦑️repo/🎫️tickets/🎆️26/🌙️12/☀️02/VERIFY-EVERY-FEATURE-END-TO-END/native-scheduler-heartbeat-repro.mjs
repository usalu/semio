import assert from "node:assert/strict";
import { mkdir, mkdtemp } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { Database } from "bun:sqlite";
const { SCHEDULER_POLICY_V1 } = await import("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗓️scheduler/🟦️.ts");
const { createFileSchedulerStoreV1 } = await import("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗓️scheduler/💾️store/🟦️.ts");
const { runScheduledV1 } = await import("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗓️scheduler/🎟️ticket/🟦️.ts");
const base=fileURLToPath(new URL("./🗑️generated/",import.meta.url));
await mkdir(base,{recursive:true});
const policy={...SCHEDULER_POLICY_V1,pollMs:10,heartbeatTimeoutMs:400};
const db=new Database(":memory:");
db.exec("CREATE TABLE events(kind TEXT, type TEXT, clock INTEGER)");
for(const kind of ["async","sync"]) {
 const directory=await mkdtemp(base+"scheduler-repro-"),events=[];
 const store=createFileSchedulerStoreV1(directory,policy,{host:()=>({budgetMegabytes:100000}),onEvents:rows=>events.push(...rows)});
 const request={id:kind,agent:kind,workspace:"fixture",class:"compile",priority:"agent",depth:0,key:kind,estimate:{class:"phase:compile",floorMegabytes:0,limitMegabytes:1}};
 let result;
 try {result=await runScheduledV1(store,request,async()=>{
  if(kind==="sync") Atomics.wait(new Int32Array(new SharedArrayBuffer(4)),0,0,650);
  else await new Promise(resolve=>setTimeout(resolve,650));
  return {exit:"ok"};
 });}catch(error){result={error:String(error)};}
 for(const e of events)db.run("INSERT INTO events VALUES(?,?,?)",[kind,e.type,e.at]);
 console.log(JSON.stringify({kind,result,events:events.map(({type,at})=>({type,at}))}));
}
const rows=db.query("SELECT kind, sum(type='heartbeat') AS beats, sum(type='lost') AS lost, sum(type='completed') AS completed FROM events GROUP BY kind ORDER BY kind").all();
assert.ok(rows.find(x=>x.kind==="async").beats>0);
assert.equal(rows.find(x=>x.kind==="async").completed,1);
assert.equal(rows.find(x=>x.kind==="sync").beats,0);
assert.equal(rows.find(x=>x.kind==="sync").lost,1);
console.log("SQLite verified the asynchronous control and synchronous heartbeat starvation");
db.close();
