/** 🎚️ Contract: a resident service (the MCP stdio server) is booked at what it was admitted with until its measurement settles, then at what its tree holds plus `level.marginMegabytes` of the resident-server table, following the tree up and down, never over the admitted booking. The cases are judged by the Python oracle too.
 * @see ./🔣️.json
 * @see ./🐍️.py */
import {afterAll,expect,test} from "bun:test";
import {mkdtempSync,readFileSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {levelledHostMegabytesV1,newHostCapacityIdV1,readHostCapacityPolicyV1,withHostCapacityV1,type HostSampleV1} from "../../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🟦️.ts";
import {manualHostScheduleV1} from "../../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/⏱️manual-schedule/🟦️.ts";
import {pinnedBuildPolicyV1 as buildPolicy} from "../../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/📌️policy/🟦️.ts";
import table from "../../🔣️.json";
import fixture from "./🔣️.json";

const policy=readHostCapacityPolicyV1(buildPolicy.hostCapacity);
const roots:string[]=[];afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});

test("the table and the policy are those of the cases",()=>{
 expect(table.level.marginMegabytes).toBe(fixture.marginMegabytes);
 expect(policy.memory.elastic).toMatchObject({warmupMilliseconds:fixture.warmupMilliseconds,minimumObservations:fixture.minimumObservations});
});

test("the levelled booking of every case equals the Python oracle",()=>{
 const python=Bun.spawnSync([Bun.which("python3")??"python","-I",join(import.meta.dir,"🐍️.py")]);
 expect(python.exitCode).toBe(0);
 const actual=fixture.cases.map(row=>levelledHostMegabytesV1(policy,fixture.marginMegabytes,row));
 expect(actual).toEqual(fixture.cases.map(row=>row.expected));
 expect(JSON.parse(python.stdout.toString())).toEqual(actual);
});

test("the gate levels the grant file of a service and follows its tree",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"semio-level-"));roots.push(directory);
 const manual=manualHostScheduleV1(10),control={signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:async()=>undefined,yieldContinuation:async()=>undefined};
 const id=newHostCapacityIdV1(),row=()=>JSON.parse(readFileSync(join(directory,"grants",id+".json"),"utf8")).reservedMegabytes as number;
 let held=244;
 const sample=async()=>({host:{version:1,atMs:manual.now(),platform:"darwin",cores:10,totalMegabytes:32768,availableMegabytes:20000,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:8000,openFilesMaximum:245760,attachedImages:null} as HostSampleV1,swappedOutMegabytes:0});
 await manual.drive(withHostCapacityV1({directory,policy,control,environment:{LANG:"en_US.UTF-8"},write:()=>undefined,schedule:manual.schedule,now:manual.now,sample,observe:async()=>held,children:()=>[],level:table.level,
  request:{id,operation:"interactive-service",priority:"interactive",minimumJobs:1,preferredJobs:1,fixedMegabytes:1024,perJobMegabytes:0,cpuPerJob:1,retainReservation:true,label:"root:dev mcp stdio"}},async()=>{
   const beats=async(count:number)=>{for(let beat=0;beat<count;beat++)await manual.schedule.delay(policy.wait.heartbeatMilliseconds,control.signal);};
   expect(row()).toBe(1024);
   await beats(Math.ceil(fixture.warmupMilliseconds/policy.wait.heartbeatMilliseconds)+fixture.minimumObservations);
   expect(row()).toBe(372);
   held=300;await beats(2);expect(row()).toBe(428);
   held=200;await beats(2);expect(row()).toBe(328);
  }));
},60_000);
