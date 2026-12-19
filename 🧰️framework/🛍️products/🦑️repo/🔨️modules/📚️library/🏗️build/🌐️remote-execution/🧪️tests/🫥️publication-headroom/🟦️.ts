/** 🫥️ Contract: the tooling publication of a machine never takes its headroom for the work of the fleet. An idle 16 GB mini whose own publication waits for its reservation keeps reporting headroom while the publication is a background one, and a publication a command waits for (batch) still holds the lent class back.
 * @see ../../🌡️load/🟦️.ts
 * @see ../../../🌡️host-capacity/🟦️.ts */
import {afterAll,expect,test} from "bun:test";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {setTimeout as sleep} from "node:timers/promises";
import {newHostCapacityIdV1,readHostCapacityPolicyV1,readHostCapacityStatusV1,withHostCapacityV1,type HostSampleV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🌡️host-capacity/🟦️.ts";
import {buildRemoteExecutionLoadReportV1,evaluateRemoteExecutionAdmissionV1,remoteExecutionRefusalTextV1,type RemoteExecutionHostViewV1} from "../../🌡️load/🟦️.ts";
import {reserveRootCommandCapacityV1,upgradeBuildCapacityV1} from "../../../🌡️host-capacity/🟦️.ts";
import {BUILD_HOST_CAPACITY_POLICY_V1} from "../../../🌡️host-capacity/🎛️control/🟦️.ts";

const roots:string[]=[],fresh=()=>{const root=mkdtempSync(join(tmpdir(),"publication-headroom-"));roots.push(root);return root;};
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const view=(waiters:RemoteExecutionHostViewV1["waiters"]=[],available=7800):RemoteExecutionHostViewV1=>({host:{version:1,atMs:0,platform:"darwin",cores:10,totalMegabytes:16384,availableMegabytes:available,pressure:"normal",swapUsedMegabytes:100,swapOutMegabytesPerSecond:0,load:0.6,openFiles:1000,openFilesMaximum:200000,attachedImages:null},grants:[],waiters} as never);
const waiter=(priority:string,megabytes:number,id="publication"):RemoteExecutionHostViewV1["waiters"][number]=>({request:{id,operation:"command",priority,minimumJobs:1,preferredJobs:1,fixedMegabytes:megabytes,perJobMegabytes:0,cpuPerJob:1,label:"tooling publication"},arrivedAtMs:0,pid:process.pid,startMs:0} as never);
const verdict=(one:RemoteExecutionHostViewV1)=>evaluateRemoteExecutionAdmissionV1({view:one,running:0,concurrency:10,nowMs:0,megabytes:256});
const report=(one:RemoteExecutionHostViewV1)=>buildRemoteExecutionLoadReportV1({origin:"g1-m07",identity:{key:"macos-arm64-none",os:"macos",arch:"arm64",toolchain:null,target:null},view:one,worker:{state:"idle",concurrency:10,running:0,sandbox:null,confinement:null,network:null},counters:{unit:{localHit:0,remoteHit:0,miss:0,stored:0},offload:{out:0,refused:0,fellBack:0}} as never,nowMs:0});

test("an idle 16 GB mini keeps its headroom while its own background publication waits for 5120 or 6555 MB, and loses it behind a publication a command waits for",()=>{
 for(const megabytes of[4587,5120,6555]){
  expect(verdict(view([waiter("background",megabytes)])).admission,`background ${megabytes}`).toEqual({admit:true});
  expect(verdict(view([waiter("batch",megabytes)])).admission,`batch ${megabytes}`).toMatchObject({admit:false,reason:"queue-order"});
  expect(verdict(view([waiter("interactive",megabytes)])).admission,`interactive ${megabytes}`).toMatchObject({admit:false,reason:"queue-order"});
 }
 const idle=report(view([waiter("background",5120)]));
 expect(idle).toMatchObject({headroom:true,queued:1,worker:{state:"idle"}});
 expect(idle.freeMegabytes).toBeGreaterThan(256);
 expect(report(view([waiter("batch",5120)]))).toMatchObject({headroom:false,worker:{state:"refusing"}});
});

test("the memory the lent unit needs is still checked: a background publication does not lend what is not free",()=>{
 expect(verdict(view([waiter("background",5120)],3300)).admission).toMatchObject({admit:false,reason:"memory"});
 const blocked=verdict(view([waiter("batch",5120)]));
 expect(blocked.facts.blocker).toMatchObject({operation:"command",megabytes:5120});
 expect(remoteExecutionRefusalTextV1("en","queue-order",blocked.facts)).toContain("5120");
 const named=verdict(view([waiter("background",5120,"one"),waiter("batch",6000,"two")]));
 expect(named.facts.blocker).toMatchObject({megabytes:6000});
});

test("the real queue of the machine: a publication waiting in the background class, as the upgrade of its check or as a plain request, never refuses the lent class; as batch it does",async()=>{
 const policy=readHostCapacityPolicyV1({...BUILD_HOST_CAPACITY_POLICY_V1,wait:{...BUILD_HOST_CAPACITY_POLICY_V1.wait,pollMilliseconds:10,progressMilliseconds:20,heartbeatMilliseconds:20,sampleMaximumAgeMilliseconds:0,lockStaleMilliseconds:2000,staleMilliseconds:60000}});
 const control=()=>({signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:async()=>undefined,yieldContinuation:async()=>undefined});
 for(const shape of["upgrade","plain"] as const)for(const priority of["background","batch"] as const){
  const directory=fresh(),environment={SEMIO_HOST_CAPACITY_DIRECTORY:directory,LANG:"en_US.UTF-8"};
  const host=():HostSampleV1=>({version:1,atMs:Date.now(),platform:"darwin",cores:10,totalMegabytes:16384,availableMegabytes:7800,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:0.6,openFiles:1000,openFilesMaximum:245760,attachedImages:0});
  const sample=async()=>({host:host(),swappedOutMegabytes:0}),status=()=>readHostCapacityStatusV1({directory,policy,control:control(),sample});
  let release!:()=>void;const hold=new Promise<void>(done=>{release=done;});
  const local=withHostCapacityV1({directory,policy,request:{id:newHostCapacityIdV1(),operation:"run",priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:1500,perJobMegabytes:0,cpuPerJob:1},control:control(),environment,write:()=>undefined,sample},async()=>hold);
  await sleep(60);
  const small=reserveRootCommandCapacityV1({label:"tooling publication",megabytes:5120,...shape==="upgrade"?{quietMegabytes:256}:{},priority,environment,directory,policy,sample,write:()=>undefined,retainReservation:true,requireAdmission:true});
  const granted=small.granted.catch(()=>undefined),wait=new AbortController();let asked:Promise<unknown>=Promise.resolve();
  if(shape==="upgrade"){const grant=await granted;asked=upgradeBuildCapacityV1(wait.signal,{...environment,...grant!.environment}).catch(()=>"cancelled");}
  let now=await status();
  for(let turn=0;turn<1500&&now.waiters.length===0;turn++){await sleep(10);now=await status();}
  const label=`${shape} ${priority}`;
  expect(now.waiters.map(row=>[row.upgrade===true,row.request.priority,row.request.fixedMegabytes]),label).toEqual([[shape==="upgrade",priority,5120]]);
  const seen=evaluateRemoteExecutionAdmissionV1({view:{host:now.host,grants:now.grants,waiters:now.waiters},running:0,concurrency:10,nowMs:Date.now(),megabytes:256});
  if(priority==="background")expect(seen.admission,`${label}: the lent unit is admitted beside the waiting publication`).toEqual({admit:true});
  else expect(seen.admission,label).toMatchObject({admit:false,reason:"queue-order"});
  wait.abort();small.release();release();await asked;await granted;await small.ended().catch(()=>undefined);await local;
 }
},60000);
