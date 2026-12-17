/** 🪫️ Contract: a request that asks for more than this host can ever give out never waits for ever. With a declared minimum that fits it is admitted at once with what the host has (the bypass time of requests without a minimum is not awaited); with a minimum that does not fit it is refused after `wait.unreachableMilliseconds` with the English and German error. A request without a declared minimum is the case that waited for 28 minutes: the gate cannot tell how far it may shrink.
 * @see ../🚫️unfittable-request/🟦️.ts */
import {afterAll,expect,test} from "bun:test";
import {mkdtempSync,realpathSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {newHostCapacityIdV1,readHostCapacityPolicyV1,withHostCapacityV1,type HostRequestV1,type HostSampleV1} from "../../🟦️.ts";
import {pinnedBuildPolicyV1 as buildPolicy} from "../📌️policy/🟦️.ts";

const roots:string[]=[];
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const policy=readHostCapacityPolicyV1({...buildPolicy.hostCapacity,wait:{...buildPolicy.hostCapacity.wait,pollMilliseconds:10,progressMilliseconds:20,bypassMilliseconds:600000,unreachableMilliseconds:150,sampleMaximumAgeMilliseconds:0}});
const host=(availableMegabytes:number):HostSampleV1=>({version:1,atMs:Date.now(),platform:"darwin",cores:10,totalMegabytes:16384,availableMegabytes,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:8000,openFilesMaximum:245760});
const ask=(fixedMegabytes:number,minimumMegabytes:number):HostRequestV1=>({id:newHostCapacityIdV1(),operation:"exec",priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes,perJobMegabytes:0,cpuPerJob:1,minimumMegabytes} as HostRequestV1);
const admit=async(asked:HostRequestV1,language:string)=>{
 const directory=mkdtempSync(join(realpathSync(tmpdir()),"declared-minimum-")),lines:string[]=[];roots.push(directory);
 const control={signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:async()=>undefined,yieldContinuation:async()=>undefined};
 const handle=await withHostCapacityV1({directory,policy,request:asked,control,environment:{LANG:language},write:line=>lines.push(line),sample:async()=>({host:host(5660),swappedOutMegabytes:0})},async granted=>granted);
 return {handle,lines};
};

test("a request above what the host can give out, with a declared minimum that fits, is admitted reduced at once",async()=>{
 const started=Date.now(),{handle,lines}=await admit(ask(8192,1536),"en_US.UTF-8");
 expect(handle.reservedMegabytes).toBeGreaterThanOrEqual(1536);expect(handle.reservedMegabytes).toBeLessThan(8192);
 expect(Date.now()-started).toBeLessThan(10000);
 expect(lines.some(line=>line.includes("of 8192 MB")),lines.join("\n")).toBe(true);
});

test("a request whose declared minimum can never fit is refused in both languages instead of waiting",async()=>{
 const started=Date.now();
 for(const [language,marker] of [["en_US.UTF-8","waiting longer cannot help"],["de_DE.UTF-8","Warten hilft nicht"]] as const){
  const error=await admit(ask(8192,7000),language).then(()=>undefined,failure=>failure as Error);
  expect(error?.message??"",language).toContain(marker);
 }
 expect(Date.now()-started).toBeLessThan(10000);
});
