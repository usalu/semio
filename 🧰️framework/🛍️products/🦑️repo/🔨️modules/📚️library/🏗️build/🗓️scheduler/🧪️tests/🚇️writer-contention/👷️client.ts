import {appendFileSync} from "node:fs";
import {join} from "node:path";
import {SCHEDULER_POLICY_V1,type JobRequestV1,type SchedulerPolicyV1} from "../../🟦️.ts";
import {createFileSchedulerStoreV1} from "../../💾️store/🟦️.ts";
import {runScheduledV1} from "../../🎟️ticket/🟦️.ts";

/** 👷️ One real client process of the writer-contention scenario: waits for the common start, submits one job, polls until it is admitted, runs for `workMs`, and journals its measures (every lock wait, hold and lock-free poll), its work interval and its result for the driver.
 * usage: bun 👷️client.ts <directory> <agent> <startAtMs> <maxConcurrent> <maxPerAgent> <pollMs> <workMs>
 * @see ./🟦️.test.ts the driver */
const[directory,agent,startAt,maxConcurrent,maxPerAgent,pollMs,workMs]=process.argv.slice(2) as [string,string,string,string,string,string,string];
const policy={...SCHEDULER_POLICY_V1,maxConcurrent:Number(maxConcurrent),maxPerAgent:Number(maxPerAgent),pollMs:Number(pollMs)} as SchedulerPolicyV1;
const journal=(name:string,row:unknown)=>appendFileSync(join(directory,`${name}.${agent}.jsonl`),JSON.stringify(row)+"\n");
const store=createFileSchedulerStoreV1(directory,policy,{host:()=>({budgetMegabytes:100000}),onMeasure:row=>journal("measure",row)});
const request:JobRequestV1={id:agent,agent,workspace:"contention",class:"compile",priority:"agent",depth:0,key:`unique:${agent}`,estimate:{class:"phase:compile",floorMegabytes:0,limitMegabytes:512}};
await new Promise<void>(resolve=>setTimeout(resolve,Math.max(0,Number(startAt)-Date.now())));
try{
 const outcome=await runScheduledV1(store,request,async()=>{
  const begin=Date.now();
  await new Promise<void>(resolve=>setTimeout(resolve,Number(workMs)));
  journal("executed",{ticket:agent,begin,end:Date.now()});
  return{exit:"ok",observedPeakMegabytes:300};
 });
 journal("results",{ticket:agent,exit:outcome.exit,shared:outcome.shared});
}catch(error){journal("results",{ticket:agent,error:String((error as Error).message)});}
