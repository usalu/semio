import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile} from "node:fs/promises";
import {join,relative} from "node:path";
import {setTimeout as delay} from "node:timers/promises";
import {stageRunTextV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/📖️texts/🟦️.ts";
import {preparePersistentPhysicalLockV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🔒️leases/📁️physical/🟦️.ts";
import {releaseRunId} from "./release-run-cut";
import {readCompletedRepoRunV1,runRecordedRepoV1} from "./repo-recorded-child";

type Online=Readonly<{startedAtMs:number;finishedAtMs:number}>;
/** 🧾 Requires an exact online update followed by its one affirmative staging verdict. */
export function requireJackRegistryWarmV1(online:Online,failed:Readonly<{finishedAtMs:number}>,log:string,progress:string,result:string|RegExp){
 assert(Number.isSafeInteger(failed.finishedAtMs)&&Number.isSafeInteger(online.startedAtMs)&&Number.isSafeInteger(online.finishedAtMs));
 assert(failed.finishedAtMs<=online.startedAtMs&&online.startedAtMs<=online.finishedAtMs);
 const lines=log.split(/\r?\n/u);
 const started=lines.flatMap((line,index)=>line===progress?[index]:[]);
 const ended=lines.flatMap((line,index)=>(typeof result==="string"?line===result:result.test(line))?[index]:[]);
 assert.equal(started.length,1,"Expected the exact online Cargo request in its recorded output");
 assert.equal(ended.length,1,"Expected one successful stage Cargo verdict");
 assert(started[0]!<ended[0]!);
}
async function main(){
 const [onlineId,...extra]=process.argv.slice(2);
 assert(onlineId&&releaseRunId.test(onlineId)&&extra.length===0);
 const failedId="20261229T185929932Z-11969-02c7zk";
 assert.notEqual(onlineId,failedId);
 const root=process.cwd(),generated=join(import.meta.dirname,"🗑️generated"),stage=relative(root,join(generated,"lz"));
 const args=["update","--workspace","--manifest-path","✏️s/🔌️plugins/✒️writer/🗿️artifacts/✒️writer/Cargo.toml"],store="isolated",configuration="prototype";
 const onlineArgs=["stage","cargo",stage,"--store="+store,"--configuration="+configuration,"--",...args];
 const canonicalArgs=["stage","lock",stage],runDir=join(root,".cache","f","runs");
 const compact=(argv:string[])=>new TextDecoder().decode(Buffer.from(["repo",...argv].join(" ")).subarray(0,200),{stream:true});
 const record=async(id:string)=>JSON.parse(await readFile(join(runDir,id,"run.json"),"utf8"));
 const verifyStage=async()=>assert.equal(createHash("sha256").update(await readFile(join(root,stage,"stage.json"))).digest("hex"),"415ad0b87ed832259f5fabee7e8760968be9901b74138fbe34689aa5a0676127");
 const stop=new AbortController(),interrupt=()=>stop.abort();
 const hold=preparePersistentPhysicalLockV1(join(generated,"jack-lz-registry-recovery.l"));
 try{
  assert(hold.tryLock("exclusive"),"Jack registry recovery already has an owner");
  process.once("SIGINT",interrupt);
  process.once("SIGTERM",interrupt);
  assert.equal(process.env.SEMIO_LANGUAGE,"en");
  const failed=await record(failedId);
  assert.equal(failed.command,compact(canonicalArgs));
  assert.equal(failed.state,"failed");
  assert.equal(failed.exitCode,1);
  assert.match(await readFile(join(runDir,failedId,"output.log"),"utf8"),/no matching package named `comrak` found/u);
  await verifyStage();
  console.log("Waiting for the managed online writer registry update "+onlineId+".");
  for(;;){
   hold.verify();
   const waiting=await record(onlineId);
   assert.equal(waiting.id,onlineId);
   assert.equal(waiting.command,compact(onlineArgs));
   if(waiting.state!=="running")break;
   assert(Number.isSafeInteger(waiting.pid)&&waiting.pid>0);
   process.kill(waiting.pid,0);
   await delay(12000,undefined,{signal:stop.signal});
  }
  const online=await readCompletedRepoRunV1(root,onlineId,onlineArgs);
  const progress=stageRunTextV1("en","progress.cargo",{arguments:args.join(" "),store,configuration});
  const rendered=stageRunTextV1("en","verdict.passed",{command:"cargo",seconds:"EXACTSECONDS"});
  const verdict=new RegExp("^"+rendered.replace(/[.*+?^${}()|[\]\\]/g,"\\$&").replace("EXACTSECONDS","[0-9]+(?:\\.[0-9]+)?")+"$","u");
  requireJackRegistryWarmV1(online.record,failed,online.log,progress,verdict);
  await verifyStage();
  hold.verify();
  const canonical=await runRecordedRepoV1(root,canonicalArgs,stop.signal);
  assert(online.record.finishedAtMs<=canonical.record.startedAtMs);
  console.log("[jack-canonical-writer-lock-recovery] "+JSON.stringify({failed:failedId,online:onlineId,canonical:canonical.record.id}));
 }finally{
  process.removeListener("SIGINT",interrupt);
  process.removeListener("SIGTERM",interrupt);
  hold.close();
 }
}
if(import.meta.main)await main();
