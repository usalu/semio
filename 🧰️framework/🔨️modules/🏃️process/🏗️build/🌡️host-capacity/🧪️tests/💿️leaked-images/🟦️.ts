import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {pinnedBuildPolicyV1} from "../📌️policy/🟦️.ts";
import {newHostCapacityIdV1,readHostCapacityPolicyV1,withHostCapacityV1,type HostCapacityOptionsV1,type HostSampleV1} from "../../🟦️.ts";
import cases from "./🔣️.json";

test("closed samples admit without image cleanup and reject obsolete image counts",async()=>{
 using db=new Database(":memory:");
 const oracle=db.query("select case when ?1 is null then 1 else 0 end admitted, 0 sweeps");
 const policy=readHostCapacityPolicyV1(pinnedBuildPolicyV1.hostCapacity);
 for(const row of cases){
  const directory=mkdtempSync(join(tmpdir(),"hc-"));let sweeps=0,samples=0;
  const host={version:1,atMs:Date.now(),platform:"darwin",cores:10,totalMegabytes:32768,availableMegabytes:20000,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:8000,openFilesMaximum:245760,...row.attachedImages===null?{}:{attachedImages:row.attachedImages}} as HostSampleV1;
  const options={directory,policy,request:{id:newHostCapacityIdV1(),operation:"run",priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:256,perJobMegabytes:0,cpuPerJob:1},control:{signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:async()=>{},yieldContinuation:async()=>{}},environment:{LANG:"en_US.UTF-8"},write:()=>{},sample:async()=>{samples++;return {host,swappedOutMegabytes:0};},sweepImages:async()=>{sweeps++;throw Error("image cleanup belongs to Warden");}} as HostCapacityOptionsV1;
  try{let admitted=0;try{admitted=await withHostCapacityV1(options,async handle=>handle.jobs);}catch(error){expect(String(error)).toContain("/attachedImages is not allowed");}const expected=oracle.get(row.attachedImages) as {admitted:number;sweeps:number};expect({admitted,sweeps}).toEqual(expected);expect({admitted,sweeps}).toEqual({admitted:row.admitted,sweeps:row.sweeps});expect(samples).toBe(1);}finally{rmSync(directory,{recursive:true,force:true});}
 }
},30000);
