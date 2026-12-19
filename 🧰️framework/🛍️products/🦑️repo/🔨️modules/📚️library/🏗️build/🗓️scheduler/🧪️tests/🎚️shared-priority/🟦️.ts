import {expect,test} from "bun:test";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {spawnSync} from "node:child_process";
import fixture from "./🔣️.json" with {type:"json"};
import base from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🧫️fixtures/🔣️.json";
import {withHostCapacityV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🟦️.ts";
import {applyHostTopMarksV1,evaluateHostCapacityV1,hostPriorityOrderV1,orderHostWaitersV1,readHostCapacityPolicyV1,type HostGrantV1,type HostSampleV1,type HostWaiterV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts";
import {readHostTopMarksV1,readWaiters,writeHostTopMarkV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📖️status/🟦️.ts";
import {applySchedulerEventV1,decideSubmitV1,decideTickV1,emptySchedulerStateV1,SCHEDULER_POLICY_V1,type JobRequestV1} from "../../🟦️.ts";
import {requireTestToolV1} from "../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";

const oracle=join(import.meta.dir,"🐍️.py"),run=()=>{const result=spawnSync(requireTestToolV1("python"),["-I",oracle,join(import.meta.dir,"🔣️.json")],{encoding:"utf8"});expect(result.status,result.stderr).toBe(0);return JSON.parse(result.stdout) as {orders:Record<string,string[]>;ranks:Record<string,number>};};
const request=(id:string,priority:HostWaiterV1["request"]["priority"],megabytes:number)=>({id,operation:"command",priority,minimumJobs:1,preferredJobs:1,fixedMegabytes:megabytes,perJobMegabytes:0,cpuPerJob:1}) as HostWaiterV1["request"];

test("the service order of the memory queue equals the Python oracle for every class, grow request and arrival, top first",()=>{
 const expected=run().orders;
 for(const row of fixture.orders){
  const waiters=row.waiters.map(w=>({request:request(w.id,w.priority as never,100),arrivedAtMs:w.arrival,pid:1,...("grow" in w&&w.grow?{grow:true}:{})}) as HostWaiter);
  expect(orderHostWaitersV1(waiters).map(w=>w.request.id),row.id).toEqual(expected[row.id]!);
 }
});
type HostWaiter=HostWaiterV1;

test("the scheduler and the memory queue rank every class by the same table, equal to the Python oracle",()=>{
 const expected=run().ranks;
 for(const name of fixture.classes)expect(0-hostPriorityOrderV1(name),name).toBe(expected[name]!);
 const policy=SCHEDULER_POLICY_V1,state=emptySchedulerStateV1(),host={budgetMegabytes:100};
 const job=(id:string,priority:JobRequestV1["priority"]):JobRequestV1=>({id,agent:id,workspace:"w",class:"compile",priority,depth:0,key:id,estimate:{class:"c",floorMegabytes:0,limitMegabytes:60}});
 for(const[id,priority]of[["b","background"],["a","agent"],["i","interactive"]] as const)for(const event of decideSubmitV1(policy,state,job(id,priority),0).events)applySchedulerEventV1(policy,state,event);
 applySchedulerEventV1(policy,state,{type:"prioritized",at:1,jobId:"b",priority:"top"});
 const started=decideTickV1({...policy,maxConcurrent:1},state,2,host).flatMap(event=>event.type==="started"?[event.jobId]:[]);
 expect(started).toEqual(["b"]);
});

const world=(marks:readonly string[])=>{
 const w=fixture.world,policy=readHostCapacityPolicyV1(base.policy as never),now=w.nowMs;
 const holder={id:"holderxx",operation:"command",jobs:1,cpu:1,reservedMegabytes:w.holderMegabytes,admittedAtMs:now-600000,arrivedAtMs:now-600000,observedMegabytes:w.holderMegabytes,pid:1,bootAtMs:0,retainReservation:true,priority:"batch"} as HostGrantV1;
 const host={version:1,atMs:now,platform:"darwin",cores:16,totalMegabytes:w.totalMegabytes,availableMegabytes:w.totalMegabytes-w.holderMegabytes,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:0,openFiles:1000,openFilesMaximum:245760,attachedImages:null} as unknown as HostSampleV1;
 const waiters=applyHostTopMarksV1([{request:request("bigxxxxx","batch",w.topMegabytes),arrivedAtMs:now-1000,pid:2},{request:request("smallxxx","batch",w.smallMegabytes),arrivedAtMs:now-500,pid:3}] as HostWaiterV1[],marks);
 return evaluateHostCapacityV1(policy,host,[holder],waiters,now).decisions.map(row=>[row.id,row.verdict] as const);
};

test("while a top memory request waits, no smaller request is admitted past it; without the mark the small one backfills",()=>{
 expect(world([])).toEqual([["bigxxxxx","wait"],["smallxxx","admit"]]);
 expect(world(["bigxxxxx"])).toEqual([["bigxxxxx","wait"],["smallxxx","wait"]]);
 expect(world(["smallxxx"]).map(row=>row[0])[0]).toBe("smallxxx");
});

test("top marks name a request id, session or label, expire, are replaced atomically and cleared by another class",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"top-marks-"));
 try{
  await writeHostTopMarkV1(directory,"a",true,1000);await writeHostTopMarkV1(directory,"b",true,2000);
  expect(readHostTopMarksV1(directory,3000).map(row=>row.target)).toEqual(["a","b"]);
  await writeHostTopMarkV1(directory,"a",false,3000);expect(readHostTopMarksV1(directory,3000).map(row=>row.target)).toEqual(["b"]);
  expect(readHostTopMarksV1(directory,2000+21600000)).toEqual([]);
  const waiters=[{request:{...request("r1","batch",1),label:"core:build"},arrivedAtMs:1,pid:1,session:"w.s1"},{request:request("r2","batch",1),arrivedAtMs:2,pid:2}] as HostWaiterV1[];
  expect(applyHostTopMarksV1(waiters,["core:build"]).map(w=>w.request.priority)).toEqual(["top","batch"]);
  expect(applyHostTopMarksV1(waiters,["w.s1"]).map(w=>w.request.priority)).toEqual(["top","batch"]);
  expect(applyHostTopMarksV1(waiters,["r2"]).map(w=>w.request.priority)).toEqual(["batch","top"]);
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("the children of a top job are top: a memory request carries the job token of its environment and a live top mark of the job makes it top, without any mark of its own",async()=>{
 const w=fixture.world,policy=readHostCapacityPolicyV1({...base.policy,wait:{...base.policy.wait,pollMilliseconds:10,sampleMaximumAgeMilliseconds:0}} as never),directory=mkdtempSync(join(tmpdir(),"inherit-")),controller=new AbortController();
 const host={version:1,atMs:Date.now(),platform:process.platform,cores:10,totalMegabytes:w.totalMegabytes,availableMegabytes:1000,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:null,openFilesMaximum:null,attachedImages:null};
 const control={signal:controller.signal,remainingMilliseconds:()=>null,publish:()=>undefined,yieldContinuation:()=>new Promise<void>(done=>setImmediate(done))};
 try{
  const waiting=withHostCapacityV1({directory,policy,request:request("childxxx","batch",w.topMegabytes),control,environment:{SEMIO_SCHEDULED_JOB:"job-17"},sample:async()=>({host,swappedOutMegabytes:0}),write:()=>undefined} as never,async()=>"ran").catch(()=>"cancelled");
  let rows:HostWaiterV1[]=[];
  for(let attempt=0;attempt<200&&rows.length===0;attempt++){await new Promise(resolve=>setTimeout(resolve,10));rows=readWaiters(directory,Date.now(),policy,undefined,false);}
  expect(rows.map(row=>[row.request.id,row.request.inherit,row.request.priority])).toEqual([["childxxx","job-17","batch"]]);
  await writeHostTopMarkV1(directory,"job-17",true,Date.now());
  expect(readWaiters(directory,Date.now(),policy,undefined,false).map(row=>row.request.priority)).toEqual(["top"]);
  await writeHostTopMarkV1(directory,"job-17",false,Date.now());
  expect(readWaiters(directory,Date.now(),policy,undefined,false).map(row=>row.request.priority)).toEqual(["batch"]);
  controller.abort();expect(await waiting).toBe("cancelled");
 }finally{controller.abort();rmSync(directory,{recursive:true,force:true});}
});
