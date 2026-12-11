/** 🚫️ Contract: a pass never runs "alone with the rest of the grant" when the grant carries nothing beside the controller. It keeps waiting only while a wider grant may still come (the ask timed out in the queue) and is refused at once with a bilingual `ParentComponentMemoryRequiredErrorV1` when none can; the alone path of a grant that carries something still starts without a booking error.
 * @see ../../🟦️.ts (`ParentComponentMemoryV1.carriesNothing`, `runPassesInJobSlotsV1`)
 * @see ./🔣️.json */
import {expect,test}from"bun:test";
import * as jobs from"../../🟦️.ts";
import vectors from"./🔣️.json"with{type:"json"};

const sample=async()=>({availableMegabytes:8000,ownedMegabytes:0,pressure:"normal" as const});
for(const row of vectors)test(row.name,async()=>{
 const asks:number[]=[],routes:jobs.PassJobSlotV1[]=[],answers=[...row.answers];let checks=0,refusal:unknown;const alone:string[]=[];
 const memory=new jobs.ParentComponentMemoryV1(row.allowance,row.baseline,{ceilingMegabytes:16000,waitMilliseconds:5000,refresh:()=>undefined,declare:()=>undefined,...row.exact?{exact:true}:{acquire:async extra=>{asks.push(extra);const next=answers.shift();return next==="granted"?{release:()=>undefined,megabytes:extra}:{reason:next as "timeout"|"authentication"};}}});
 try{
  await jobs.runPassesInJobSlotsV1([{target:"wasm32-wasip2"}],{
   jobs:3,check:()=>{if(++checks>40)throw Error("the pass did not settle");},parentMemory:memory,
   local:{maximum:3,peak:()=>row.peak,footprintMegabytes:0,floorMegabytes:0,sample,pollMilliseconds:1,now:()=>checks*5000,report:(_pass,event)=>{if(event.kind==="alone")alone.push(event.reason);}},
   run:async(_pass,slot)=>{routes.push(slot);},
  });
 }catch(error){refusal=error;}
 expect(asks).toEqual(row.result.asks);
 expect(routes).toEqual(row.result.routes as jobs.PassJobSlotV1[]);
 expect(alone).toHaveLength(row.result.alone);
 const refused=(row.result as {refused?:{required:number;allowance:number}}).refused;
 if(refused){
  expect(refusal).toMatchObject({name:"ParentComponentMemoryRequiredErrorV1",requiredMegabytes:refused.required,allowanceMegabytes:refused.allowance});
  expect((refusal as Error).message).toMatch(/the parent granted 0 MiB.* \/ .*Der übergeordnete Auftrag gewährt 0 MiB/su);
 }else expect(refusal).toBeUndefined();
});
