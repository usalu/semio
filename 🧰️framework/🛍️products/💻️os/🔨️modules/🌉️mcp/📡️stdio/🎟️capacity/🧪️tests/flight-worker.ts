import {appendFileSync,existsSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {runMcpPreparationFlightV1} from "../flight.ts";
import {runScheduledInvocationV1} from "../../../../../../🦑️repo/🔨️modules/📚️library/🏗️build/🧭️invocation/🗓️schedule/🟦️.ts";
import {createFileSchedulerStoreV1} from "../../../../../../🦑️repo/🔨️modules/📚️library/🏗️build/🗓️scheduler/💾️store/🟦️.ts";
import {SCHEDULER_POLICY_V1} from "../../../../../../🦑️repo/🔨️modules/📚️library/🏗️build/🗓️scheduler/🟦️.ts";

const [root,id,key,kind]=process.argv.slice(2),controller=new AbortController();
const store=createFileSchedulerStoreV1(join(root,"scheduler"),{...SCHEDULER_POLICY_V1,pollMs:20,heartbeatTimeoutMs:4000,liveSilenceMs:4000},{host:()=>({budgetMegabytes:4096})});
const environment:NodeJS.ProcessEnv={...process.env,SEMIO_LANGUAGE:"en"};delete environment.SEMIO_SCHEDULED_JOB;
const timer=setInterval(()=>{if(existsSync(join(root,id+".cancel")))controller.abort(Error("cancelled"));},10);
try{
 await runMcpPreparationFlightV1(async()=>key==="unverified"?undefined:key,async(fingerprint,work,signal)=>{
  const result=await runScheduledInvocationV1({args:["mcp-native-preparation","fixture"],fingerprint,workspace:root,environment,signal,store,
   write:line=>{if(line.startsWith("Queued in the scheduler at position "))writeFileSync(join(root,id+".queued"),"1");},onAttached:()=>writeFileSync(join(root,id+".joined"),"1"),
   work:async context=>{await work(context.signal);}});
  if(result.exit!=="ok"){signal.throwIfAborted();throw Error("shared "+result.exit);}
 },async signal=>{
  appendFileSync(join(root,"leaders"),id+"\n");writeFileSync(join(root,id+".leader"),"1");
  while(!existsSync(join(root,id+".release"))){signal.throwIfAborted();await Bun.sleep(10);}
  if(kind==="fail")throw Error("leader failure");
 },controller.signal,()=>{});
 writeFileSync(join(root,id+".ok"),"1");
}catch(error){writeFileSync(join(root,id+".error"),error instanceof Error?error.stack??error.message:String(error));}
finally{clearInterval(timer);}
