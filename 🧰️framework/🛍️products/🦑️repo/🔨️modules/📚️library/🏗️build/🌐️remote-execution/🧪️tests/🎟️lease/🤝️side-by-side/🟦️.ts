/** 🤝️ Law: a lent Cargo build may run several units at once inside its booking, at most two while somebody works at the machine; the booking, its memory and its one job in the ledger stay, and every other class keeps one job.
 * @see ../../../🛰️agent/🎟️lease/🤝️side-by-side/🟦️.ts, ./🐍️.py */
import {spawnSync} from "node:child_process";
import {mkdtempSync,rmSync} from "node:fs";
import {join} from "node:path";
import {afterAll,expect,test} from "bun:test";
import {testScratchRootV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🎛️execution/🟦️.ts";
import {readHostCapacityPlanV1,readHostCapacityStatusV1} from "../../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🟦️.ts";
import type {HostSampleV1} from "../../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts";
import {BUILD_HOST_CAPACITY_POLICY_V1 as policy} from "../../../../🌡️host-capacity/🎛️control/🟦️.ts";
import {createRemoteExecutionLeaseV1} from "../../../🛰️agent/🎟️lease/🟦️.ts";
import {attendedV1,personIdleMillisecondsV1,sideBySideEnvironmentV1,sideBySideJobsV1} from "../../../🛰️agent/🎟️lease/🤝️side-by-side/🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

const path=mkdtempSync(join(testScratchRootV1("rexec-side-by-side"),"gate-")),environment={SEMIO_HOST_CAPACITY_DIRECTORY:path};
afterAll(()=>rmSync(path,{recursive:true,force:true}));
const control={signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:()=>undefined,yieldContinuation:async()=>undefined};
const host=(cores:number):HostSampleV1=>({version:1,atMs:Date.now(),platform:"darwin",cores,totalMegabytes:32768,availableMegabytes:28000,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:0.5,openFiles:1000,openFilesMaximum:200000,attachedImages:null} as unknown as HostSampleV1);
const run=spawnSync(process.platform==="win32"?"python":"python3",["-I",join(import.meta.dir,"🐍️.py")],{encoding:"utf8"}),model=JSON.parse(run.stdout||"{}") as Record<string,number>;

test("the model answers every case as the table states it",()=>{expect(run.stderr).toBe("");expect(model).toEqual(Object.fromEntries(fixture.cases.map(item=>[item.id,item.jobs])));});

for(const item of fixture.cases.filter(item=>item.own.length+item.waits.length===0))test(`the plan a lent job inherits: ${item.id}`,async()=>{
 let handed:Readonly<Record<string,string|undefined>>|undefined,grant:Readonly<{jobs:number;reservedMegabytes:number}>|undefined,begun=false;
 const verdict=await createRemoteExecutionLeaseV1({directory:path,policy,environment,simulated:true,view:async()=>({host:host(item.cores),grants:[],waiters:[]}),personIdle:async()=>item.idle,now:Date.now,control})({megabytes:item.megabytes,needClass:item.needClass as never,observedMegabytes:()=>100},async reservation=>{
  begun=true;handed=reservation?.environment;
  grant=(await readHostCapacityStatusV1({directory:path,policy,control,environment,sample:async()=>({host:host(item.cores),swappedOutMegabytes:null})})).grants.find(row=>row.id===reservation?.id);
 });
 expect([verdict.admit,begun],"the job has begun when the lease answers").toEqual([true,true]);
 if(verdict.admit)await verdict.finished;
 const plan=readHostCapacityPlanV1(handed!)!;
 expect({jobs:plan.jobs,memoryMegabytes:plan.memoryMegabytes,fixedMegabytes:plan.fixedMegabytes}).toEqual({jobs:model[item.id]!,memoryMegabytes:item.megabytes,fixedMegabytes:0});
 expect({jobs:grant!.jobs,reservedMegabytes:grant!.reservedMegabytes}).toEqual({jobs:1,reservedMegabytes:item.megabytes});
});

for(const item of fixture.cases)test(`the jobs beside the machine's own work: ${item.id}`,()=>{
 const nowMs=1_800_000_000_000,attended=attendedV1({idleMilliseconds:item.idle,nowMs,grants:(item.own as [string,string,number][]).map(([operation,priority,age])=>({operation,priority:priority as never,admittedAtMs:nowMs-age})),waiters:(item.waits as [string,string][]).map(([operation,priority])=>({request:{operation,priority:priority as never}}))});
 expect(sideBySideJobsV1({needClass:item.needClass as never,megabytes:item.megabytes,cores:item.cores,attended})).toBe(model[item.id]!);
});

test.skipIf(process.platform!=="darwin")("the time since the last input is a number here",async()=>{
 const idle=await personIdleMillisecondsV1();
 expect(idle===null||Number.isFinite(idle)&&idle>=0).toBe(true);
});

test("an environment without a plan stays as it is",()=>{
 const plain={PATH:"/bin"};
 expect(sideBySideEnvironmentV1(plain,{needClass:"cargo",megabytes:3072,cores:10,attended:false})).toBe(plain);
});
