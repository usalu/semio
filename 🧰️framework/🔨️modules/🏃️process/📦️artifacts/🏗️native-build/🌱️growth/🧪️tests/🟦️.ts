import {expect,test} from "bun:test";
import fixture from "./🔣️.json" with {type:"json"};
import {growthReleaseCountV1,growthStepV1,growthTargetV1,runGrowthV1,type GrowthPortsV1} from "../🟦️.ts";

test("the growth steps of the fixture",()=>{for(const row of fixture.steps)expect({name:row.name,step:growthStepV1(row.input)}).toEqual({name:row.name,step:row.expect});});
test("the releases of the fixture",()=>{for(const row of fixture.releases)expect({name:row.name,count:growthReleaseCountV1(row.input)}).toEqual({name:row.name,count:row.expect});});
test("the targets of the fixture",()=>{for(const row of fixture.targets)expect({name:row.name,target:growthTargetV1({cores:row.host.cores,availableMegabytes:row.host.availableMegabytes,pressure:row.host.pressure as "normal"|"warn"|"critical"|null,grantedJobs:null,grantedMegabytes:null,reservedJobMegabytes:null,unitMegabytes:row.host.unitMegabytes},row.running)}).toEqual({name:row.name,target:row.expect});});

test("the controller runs of the fixture",async()=>{
 for(const run of fixture.runs){
  const stop=new AbortController(),requests:{megabytes:number;floorMegabytes:number}[]=[],resizes:number[]=[],sleeps:number[]=[];let released=0,call=0,holds=0,revoke:AbortController|undefined;
  const ports:GrowthPortsV1={
   granted:run.granted,unitMegabytes:()=>run.unitMegabytes,intervalMilliseconds:5000,waitMilliseconds:4000,refusedBackoffMilliseconds:15000,..."maximumFailures" in run?{maximumFailures:run.maximumFailures}:{},
   target:async()=>run.targets[Math.min(call++,run.targets.length-1)]!,
   hold:async request=>{
    requests.push({megabytes:request.megabytes,floorMegabytes:request.floorMegabytes});
    const kind=run.holds[Math.min(holds++,run.holds.length-1)]!;
    if(kind==="fail")throw new Error("worker exited 2");
    if(kind==="refuse")return {granted:false,reason:"timeout"};
    revoke=new AbortController();
    const megabytes=kind==="partial"?1024:request.megabytes;
    return {granted:true,megabytes,release:()=>{released++;},revoked:revoke.signal};
   },
   resize:tokens=>{resizes.push(tokens);},
   sleep:async milliseconds=>{
    sleeps.push(milliseconds);
    const kind=run.holds[Math.min(holds-1,run.holds.length-1)];
    if(kind==="grant-then-revoke"&&sleeps.length===1&&revoke)revoke.abort();
    if(sleeps.length>=run.iterations)stop.abort();
   },
  };
  await runGrowthV1(ports,stop.signal);
  expect({name:run.name,requests,resizes,released,sleeps}).toEqual({name:run.name,...run.expect});
 }
});


test("a typed immutable contract mismatch stops only growth, while pressure still retries",async()=>{
 const stop=new AbortController(),sleeps:number[]=[],seen:string[]=[];let calls=0;
 const ports:GrowthPortsV1={granted:1,unitMegabytes:()=>512,intervalMilliseconds:5,waitMilliseconds:4,refusedBackoffMilliseconds:15,target:async()=>2,hold:async()=>{calls++;return {granted:false,reason:calls===1?"timeout":"contract-mismatch"};},resize:()=>{},sleep:async ms=>{sleeps.push(ms);if(sleeps.length>3)stop.abort();},report:line=>seen.push(line)};
 await runGrowthV1(ports,stop.signal);expect(calls).toBe(2);expect(sleeps).toEqual([15]);expect(seen.join(" ")).toContain("contract");
});


test("contract mismatch retires previously booked job tokens before controller exit",async()=>{
 const stop=new AbortController(),sizes:number[]=[];let calls=0,released=0;
 const ports:GrowthPortsV1={granted:1,unitMegabytes:()=>512,intervalMilliseconds:5,waitMilliseconds:4,refusedBackoffMilliseconds:15,target:async jobs=>jobs+1,hold:async()=>++calls===1?{granted:true,megabytes:512,release:()=>{released++;},revoked:new AbortController().signal}:{granted:false,reason:"contract-mismatch"},resize:n=>sizes.push(n),sleep:async()=>{if(calls>3)stop.abort();}};
 await runGrowthV1(ports,stop.signal);expect(calls).toBe(2);expect(sizes).toEqual([2,1]);expect(released).toBe(1);
});
