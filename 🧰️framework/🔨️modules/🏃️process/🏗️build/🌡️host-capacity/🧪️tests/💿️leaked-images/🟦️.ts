import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {pinnedBuildPolicyV1} from "../📌️policy/🟦️.ts";
import {evaluateHostCapacityV1,newHostCapacityIdV1,readHostCapacityPolicyV1,withHostCapacityV1,type HostCapacityOptionsV1,type HostSampleV1} from "../../🟦️.ts";
import cases from "./🔣️.json";

test("closed samples admit without image cleanup and a count at the attach limit waits with the reason attaches",async()=>{
 using db=new Database(":memory:");
 const policy=readHostCapacityPolicyV1(pinnedBuildPolicyV1.hostCapacity),oracle=db.query("select case when ?1 is not null and ?1 >= ?2 then 'attaches' else null end as reason");
 for(const row of cases){
  const directory=mkdtempSync(join(tmpdir(),"hc-"));let sweeps=0,samples=0;
  const host={version:1,atMs:Date.now(),platform:"darwin",cores:10,totalMegabytes:32768,availableMegabytes:20000,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:8000,openFilesMaximum:245760,attachedImages:row.attachedImages} as HostSampleV1;
  const request={id:newHostCapacityIdV1(),operation:"run",priority:"batch" as const,minimumJobs:1,preferredJobs:1,fixedMegabytes:256,perJobMegabytes:0,cpuPerJob:1};
  const expected=(oracle.get(row.attachedImages,policy.attaches.maximum) as {reason:string|null}).reason;
  try{
   expect(expected,row.name).toBe(row.reason);
   const decided=evaluateHostCapacityV1(policy,host,[],[{request,arrivedAtMs:Date.now(),pid:process.pid,startMs:1}],Date.now()).decisions[0]!;
   expect(expected===null?{verdict:decided.verdict}:{verdict:decided.verdict,reason:decided.reason},row.name).toEqual(expected===null?{verdict:"admit"}:{verdict:"wait",reason:expected});
   if(expected===null){
    const options={directory,policy,request,control:{signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:async()=>{},yieldContinuation:async()=>{}},environment:{LANG:"en_US.UTF-8"},write:()=>{},sample:async()=>{samples++;return {host,swappedOutMegabytes:0};},sweepImages:async()=>{sweeps++;throw Error("image cleanup belongs to Warden");}} as HostCapacityOptionsV1;
    expect(await withHostCapacityV1(options,async handle=>handle.jobs),row.name).toBe(1);
    expect({sweeps,samples},row.name).toEqual({sweeps:0,samples:1});
   }
  }finally{rmSync(directory,{recursive:true,force:true});}
 }
});
