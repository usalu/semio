/** 🧪️ Runs the in-memory collector draft against a controlled physical observation. */
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {basename,join} from "node:path";
import ts from "typescript";
import rows from "./dec20-worker-blob-allocation-fixture.json" with {type:"json"};
import reclaimRows from "./dec20-worker-blob-reclaim-fixture.json" with {type:"json"};

const source=ts.createSourceFile("worker.ts",await Bun.stdin.text(),ts.ScriptTarget.Latest,true);
const select=(name:string)=>{
 const node=source.statements.find(value=>(ts.isClassDeclaration(value)||ts.isFunctionDeclaration(value))&&value.name?.text===name);
 assert.ok(node,name);
 return node.getText(source).replace(/^export /u,"");
};
const collector=select("collectRemoteExecutionForLedgerV1").replace('(await import("../../../⚡️caching/💾️storage/🧾️ledger/🟦️.ts")).cacheAreaHomeV1',"homeOf");
const runtime=new Bun.Transpiler({loader:"ts"}).transformSync([
 select("remoteExecutionObservedAllocationV1"), select("RemoteExecutionBlobCacheV1"),collector,
 "return {RemoteExecutionBlobCacheV1,collectRemoteExecutionForLedgerV1};",
].join("\n"));

function host(row:(typeof rows|typeof reclaimRows)[number]){
 const now=Date.now(),home="/scope/home",observed:string[]=[],attempted:string[]=[],retired:string[]=[],claims=new Map<string,number>(),available=new Set(row.rows.map(value=>value.name));
 const bindings={
  join,
  BLOB_PROTECT_MILLISECONDS_V1:600000,IMAGE_STEP_ENTRIES_V1:32,
  direct:{run:async<T>(body:()=>T|Promise<T>)=>body()},
  readdir:async(path:string)=>path===join(home,"blobs")?["s"]:[...available],
  lstat:async(path:string)=>{
   const name=basename(path),entry=row.rows.find(value=>value.name===name);
   assert.ok(entry,name);
   observed.push(name);
   const visit=(claims.get(name)??0)+1;claims.set(name,visit);
   const facts={...entry,...visit>1&&"again" in entry?entry.again:{}};
   return {...facts,isFile:()=>true,mtimeMs:now-facts.age};
  },
  unlink:async(path:string)=>{
   const name=basename(path),entry=row.rows.find(value=>value.name===name);
   attempted.push(name);
   available.delete(name);
   if(entry&&"vanishes" in entry&&entry.vanishes)throw Object.assign(Error("gone"),{code:"ENOENT"});
  },
  rm:async(path:string)=>{retired.push(path);},
  readRemoteExecutionPolicyV1:()=>({worker:{directory:home,maximumBlobBytes:row.maximum,ownerlessWorkSeconds:86400}}),
  homeOf:()=>({directory:home,budgetBytes:row.maximum}),
  isAbsolute:(path:string)=>path.startsWith("/"),
  stat:async()=>({isDirectory:()=>true}),
  retireRemoteExecutionWorkV1:async()=>({roots:0,workers:0}),
  remoteExecutionHomeBlobLimitV1:(maximum:number)=>maximum,
 };
 const api=new Function(...Object.keys(bindings),runtime)(...Object.values(bindings));
 return {api,home,observed,attempted,retired,available};
}

for(const row of rows){
 const fixture=host(row),scope={signal:new AbortController().signal};
 const cache=new fixture.api.RemoteExecutionBlobCacheV1(join(fixture.home,"blobs"),undefined,row.maximum);
 assert.deepEqual(await cache.pruneReport(row.dryRun,scope),row.report,row.name);
 assert.deepEqual(fixture.attempted,row.attempts,row.name);
 assert.deepEqual(fixture.retired,[],row.name);
 assert.equal(fixture.observed.length,row.rows.length+(row.attempts.length?row.rows.filter(entry=>entry.age>600000).length:0),row.name);
 if(row.dryRun)assert.equal(fixture.available.size,row.rows.length,row.name);
 const count=host(row),legacy=new count.api.RemoteExecutionBlobCacheV1(join(count.home,"blobs"),undefined,row.maximum);
 assert.equal(await legacy.prune(row.dryRun,scope),row.report.count,row.name);
 const owner=host(row);
 assert.equal(await owner.api.collectRemoteExecutionForLedgerV1("/scope",row.dryRun,scope.signal,"remote-execution-worker"),
  `${row.dryRun?"would remove":"removed"} ${row.report.count} blobs (${row.report.logicalBytes} logical bytes, ${row.report.observedAllocatedBytes} observed allocated bytes across ${row.report.observedAllocationCount} of ${row.report.count} blobs) and 0 input roots of 0 dead workers`,row.name);
}

const cancelled=host(rows[0]),stop=new AbortController(),reason=Error("cancelled");
stop.abort(reason);
const cache=new cancelled.api.RemoteExecutionBlobCacheV1(join(cancelled.home,"blobs"),undefined,200);
await assert.rejects(cache.pruneReport(false,{signal:stop.signal}),error=>error===reason);
assert.deepEqual(cancelled.observed,[]);
assert.deepEqual(cancelled.attempted,[]);
console.log("three collector cases matched, including dry/live accounting, numeric compatibility, exact owner output and cancellation");
for(const row of reclaimRows){
 const scope={signal:new AbortController().signal},fixture=host(row);
 assert.deepEqual(await new fixture.api.RemoteExecutionBlobCacheV1(join(fixture.home,"blobs"),undefined,row.maximum).pruneReport(row.dryRun,scope,row.reclaim),row.report,row.name);
 assert.deepEqual(fixture.attempted,row.attempts,row.name);
 if(row.dryRun)assert.equal(fixture.available.size,row.rows.length,row.name);
 const owner=host(row);
 const action=row.dryRun?"would remove":"removed",r=row.report,shortfall=Math.max(0,row.reclaim-r.observedAllocatedBytes);
 assert.equal(await owner.api.collectRemoteExecutionForLedgerV1("/scope",row.dryRun,scope.signal,"remote-execution-worker",undefined,row.reclaim),
  `${action} ${r.count} blobs (${r.logicalBytes} logical bytes, ${r.observedAllocatedBytes} observed allocated bytes across ${r.observedAllocationCount} of ${r.count} blobs) and 0 input roots of 0 dead workers; observed allocation target ${row.reclaim} bytes, shortfall ${shortfall} bytes`,row.name);
 const other=host(row);
 assert.equal(await other.api.collectRemoteExecutionForLedgerV1("/scope",true,scope.signal,"remote-execution",undefined,row.reclaim).then((text:string)=>text.includes("target")),false,row.name);
}
console.log("three explicit reclaim cases matched, including dry/live, exact owner and over-budget compatibility");
const stopped=new AbortController(),cancelling=host(reclaimRows[1]);let steps=0;
const heldReader={run:async<T>(body:()=>T|Promise<T>)=>{
 if(++steps===3)stopped.abort(reason);
 return body();
}};
const live=new cancelling.api.RemoteExecutionBlobCacheV1(join(cancelling.home,"blobs"),undefined,reclaimRows[1].maximum);
await assert.rejects(live.pruneReport(false,{reader:heldReader,signal:stopped.signal},reclaimRows[1].reclaim),error=>error===reason);
assert.deepEqual(cancelling.attempted,[]);
