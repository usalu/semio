/** 🧾️ Law: the plan a lent job inherits names the memory that was booked for it. The native Cargo session reads `memoryMegabytes` of exactly this plan (`carried_budget`) and starts its compiler broker, and with it the unit cache, only when it is above zero.
 * @see ../../../🛰️agent/🎟️lease/🟦️.ts, ../../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🟦️.ts, ./🐍️.py */
import {spawnSync} from "node:child_process";
import {mkdtempSync,rmSync} from "node:fs";
import {join} from "node:path";
import {afterAll,expect,test} from "bun:test";
import {testScratchRootV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🎛️execution/🟦️.ts";
import {readHostCapacityStatusV1} from "../../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🟦️.ts";
import type {HostSampleV1} from "../../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts";
import {BUILD_HOST_CAPACITY_POLICY_V1 as policy} from "../../../../🌡️host-capacity/🎛️control/🟦️.ts";
import {createRemoteExecutionLeaseV1} from "../../../🛰️agent/🎟️lease/🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

const path=mkdtempSync(join(testScratchRootV1("rexec-lease-plan"),"gate-")),environment={SEMIO_HOST_CAPACITY_DIRECTORY:path};
afterAll(()=>rmSync(path,{recursive:true,force:true}));
const control={signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:()=>undefined,yieldContinuation:async()=>undefined};
const host=():HostSampleV1=>({version:1,atMs:Date.now(),platform:"darwin",cores:8,totalMegabytes:16384,availableMegabytes:12000,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:0.5,openFiles:1000,openFilesMaximum:200000,attachedImages:null} as unknown as HostSampleV1);
const run=spawnSync(process.platform==="win32"?"python":"python3",["-I",join(import.meta.dir,"🐍️.py")],{encoding:"utf8"}),model=JSON.parse(run.stdout||"{}") as Record<string,{jobs:number;memoryMegabytes:number;fixedMegabytes:number;reservedMegabytes:number;broker:boolean}>;

test("the model answers every case",()=>{expect(run.stderr).toBe("");expect(Object.keys(model)).toEqual(fixture.cases.map(item=>item.id));});

for(const item of fixture.cases)test(`the plan a lent job hands on names its booking: ${item.id}`,async()=>{
 const wanted=model[item.id]!;
 let handed:Readonly<Record<string,string|undefined>>|undefined,booked:number|undefined;
 const verdict=await createRemoteExecutionLeaseV1({directory:path,policy,environment,simulated:true,view:async()=>({host:host(),grants:[],waiters:[]}),now:Date.now,control})({megabytes:item.megabytes,observedMegabytes:()=>100},async reservation=>{
  handed=reservation?.environment;
  booked=(await readHostCapacityStatusV1({directory:path,policy,control,environment,sample:async()=>({host:host(),swappedOutMegabytes:null})})).grants.find(grant=>grant.id===reservation?.id)?.reservedMegabytes;
 });
 expect(verdict.admit).toBe(true);
 const plans=Object.values(handed??{}).flatMap(value=>{try{const plan=JSON.parse(value??"") as {jobs?:number;memoryMegabytes?:number;fixedMegabytes?:number};return typeof plan==="object"&&plan!==null&&plan.jobs!==undefined?[plan]:[];}catch{return [];}});
 expect(plans).toHaveLength(1);
 expect({jobs:plans[0]!.jobs,memoryMegabytes:plans[0]!.memoryMegabytes,fixedMegabytes:plans[0]!.fixedMegabytes,reservedMegabytes:booked,broker:(plans[0]!.memoryMegabytes??0)>0}).toEqual(wanted);
});
