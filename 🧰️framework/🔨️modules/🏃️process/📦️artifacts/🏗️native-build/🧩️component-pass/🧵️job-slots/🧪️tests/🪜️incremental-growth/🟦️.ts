/** 🪜️ Contract: an ask for a grant growth never exceeds what the host can attain, it shrinks to the minimal step (one final beside the controller), the pass starts with what it holds (fleet first, local when the fleet is unreachable) and a minimum reservation that times out is reported with a bilingual message.
 * @see ../../../../../🎟️admission/🏔️ceiling/🟦️.ts (`decideGrantGrowthV1`)
 * @see ../../🟦️.ts (`ParentComponentMemoryV1`) */
import {expect,test}from"bun:test";
import {decideGrantGrowthV1}from"../../../../🎟️admission/🏔️ceiling/🟦️.ts";
import * as jobs from"../../🟦️.ts";
import vectors from"./🔣️.json"with{type:"json"};

const host=(availableMegabytes:number)=>({origin:"test",totalMegabytes:16384,floorMegabytes:3276,interactiveReserveMegabytes:4096,budgetBasisPoints:9000,availableMegabytes});
const sample=async()=>({availableMegabytes:8000,ownedMegabytes:0,pressure:"normal" as const});
for(const row of vectors)test(row.name,async()=>{
 const asks:number[]=[],routes:jobs.PassJobSlotV1[]=[],lines:string[]=[];let checks=0,refusal:unknown;
 const memory=new jobs.ParentComponentMemoryV1(row.allowance,row.baseline,{ceilingMegabytes:16000,waitMilliseconds:5000,stepMegabytes:512,refresh:()=>undefined,declare:()=>undefined,say:line=>lines.push(line),verdict:(need,grant,step)=>decideGrantGrowthV1({needMegabytes:need,grantMegabytes:grant,local:host(row.availableMegabytes),fleet:undefined,stepMegabytes:step}),acquire:async extra=>{asks.push(extra);return row.result.refused?{reason:"timeout",queuedMegabytes:extra}:{release:()=>undefined,megabytes:extra};}});
 try{
  await jobs.runPassesInJobSlotsV1([{target:"wasm32-wasip2"}],{
   jobs:3,check:()=>{if(++checks>40)throw Error("the growth did not settle");},parentMemory:memory,
   local:{maximum:3,peak:()=>row.peak,footprintMegabytes:0,floorMegabytes:0,sample,pollMilliseconds:1,now:()=>checks*5000},
   ...row.fleet?{fleet:{maximum:3,slots:async()=>row.fleet!.slots,footprintMegabytes:row.fleet.footprint,floorMegabytes:0,sample}}:{},
   run:async(_pass,slot)=>{routes.push(slot);},
  });
 }catch(error){refusal=error;}
 expect(asks).toEqual(row.result.asks);
 expect(routes).toEqual(row.result.routes as jobs.PassJobSlotV1[]);
 if("refused" in row.result){
  expect(refusal).toMatchObject({name:"ParentComponentGrowthUnattainableErrorV1",requiredMegabytes:row.result.refused!.required,roomMegabytes:row.result.refused!.room,minimumGrowthMegabytes:row.result.refused!.minimumGrowth});
  const message=(refusal as Error).message;
  expect(message).toContain(`minimum additional reservation of ${row.result.refused!.minimumGrowth} MiB`);
  expect(message).toContain(`zusätzliche Reservierung von ${row.result.refused!.minimumGrowth} MiB`);
 }else expect(refusal).toBeUndefined();
 if(!row.result.refused&&row.result.asks.length&&row.peak>5000)expect(lines.some(line=>/minimal step.* \/ .*kleinsten Schritt/su.test(line))).toBe(true);
});

test("incremental growth: an ask above the host shrinks to the step, an ask the grant already carries a step of asks nothing",()=>{
 const local=host(7453);
 expect(decideGrantGrowthV1({needMegabytes:6500,grantMegabytes:702,local,fleet:undefined,stepMegabytes:512})).toMatchObject({kind:"step",extraMegabytes:512,wantedMegabytes:5798});
 expect(decideGrantGrowthV1({needMegabytes:6500,grantMegabytes:702,local,fleet:undefined})).toMatchObject({kind:"wait",extraMegabytes:5798});
});
