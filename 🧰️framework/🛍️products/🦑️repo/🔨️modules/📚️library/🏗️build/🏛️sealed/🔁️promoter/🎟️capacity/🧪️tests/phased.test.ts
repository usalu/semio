import{afterAll,expect,test}from"bun:test";
import{mkdtempSync,rmSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{readHostEstimateStoreV1}from"../../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📐️estimates/🟦️.ts";
import{taughtCheckMegabytesV1,withSealedPromotionCapacityV1}from"../🟦️.ts";
import{BUILD_HOST_CAPACITY_POLICY_V1}from"../../../../🌡️host-capacity/🎛️control/🟦️.ts";
import cases from"./phased.json"with{type:"json"};

const roots:string[]=[],fresh=()=>{const root=mkdtempSync(join(tmpdir(),"phased-"));roots.push(root);return root;};
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const handle=(events:string[],reserved:()=>void=()=>{})=>({granted:Promise.resolve({jobs:1,megabytes:5120,environment:{SEMIO_HOST_CAPACITY_GRANT:"new"}}),release:()=>{events.push("release");reserved();},ended:async()=>{events.push("ended");},serve:async()=>false,rebuild:async()=>false});
const settled=async(check:()=>boolean)=>{for(let turn=0;turn<100&&!check();turn++)await new Promise(next=>setTimeout(next,10));};

test("a freshness check is admitted small and grows to the publication size only when a promotion is due",async()=>{
 for(const row of cases){
  const events:string[]=[];let worked=0;
  const outcome=withSealedPromotionCapacityV1({},()=>{},undefined,async(_admitted,_stop,due)=>{
   await Promise.all(Array.from({length:row.dues},()=>due()));
   events.push("work:"+row.dues);worked++;
  },{phased:row.phased,check:()=>row.check??256,read:()=>undefined,declare:(_environment,megabytes)=>{events.push("declare:"+megabytes);return true;},upgrade:async()=>{events.push("upgrade");return row.outcome as "upgraded"|"absent";},reserve:input=>{events.push("reserve:"+(input.quietMegabytes??"-")+"/"+input.megabytes);return handle(events);}});
  if(row.fails)await expect(outcome).rejects.toThrow();else await outcome;
  expect(events,row.mode).toEqual(row.events);
  expect(worked).toBe(row.fails?0:1);
 }
});

test("the peak of a run is stored under the check class, or under the publication class once it was upgraded",async()=>{
 const directory=fresh(),environment={SEMIO_HOST_CAPACITY_DIRECTORY:directory};
 let learn!:(peak:number,outgrown:boolean)=>void;
 const run=(work:(due:()=>Promise<void>)=>Promise<void>)=>withSealedPromotionCapacityV1(environment,()=>{},undefined,async(_admitted,_stop,due)=>work(due),{phased:true,check:()=>256,read:()=>undefined,declare:()=>true,upgrade:async()=>"upgraded",reserve:()=>handle([]),guard:async(_admitted,signal,_directory,report)=>{learn=report!;return{signal,close:()=>{}};}});
 await run(async()=>{learn(80,false);});
 const classes=()=>readHostEstimateStoreV1(directory).classes;
 await settled(()=>classes()["command:tooling-check"]!==undefined);
 expect(classes()["command:tooling-check"]!.samples.map(row=>row.peakMegabytes)).toEqual([80]);
 expect(classes()["command:tooling-publication"]).toBeUndefined();
 await run(async due=>{await due();learn(3900,false);});
 await settled(()=>classes()["command:tooling-publication"]!==undefined);
 expect(classes()["command:tooling-publication"]!.samples.map(row=>row.peakMegabytes)).toEqual([3900]);
 expect(classes()["command:tooling-check"]!.samples).toHaveLength(1);
});

test("a stopped check that outgrew its reservation teaches the stopped class as a lower bound, never the publication class",async()=>{
 const directory=fresh();let learn!:(peak:number,outgrown:boolean)=>void;
 await withSealedPromotionCapacityV1({SEMIO_HOST_CAPACITY_DIRECTORY:directory},()=>{},undefined,async()=>{learn(900,true);},{phased:true,check:()=>256,read:()=>undefined,reserve:()=>handle([]),guard:async(_admitted,signal,_directory,report)=>{learn=report!;return{signal,close:()=>{}};}});
 await settled(()=>readHostEstimateStoreV1(directory).classes["command:tooling-publication-stopped"]!==undefined);
 expect(readHostEstimateStoreV1(directory).classes["command:tooling-publication-stopped"]!.samples.map(row=>row.peakMegabytes)).toEqual([900]);
 expect(readHostEstimateStoreV1(directory).classes["command:tooling-publication"]).toBeUndefined();
 expect(readHostEstimateStoreV1(directory).classes["command:tooling-check"]).toBeUndefined();
});

test("the gate reports the run when no guard measured it",async()=>{
 const directory=fresh(),environment={SEMIO_HOST_CAPACITY_DIRECTORY:directory};
 for(const[executed,expected]of[[false,"command:tooling-check"],[true,"command:tooling-publication"]]as const){
  let report!:(run:never)=>void;
  await withSealedPromotionCapacityV1(environment,()=>{},undefined,async()=>{},{phased:true,check:()=>256,read:()=>undefined,reserve:input=>{report=input.learn as never;return handle([]);}});
  report({status:"ok",executed,peakMegabytes:executed?3800:70,jobs:1} as never);
  await settled(()=>readHostEstimateStoreV1(directory).classes[expected]!==undefined);
  expect(readHostEstimateStoreV1(directory).classes[expected]!.samples.at(-1)!.peakMegabytes).toBe(executed?3800:70);
 }
 let report!:(run:never)=>void,measured!:(peak:number,outgrown:boolean)=>void;
 await withSealedPromotionCapacityV1(environment,()=>{},undefined,async()=>{measured(75,false);},{phased:true,check:()=>256,read:()=>undefined,reserve:input=>{report=input.learn as never;return handle([]);},guard:async(_admitted,signal,_directory,learn)=>{measured=learn!;return{signal,close:()=>{}};}});
 report({status:"ok",executed:false,peakMegabytes:60,jobs:1} as never);
 await settled(()=>readHostEstimateStoreV1(directory).classes["command:tooling-check"]!.samples.length>=2);
 await new Promise(next=>setTimeout(next,50));
 expect(readHostEstimateStoreV1(directory).classes["command:tooling-check"]!.samples.map(row=>row.peakMegabytes).sort()).toEqual([70,75]);
});

test("the check reservation is taught by the checks that promoted nothing and never by publications",async()=>{
 const directory=fresh(),environment={SEMIO_HOST_CAPACITY_DIRECTORY:directory},margin=BUILD_HOST_CAPACITY_POLICY_V1.estimates.marginBasisPoints;
 let learn!:(peak:number,outgrown:boolean)=>void;
 const run=(peak:number,upgraded:boolean)=>withSealedPromotionCapacityV1(environment,()=>{},undefined,async(_admitted,_stop,due)=>{if(upgraded)await due();learn(peak,false);},{phased:true,check:()=>256,read:()=>undefined,declare:()=>true,upgrade:async()=>"upgraded",reserve:()=>handle([]),guard:async(_admitted,signal,_directory,report)=>{learn=report!;return{signal,close:()=>{}};}});
 expect(taughtCheckMegabytesV1(directory,256,5120)).toBe(256);
 await run(3900,true);await settled(()=>readHostEstimateStoreV1(directory).classes["command:tooling-publication"]!==undefined);
 expect(taughtCheckMegabytesV1(directory,256,5120)).toBe(256);
 await run(400,false);await settled(()=>readHostEstimateStoreV1(directory).classes["command:tooling-check"]!==undefined);
 expect(taughtCheckMegabytesV1(directory,256,5120)).toBe(Math.round(400*(10000+margin)/10000));
 await run(4000,false);await settled(()=>readHostEstimateStoreV1(directory).classes["command:tooling-check"]!.samples.length>=2);
 expect(taughtCheckMegabytesV1(directory,256,5120)).toBe(BUILD_HOST_CAPACITY_POLICY_V1.estimates.quietMaximumMegabytes);
});
