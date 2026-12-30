import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join, relative } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { preparePersistentPhysicalLockV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🔒️leases/📁️physical/🟦️.ts";
import { releaseRunId, requireReleaseRunCut, requireContinuationCut, requireCoreSteadyReleaseLinkV1 } from "./release-run-cut";
import { readCompletedRepoRunV1, runRecordedRepoV1 } from "./repo-recorded-child";
import { verifyCompactLandToolV1 } from "./wait-for-compact-land-tool";

const [nativeRun,toolRun,cancellationRun,editorRun,lockRun,preparationRun,...extra]=process.argv.slice(2);
const ids=[nativeRun,toolRun,cancellationRun,editorRun,lockRun,preparationRun];
assert(extra.length===0&&ids.every(id=>id&&releaseRunId.test(id))&&new Set(ids).size===ids.length);
const root=process.cwd(),ticket=import.meta.dirname,scoped=relative(root,ticket);
const folder=join(root,".cache","f","runs");
const script=(name:string,...args:string[])=>["tools","exec","--light","bun","--",join(scoped,name),...args];
const nativeArgs=script("wait-for-native-jack-release.ts",cancellationRun,editorRun,lockRun,preparationRun,"20261229T152337311Z-21619-ydzyy9");
const toolArgs=script("wait-for-compact-land-tool.ts","--execute");
const compact=(argv:readonly string[])=>new TextDecoder().decode(Buffer.from(["repo",...argv].join(" ")).subarray(0,200),{stream:true});
const record=async(id:string)=>JSON.parse(await readFile(join(folder,id,"run.json"),"utf8"));
const waiters=new Map([[nativeRun,nativeArgs],[toolRun,toolArgs]]);
const signal=new AbortController(),interrupt=()=>signal.abort();
const hold=preparePersistentPhysicalLockV1(join(ticket,"🗑️generated","jack-publication-continuation.l"));
try {
 assert(hold.tryLock("exclusive"),"Jack publication already has a dispatcher");
 process.once("SIGINT",interrupt);
 process.once("SIGTERM",interrupt);
 console.log("Waiting for the managed Jack source landing and compact stage tool.");
 let last="";
 for(;;){
  signal.signal.throwIfAborted();
  hold.verify();
  const states=await Promise.all([...waiters].map(async([id,argv])=>{
   const run=await record(id);
   assert.equal(run.id,id);
   assert.equal(run.command,compact(argv));
   if(run.state==="running"){
    assert(Number.isSafeInteger(run.pid)&&run.pid>0);
    process.kill(run.pid,0);
   }else{
    assert.equal(run.state,"finished",id);
    assert.equal(run.exitCode,0,id);
   }
   return [id,run.state] as const;
  }));
  const shown=JSON.stringify(Object.fromEntries(states));
  if(shown!==last)console.log(shown);
  last=shown;
  if(states.every(([,state])=>state==="finished"))break;
  await delay(20_000,undefined,{signal:signal.signal});
 }
 const native=await readCompletedRepoRunV1(root,nativeRun,nativeArgs);
 await readCompletedRepoRunV1(root,toolRun,toolArgs);
 await verifyCompactLandToolV1(root);
 const start=[...native.log.matchAll(/^Run (\S+): output and log/gmu)].map(row=>row[1]!).filter(id=>releaseRunId.test(id));
 const possible=await Promise.all([...new Set(start)].map(record));
 const ownPrefix=compact(script("land-current-jack-release.ts",cancellationRun,editorRun,lockRun,preparationRun,""));
 const candidates=possible.filter(run=>run.command.startsWith(ownPrefix));
 assert.equal(candidates.length,1,"Expected one exact source landing child");
 const {id:landingRun}=candidates[0];
 const complete=await readFile(join(folder,landingRun,"output.log"),"utf8");
 const receiptPrefix="[jack-current-landing] ";
 const cutLines=complete.split(/\r?\n/u).filter(line=>line.startsWith(receiptPrefix));
 assert.equal(cutLines.length,1);
 const {managedRun}=JSON.parse(cutLines[0]!.slice(receiptPrefix.length));
 assert.match(managedRun,releaseRunId);
 const sourceCut={cancellationRun,editorRun,lockRun,preparationRun,managedRun};
 const landing=await readCompletedRepoRunV1(root,landingRun,script("land-current-jack-release.ts",...Object.values(sourceCut)));
 assert(landing.record.startedAtMs>=native.record.startedAtMs&&landing.record.finishedAtMs<=native.record.finishedAtMs);
 requireReleaseRunCut(landing.log,sourceCut);
 const cut={landingRun,...sourceCut};
 hold.verify();
 const continuation=await runRecordedRepoV1(root,script("land-native-publication-after-current.ts",...Object.values(cut)),signal.signal);
 requireContinuationCut(continuation.log,cut);
 const core=requireCoreSteadyReleaseLinkV1(continuation.log);
 console.log(JSON.stringify({descriptorContinuation:continuation.record.id,cut,core}));
}finally{
 process.removeListener("SIGINT",interrupt);
 process.removeListener("SIGTERM",interrupt);
 hold.close();
}
