import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join,relative } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { preparePersistentPhysicalLockV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🔒️leases/📁️physical/🟦️.ts";
import { releaseRunId } from "./release-run-cut";

const root=process.cwd(),ticket=import.meta.dirname,generated=join(ticket,"🗑️generated");
const [id,...extra]=process.argv.slice(2);
assert(id&&extra.length===0);
assert.match(id,releaseRunId);
const owner=relative(root,join(ticket,"flow-after-replay-owner.ts"));
const record=join(root,".cache","f","runs",id,"run.json");
const stop=new AbortController(),cancel=()=>stop.abort();
const lock=preparePersistentPhysicalLockV1(join(generated,"jack-flow-acceptance.l"));
try{
 assert(lock.tryLock("exclusive"),"Flow release acceptance already has an owner");
 process.once("SIGINT",cancel);
 process.once("SIGTERM",cancel);
 console.log("Waiting for the exact Flow release producer.");
 for(;;){
  stop.signal.throwIfAborted();
  lock.verify();
  const run=JSON.parse(await readFile(record,"utf8"));
  assert.equal(run.id,id);
  assert.equal(run.command,"repo tools exec --light bun -- "+owner);
  if(run.state!=="running"){
   assert.equal(run.state,"finished","Flow producer did not finish");
   assert.equal(run.exitCode,0,"Flow producer did not pass");
   break;
  }
  assert(Number.isSafeInteger(run.pid)&&run.pid>0);
  process.kill(run.pid,0);
  await delay(15_000,undefined,{signal:stop.signal});
 }
 lock.verify();
 const project="semio-framework-os-flow-browser-package";
 const env:NodeJS.ProcessEnv={...process.env,SEMIO_BUILD_MODE:"release"};
 delete env.SEMIO_RUN_ID;
 delete env.SEMIO_RUN_DIRECTORY;
 console.log("Testing the current managed Flow release product through its package owner.");
 for(const task of ["preview-generated","test-browser","test-browser-clock"]){
  stop.signal.throwIfAborted();
  const test=Bun.spawn(["repo","run",project+":"+task,"--configuration=release","--exclude-dependencies","--skip-cache","--language=en"],{cwd:root,env,stdin:"ignore",stdout:"inherit",stderr:"inherit",signal:stop.signal});
  assert.equal(await test.exited,0,"Flow "+task+" did not pass");
 }
}finally{
 process.removeListener("SIGINT",cancel);
 process.removeListener("SIGTERM",cancel);
 lock.close();
}
