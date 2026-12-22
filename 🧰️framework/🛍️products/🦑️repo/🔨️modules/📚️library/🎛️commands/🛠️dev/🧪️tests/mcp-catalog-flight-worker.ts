import { appendFileSync, existsSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { coalesceMcpCatalogV1 } from "../mcp-catalog-stage.ts";
import { runScheduledInvocationV1 } from "../../../🏗️build/🧭️invocation/🗓️schedule/🟦️.ts";
import { createFileSchedulerStoreV1 } from "../../../🏗️build/🗓️scheduler/💾️store/🟦️.ts";
import { SCHEDULER_POLICY_V1 } from "../../../🏗️build/🗓️scheduler/🟦️.ts";
const [root,id]=process.argv.slice(2),abort=new AbortController();
const store=createFileSchedulerStoreV1(join(root,"scheduler"),{...SCHEDULER_POLICY_V1,pollMs:20,heartbeatTimeoutMs:4000,liveSilenceMs:4000},{host:()=>({budgetMegabytes:4096})});
const environment:NodeJS.ProcessEnv={...process.env,SEMIO_LANGUAGE:"en"};delete environment.SEMIO_SCHEDULED_JOB;
const timer=setInterval(()=>{if(existsSync(join(root,id+".cancel")))abort.abort(Error("cancelled"));},10);
try{
 await coalesceMcpCatalogV1(abort.signal,async()=>existsSync(join(root,"receipt")),async work=>{
  const result=await runScheduledInvocationV1({args:["mcp-catalog-preparation",root,"target","prototype"],fingerprint:"receipt-verified-v1",workspace:root,environment,signal:abort.signal,store,write:()=>{},onAttached:()=>writeFileSync(join(root,id+".joined"),"1"),work:async context=>{await work(context.signal);}});
  if(result.exit!=="ok"){abort.signal.throwIfAborted();throw Error(result.exit);}
 },async signal=>{
  appendFileSync(join(root,"leaders"),id+"\n");writeFileSync(join(root,id+".leader"),"1");
  while(!existsSync(join(root,id+".release"))){signal.throwIfAborted();await Bun.sleep(10);}
  writeFileSync(join(root,"receipt"),"current");
 });
 writeFileSync(join(root,id+".ok"),"1");
}catch(error){writeFileSync(join(root,id+".error"),String(error));}finally{clearInterval(timer);}
