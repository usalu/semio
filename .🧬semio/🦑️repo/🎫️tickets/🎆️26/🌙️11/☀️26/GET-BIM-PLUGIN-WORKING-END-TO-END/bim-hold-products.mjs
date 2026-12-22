import assert from "node:assert/strict";
import {lstatSync} from "node:fs";
import {resolve,join} from "node:path";
import {acquireQueuedResourceLease} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🔒️leases/🟦️.ts";
const directory=resolve(".cache/b/p"),guard=new AbortController();
const minutes=Number(process.argv[2]??20);
assert.ok(Number.isInteger(minutes)&&minutes>0&&minutes<=180);
const interrupt=()=>guard.abort(),timer=setTimeout(interrupt,minutes*60_000);
process.once("SIGINT",interrupt);process.once("SIGTERM",interrupt);
try{
 const lease=await acquireQueuedResourceLease({directory:resolve(".cache/b/l/m/data"),resource:"native-fixed-image:"+directory,mode:"shared",sharedCohort:true,signal:guard.signal,timeoutMs:8000});
 try{
  const anchor=lstatSync(join(directory,"fixed.dir"));
  assert.equal(anchor.ino,279008628);
  assert.ok(lstatSync(join(directory,"m/ep/darwin/0cd240798ff268d20946fde134e8af95da0b63f7ac37cceb3b259bc53ae500dd/.semio-artifact.json")).isFile());
  console.log(JSON.stringify({retainedProducts:true,pid:process.pid,anchor:anchor.ino}));
  await new Promise(finish=>guard.signal.aborted?finish():guard.signal.addEventListener("abort",finish,{once:true}));
 }finally{lease.release();}
}finally{clearTimeout(timer);process.removeListener("SIGINT",interrupt);process.removeListener("SIGTERM",interrupt);}
