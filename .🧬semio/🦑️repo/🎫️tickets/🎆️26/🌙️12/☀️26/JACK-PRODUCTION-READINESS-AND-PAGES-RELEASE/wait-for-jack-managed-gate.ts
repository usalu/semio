import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {join,relative} from "node:path";
import {setTimeout as delay} from "node:timers/promises";
import {preparePersistentPhysicalLockV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🔒️leases/📁️physical/🟦️.ts";
import {releasePreparationStages,releaseRunId,requirePreparationBatchLog} from "./release-run-cut";

const [preparation,option,...extra]=process.argv.slice(2);
assert(preparation&&releaseRunId.test(preparation)&&(option===undefined||option==="--check")&&extra.length===0);
const root=process.cwd(),ticket=import.meta.dirname,scoped=relative(root,ticket);
const folder=join(root,".cache/f/runs",preparation);
const command=["repo land batch --json",...releasePreparationStages.map(stage=>join(scoped,"🗑️generated",stage))].join(" ");
const commandPrefix=new TextDecoder().decode(Buffer.from(command).subarray(0,200),{stream:true});
async function preparationState() {
 const record=JSON.parse(await readFile(join(folder,"run.json"),"utf8"));
 assert.equal(record.id,preparation);
 assert.equal(record.command,commandPrefix);
 if(record.state==="running") {
  assert(Number.isSafeInteger(record.pid)&&record.pid>0);
  process.kill(record.pid,0);
 } else {
  assert.equal(record.state,"finished","The preparation batch stopped before publication");
  assert.equal(record.exitCode,0);
  requirePreparationBatchLog(await readFile(join(folder,"output.log"),"utf8"));
 }
 return record.state;
}
if(option==="--check") {
 console.log(JSON.stringify({preparation,state:await preparationState()}));
} else {
 const hold=preparePersistentPhysicalLockV1(join(ticket,"🗑️generated","jack-managed-dispatch.l"));
 const controller=new AbortController(),interrupt=()=>controller.abort();
 process.once("SIGINT",interrupt);
 process.once("SIGTERM",interrupt);
 try{
  assert(hold.tryLock("exclusive"),"A managed gate dispatcher is already active");
  console.log("Waiting for the exact five-stage preparation batch.");
  while(await preparationState()==="running")await delay(20000,undefined,{signal:controller.signal});
  hold.verify();
  controller.signal.throwIfAborted();
  const env={...process.env};
  delete env.SEMIO_RUN_ID;
  delete env.SEMIO_RUN_DIRECTORY;
  const child=Bun.spawn(["repo","tools","exec","--light","bun","--",join(scoped,"nq-gate.ts"),preparation],{
   cwd:root,env,stdin:"ignore",stdout:"inherit",stderr:"inherit",signal:controller.signal,
  });
  assert.equal(await child.exited,0,"The managed release source gate failed");
 } finally{
  process.removeListener("SIGINT",interrupt);
  process.removeListener("SIGTERM",interrupt);
  hold.close();
 }
}
