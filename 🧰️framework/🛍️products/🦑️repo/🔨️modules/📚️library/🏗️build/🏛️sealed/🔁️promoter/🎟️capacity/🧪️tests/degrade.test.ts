import{Database}from"bun:sqlite";
import growthCases from "./phased-growth-progress.json" with {type:"json"};
import{afterAll,expect,test}from"bun:test";
import{mkdtempSync,rmSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{hostEstimateLineageV1,readHostEstimateStoreV1,recordHostOutcomeV1,updateHostEstimateStoreV1}from"../../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📐️estimates/🟦️.ts";
import{sealedPolicyV1}from"../../../🟦️.ts";
import{sizedPublicationV1,withSealedPromotionCapacityV1}from"../🟦️.ts";
import{BUILD_HOST_CAPACITY_POLICY_V1}from"../../../../🌡️host-capacity/🎛️control/🟦️.ts";

const roots:string[]=[],fresh=()=>{const root=mkdtempSync(join(tmpdir(),"degrade-"));roots.push(root);return root;};
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const rules={...sealedPolicyV1.promotion.verify.publication,degradeAfterMilliseconds:40,deferAfterMilliseconds:260};
const size=(megabytes:number,segmentMegabytes=2048)=>({megabytes,segmentMegabytes,capMegabytes:megabytes,basis:"learned" as const});
const unreached=(events:string[],name:string)=>(input:{megabytes?:number;signal?:AbortSignal})=>{
 events.push(name+":"+input.megabytes);
 return{granted:new Promise<never>((_resolve,reject)=>{input.signal?.addEventListener("abort",()=>reject(input.signal!.reason),{once:true});}),release:()=>{events.push("release:"+input.megabytes);},ended:async()=>{},serve:async()=>false,rebuild:async()=>false};
};
const reachable=(events:string[],mine:(megabytes:number)=>boolean)=>(input:{megabytes?:number;signal?:AbortSignal;priority?:string})=>mine(input.megabytes!)?{granted:Promise.resolve({jobs:1,megabytes:input.megabytes!,environment:{SEMIO_HOST_CAPACITY_GRANT:"new"}}),release:()=>{events.push("release:"+input.megabytes+":"+input.priority);},ended:async()=>{},serve:async()=>false,rebuild:async()=>false}:unreached(events,"reserve")(input);

test("a publication of the background class asks in that class and a foreground publication, which a command waits for, asks in the tooling class",async()=>{
 const seen:string[]=[];
 for(const background of[true,false,undefined])await withSealedPromotionCapacityV1({},()=>{},undefined,async()=>{},{...background===undefined?{}:{background},read:()=>undefined,reserve:input=>{seen.push(input.priority!);return reachable([],()=>true)(input) as never;}});
 expect(seen).toEqual(["background","tooling","tooling"]);
});

test("a detached promotion (the environment of the group promoter and the refresh worker) asks in the background class without any port, a foreground one in the tooling class",async()=>{
 const seen:string[]=[];
 for(const environment of[{SEMIO_SEALED_BACKGROUND_PROMOTION:"1"},{SEMIO_SEALED_BACKGROUND_PROMOTION:"0"},{}])await withSealedPromotionCapacityV1(environment,()=>{},undefined,async()=>{},{read:()=>undefined,reserve:input=>{seen.push(input.priority!);return reachable([],()=>true)(input) as never;}});
 expect(seen).toEqual(["background","tooling","tooling"]);
});

test("the size follows the stored peaks of the machine under the cap of its memory and a stopped run teaches its own class",async()=>{
 const directory=fresh(),environment={SEMIO_HOST_CAPACITY_DIRECTORY:directory,SEMIO_HOST_CAPACITY_TOTAL_MEGABYTES:"16384"},policy=BUILD_HOST_CAPACITY_POLICY_V1;let at=Date.now();
 const teach=async(name:string,peak:number)=>updateHostEstimateStoreV1(directory,policy,store=>recordHostOutcomeV1(policy,store,hostEstimateLineageV1("command",name),{operation:"command",jobs:1,peakMegabytes:peak,defaultMegabytes:5120,activeMilliseconds:1000,peakAtMilliseconds:1000,endedAtMs:at++,keepPeak:true}),{now:Date.now});
 expect(sizedPublicationV1(directory,environment,1024)).toMatchObject({megabytes:1024,basis:"flat",sections:true});
 for(const peak of[3754,3942,3962,4031])await teach("tooling-publication",peak);
 expect(sizedPublicationV1(directory,environment,1536)).toMatchObject({megabytes:2048,basis:"capped"});
 await teach("tooling-publication-stopped",6555);
 expect(sizedPublicationV1(directory,environment,1536)).toMatchObject({megabytes:2048,basis:"capped"});
 expect(readHostEstimateStoreV1(directory).classes["command:tooling-publication"]!.samples.map(row=>row.peakMegabytes)).not.toContain(6555);
 expect(sizedPublicationV1(directory,{...environment,SEMIO_HOST_CAPACITY_TOTAL_MEGABYTES:"32768"},5120).megabytes).toBe(2048);
});

test("an explicit publication that does not get its size degrades to the segmented size and works in that mode",async()=>{
 const events:string[]=[];let mode="";
 await withSealedPromotionCapacityV1({},()=>{},undefined,async(_admitted,_stop,due)=>{await due();mode=due.mode();events.push("work");},{rules,read:()=>undefined,size:()=>size(4435),reserve:reachable(events,megabytes=>megabytes===2048) as never});
 expect(events).toEqual(["reserve:4435","release:4435","work","release:2048:tooling"]);
 expect(mode).toBe("segmented");
});

test("a publication that gets its size works in full mode and never reserves the segment",async()=>{
 const events:string[]=[];let mode="";
 await withSealedPromotionCapacityV1({},()=>{},undefined,async(_admitted,_stop,due)=>{mode=due.mode();},{rules,read:()=>undefined,size:()=>size(4435),reserve:reachable(events,()=>true) as never});
 expect(events).toEqual(["release:4435:tooling"]);
 expect(mode).toBe("full");
});

test("a publication that gets neither size is deferred with a typed refusal and holds nothing",async()=>{
 const events:string[]=[];let worked=false;const began=Date.now();
 const outcome=withSealedPromotionCapacityV1({},()=>{},undefined,async()=>{worked=true;},{rules,read:()=>undefined,size:()=>size(4435),reserve:unreached(events,"reserve") as never});
 await expect(outcome).rejects.toMatchObject({code:"SEMIO_PUBLICATION_DEFERRED"});
 expect(worked).toBe(false);
 expect(events).toEqual(["reserve:4435","release:4435","reserve:2048","release:2048"]);
 expect(Date.now()-began).toBeGreaterThanOrEqual(rules.deferAfterMilliseconds-20);
});

test("a size that has no smaller one waits once until the deferral",async()=>{
 const events:string[]=[];
 await expect(withSealedPromotionCapacityV1({},()=>{},undefined,async()=>{},{rules,read:()=>undefined,size:()=>size(1536,1536),reserve:unreached(events,"reserve") as never})).rejects.toMatchObject({code:"SEMIO_PUBLICATION_DEFERRED"});
 expect(events).toEqual(["reserve:1536","release:1536"]);
});

test("a phased promotion that is due grows in the fair queue; a partial growth to what is free runs segmented and teaches the segmented class, never the publication peak",async()=>{
 for(const[reserved,expected]of[[4435,"full"],[3300,"segmented"]]as const){
  const directory=fresh(),events:string[]=[];let learn!:(peak:number,outgrown:boolean)=>void,mode="";
  await withSealedPromotionCapacityV1({SEMIO_HOST_CAPACITY_DIRECTORY:directory},()=>{},undefined,async(_admitted,_stop,due)=>{
   await due();await due();mode=due.mode();learn(2100,false);
  },{rules,phased:true,check:()=>256,read:((environment:Record<string,string|undefined>)=>environment.SEMIO_HOST_CAPACITY_GRANT==="new"?{id:"new",reservedMegabytes:reserved,cpu:1}:undefined) as never,size:()=>size(4435),reserve:reachable(events,()=>true) as never,declare:(_environment,megabytes)=>{events.push("declare:"+megabytes);return true;},upgrade:async()=>{events.push("upgrade");return"upgraded";},guard:async(_admitted,signal,_directory,report)=>{learn=report!;return{signal,close:()=>{}};}});
  expect(events).toEqual(["declare:4435","upgrade","release:4435:tooling"]);
  expect(mode).toBe(expected);
  await new Promise(next=>setTimeout(next,50));
  const classes=readHostEstimateStoreV1(directory).classes;
  expect(classes["command:tooling-publication"]?.samples.map(row=>row.peakMegabytes)).toEqual((expected==="full"?[2100]:undefined) as never);
  expect(classes["command:tooling-publication-segmented"]?.samples.map(row=>row.peakMegabytes)).toEqual((expected==="segmented"?[2100]:undefined) as never);
  expect(classes["command:tooling-check"]).toBeUndefined();
 }
});

test("a phased promotion whose upgrade never fits ends with the typed refusal after the deferral",async()=>{
 const events:string[]=[];
 const outcome=withSealedPromotionCapacityV1({},()=>{},undefined,async(_admitted,_stop,due)=>{await due();},{rules,phased:true,check:()=>256,read:()=>undefined,size:()=>size(4435),reserve:reachable(events,()=>true) as never,declare:()=>true,upgrade:async(signal)=>{await new Promise((_resolve,reject)=>(signal as AbortSignal).addEventListener("abort",()=>reject((signal as AbortSignal).reason),{once:true}));return"upgraded";}});
 await expect(outcome).rejects.toMatchObject({code:"SEMIO_PUBLICATION_DEFERRED"});
 expect(events).toEqual(["release:4435:tooling","release:2048:tooling"]);
});

test("cancelling the start while a publication waits ends the wait without a deferral",async()=>{
 const stop=new AbortController(),events:string[]=[];
 const outcome=withSealedPromotionCapacityV1({},()=>{},stop.signal,async()=>{},{rules,read:()=>undefined,size:()=>size(4435),reserve:unreached(events,"reserve") as never});
 setTimeout(()=>stop.abort(Error("cancelled by the user")),10);
 await expect(outcome).rejects.toThrow("cancelled by the user");
 expect(events).toEqual(["reserve:4435","release:4435"]);
});

test("a publication whose queue progresses is not deferred at the deferral time: its attempt and its place in the queue are kept and it is served when the memory comes",async()=>{
 const events:string[]=[],progressing={...rules,progressWindowMilliseconds:120,deferMaximumMilliseconds:2000};let grant!:(value:unknown)=>void,onWait!:(facts:{queued:number;active:number;spareMegabytes:number})=>void;
 const reserve=(input:{megabytes?:number;signal?:AbortSignal;priority?:string;onWait?:typeof onWait})=>{
  events.push("reserve:"+input.megabytes);
  if(input.megabytes===2048)onWait=input.onWait!;
  return{granted:new Promise<unknown>((resolve,reject)=>{if(input.megabytes===2048)grant=resolve;input.signal?.addEventListener("abort",()=>reject(input.signal!.reason),{once:true});}),release:()=>{events.push("release:"+input.megabytes);},ended:async()=>{},serve:async()=>false,rebuild:async()=>false};
 };
 const outcome=withSealedPromotionCapacityV1({},()=>{},undefined,async()=>{events.push("work");},{rules:progressing,read:()=>undefined,size:()=>size(4435),reserve:reserve as never});
 await new Promise(next=>setTimeout(next,rules.degradeAfterMilliseconds+20));
 for(let queued=5;queued>=2;queued--){onWait({queued,active:3,spareMegabytes:100});await new Promise(next=>setTimeout(next,Math.ceil(rules.deferAfterMilliseconds/4)));}
 expect(events).toEqual(["reserve:4435","release:4435","reserve:2048"]);
 grant({jobs:1,megabytes:2048,environment:{SEMIO_HOST_CAPACITY_GRANT:"late"}});
 await outcome;
 expect(events).toEqual(["reserve:4435","release:4435","reserve:2048","work","release:2048"]);
});

test("a publication whose queue stands still is deferred at the deferral time, and one that progresses is deferred at the absolute bound at the latest",async()=>{
 const progressing={...rules,progressWindowMilliseconds:120,deferMaximumMilliseconds:420};let onWait!:(facts:{queued:number;active:number;spareMegabytes:number})=>void,queued=100;
 const reserve=(input:{megabytes?:number;signal?:AbortSignal;onWait?:typeof onWait})=>{if(input.megabytes===2048)onWait=input.onWait!;return{granted:new Promise<never>((_resolve,reject)=>{input.signal?.addEventListener("abort",()=>reject(input.signal!.reason),{once:true});}),release:()=>{},ended:async()=>{},serve:async()=>false,rebuild:async()=>false};};
 const began=Date.now(),outcome=withSealedPromotionCapacityV1({},()=>{},undefined,async()=>{},{rules:progressing,read:()=>undefined,size:()=>size(4435),reserve:reserve as never});
 const feeding=setInterval(()=>{onWait?.({queued:queued--,active:3,spareMegabytes:100});},30);
 await expect(outcome).rejects.toMatchObject({code:"SEMIO_PUBLICATION_DEFERRED"});
 clearInterval(feeding);
 expect(Date.now()-began).toBeGreaterThanOrEqual(progressing.deferMaximumMilliseconds-20);
 expect(Date.now()-began).toBeLessThan(progressing.deferMaximumMilliseconds+400);
 const still=Date.now(),standing=withSealedPromotionCapacityV1({},()=>{},undefined,async()=>{},{rules:progressing,read:()=>undefined,size:()=>size(4435),reserve:((input:{megabytes?:number;signal?:AbortSignal;onWait?:(facts:{queued:number;active:number;spareMegabytes:number})=>void})=>{input.onWait?.({queued:4,active:3,spareMegabytes:100});return{granted:new Promise<never>((_resolve,reject)=>{input.signal?.addEventListener("abort",()=>reject(input.signal!.reason),{once:true});}),release:()=>{},ended:async()=>{},serve:async()=>false,rebuild:async()=>false};}) as never});
 await expect(standing).rejects.toMatchObject({code:"SEMIO_PUBLICATION_DEFERRED"});
 expect(Date.now()-still).toBeLessThan(progressing.deferAfterMilliseconds+progressing.progressWindowMilliseconds+200);
});

test("the segmented reservation is right-sized from the segmented peaks the machine stored, between the floor and the first size",async()=>{
 const directory=fresh(),environment={SEMIO_HOST_CAPACITY_DIRECTORY:directory,SEMIO_HOST_CAPACITY_TOTAL_MEGABYTES:"16384"},policy=BUILD_HOST_CAPACITY_POLICY_V1;let at=Date.now();
 const teach=async(peak:number)=>updateHostEstimateStoreV1(directory,policy,store=>recordHostOutcomeV1(policy,store,hostEstimateLineageV1("command","tooling-publication-segmented"),{operation:"command",jobs:1,peakMegabytes:peak,defaultMegabytes:2048,activeMilliseconds:1000,peakAtMilliseconds:1000,endedAtMs:at++,keepPeak:true}),{now:Date.now});
 expect(sizedPublicationV1(directory,environment,1024).segmentMegabytes).toBe(1024);
 await teach(800);
 expect(sizedPublicationV1(directory,environment,5120).segmentMegabytes).toBe(880);
 await teach(300);
 expect(sizedPublicationV1(directory,environment,5120).segmentMegabytes).toBe(880);
 await teach(1300);
 expect(sizedPublicationV1(directory,environment,5120).segmentMegabytes).toBe(1430);
 await teach(2600);
 expect(sizedPublicationV1(directory,environment,5120).segmentMegabytes).toBe(2048);
});

test.each(growthCases)("phased tooling growth preserves its funded queue only on scoped progress %#",async row=>{
 const db=new Database(":memory:");
 const oracle=db.query("select (?1 and ?2 >= ?3) as settles").get(Number(row.scoped),row.spareGain,rules.progressSpareMegabytes) as {settles:number};
 db.close();
 expect(Boolean(oracle.settles)).toBe(row.settles);
 const scopedRules={...rules,deferAfterMilliseconds:180,progressWindowMilliseconds:100,deferMaximumMilliseconds:400};
 let observe!:(facts:{queued:number;active:number;spareMegabytes:number})=>void;
 let upgrades=0,reservations=0,ended=false;
 const task=withSealedPromotionCapacityV1({},()=>{},undefined,async(_admitted,_stop,due)=>{await due();ended=true;},{
  rules:scopedRules,phased:true,progressiveGrowth:row.scoped,
  check:()=>256,read:()=>undefined,size:()=>size(2048),declare:()=>true,
  reserve:input=>{reservations++;observe=input.onWait as unknown as typeof observe;return reachable([],()=>true)(input) as never;},
  upgrade:async signal=>{
   upgrades++;
   observe({queued:5,active:8,spareMegabytes:234});
   await new Promise<void>((resolve,reject)=>{
    const timers=[setTimeout(()=>observe({queued:5,active:8,spareMegabytes:234+row.spareGain}),130),setTimeout(resolve,220)];
    (signal as AbortSignal).addEventListener("abort",()=>{for(const timer of timers)clearTimeout(timer);reject((signal as AbortSignal).reason);},{once:true});
   });
   return "upgraded";
  },
 });
 if(row.settles)await task;
 else await expect(task).rejects.toMatchObject({code:"SEMIO_PUBLICATION_DEFERRED"});
 const asks=row.scoped?1:2;
 expect({reservations,upgrades,ended}).toEqual({reservations:asks,upgrades:asks,ended:row.settles});
});
