import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join, relative } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { preparePersistentPhysicalLockV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🔒️leases/📁️physical/🟦️.ts";
import { releasePreparationStages, releaseRunId, requireManagedSourceCut } from "./release-run-cut";

const root=process.cwd(),ticket=import.meta.dirname,scoped=relative(root,ticket);
const folder=join(root,".cache","f","runs");
const [cancellation,editor,locks,preparation,dispatcher,...extra]=process.argv.slice(2);
const runs=[cancellation,editor,locks,preparation,dispatcher];
assert(extra.length===0&&runs.every(id=>id&&releaseRunId.test(id))&&new Set(runs).size===5);
const script=(name:string)=>join(scoped,name);
const stage=(id:string)=>script(join("🗑️generated",id));
const compact=(value:string)=>new TextDecoder().decode(Buffer.from(value).subarray(0,200),{stream:true});
const commands=new Map([
 [cancellation,"repo tools exec --light node -- "+script("cancellation-c10-native-runner.mjs")+" --stage=nr --current-lock-cut --verified-live-lock --run"],
 [editor,"repo stage cargo "+stage("md")+" --store=isolated -- test --locked --manifest-path 🧰️framework/Cargo.toml -p semio-framework-editor -p semio-framework-canvas --lib --jobs 1"],
 [locks,"repo stage lock "+stage("lz")],
 [preparation,"repo land batch --json "+releasePreparationStages.map(stage).join(" ")],
 [dispatcher,"repo tools exec --light bun -- "+script("wait-for-jack-managed-gate.ts")+" "+preparation],
]);
const log=(id:string)=>readFile(join(folder,id,"output.log"),"utf8");
async function record(id:string) {
 const run=JSON.parse(await readFile(join(folder,id,"run.json"),"utf8"));
 assert.equal(run.id,id);
 return run;
}
const signal=new AbortController(),interrupt=()=>signal.abort();
const hold=preparePersistentPhysicalLockV1(stage("jack-current-landing-dispatch.l"));
try {
 assert(hold.tryLock("exclusive"),"Current Jack landing already has a dispatcher");
 process.once("SIGINT",interrupt);
 process.once("SIGTERM",interrupt);
 console.log("Waiting for the exact native tests, locks and managed source preparation.");
 let last="";
 for (;;) {
  signal.signal.throwIfAborted();
  hold.verify();
  const states=await Promise.all(runs.map(async id=>{
   const run=await record(id);
   assert.equal(run.command,compact(commands.get(id)!),id);
   if(run.state==="running") {
    assert(Number.isSafeInteger(run.pid)&&run.pid>0);
    process.kill(run.pid,0);
   } else {
    assert.equal(run.state,"finished",id);
    assert.equal(run.exitCode,0,id);
   }
   return [id,run.state] as const;
  }));
  const summary=JSON.stringify(Object.fromEntries(states));
  if(summary!==last)console.log(summary);
  last=summary;
  if(states.every(([,state])=>state==="finished"))break;
  await delay(20_000,undefined,{signal:signal.signal});
 }
 const transcript=await log(dispatcher);
 const dispatched=[...new Set([...transcript.matchAll(/^Run (\S+): output and log/gmu)].map(([,id])=>id).filter(id=>id&&releaseRunId.test(id)))];
 const expected=compact("repo tools exec --light bun -- "+script("nq-gate.ts")+" "+preparation);
 const matches=[];
 for(const id of dispatched){
  const run=await record(id);
  if(run.command===expected)matches.push(run);
 }
 assert.equal(matches.length,1,"Expected a unique dispatched managed release gate");
 const managed=matches[0];
 assert.equal(managed.state,"finished");
 assert.equal(managed.exitCode,0);
 requireManagedSourceCut(await log(managed.id),preparation);
 hold.verify();
 const env={...process.env};
 delete env.SEMIO_RUN_ID;
 delete env.SEMIO_RUN_DIRECTORY;
 const child=Bun.spawn(["repo","tools","exec","--light","bun","--",script("land-current-jack-release.ts"),cancellation,editor,locks,preparation,managed.id],{
  cwd:root,env,stdin:"ignore",stdout:"inherit",stderr:"inherit",signal:signal.signal,
 });
 assert.equal(await child.exited,0,"The current Jack source landing failed");
}finally{
 process.removeListener("SIGINT",interrupt);
 process.removeListener("SIGTERM",interrupt);
 hold.close();
}
