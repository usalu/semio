import {afterEach,expect,test} from "bun:test";
import {mkdtempSync,rmSync} from "node:fs";
import {join} from "node:path";
import {spawnSync} from "node:child_process";
import {testScratchRootV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🎛️execution/🟦️.ts";
import {readHostCapacityStatusV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🟦️.ts";
import type {HostSampleV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts";
import {BUILD_HOST_CAPACITY_POLICY_V1} from "../../../🌡️host-capacity/🎛️control/🟦️.ts";
import {createRemoteExecutionLeaseV1,remoteExecutionLeaseFitsV1,remoteExecutionLeaseLabelV1,remoteExecutionLeaseLearnedV1,remoteExecutionLeaseMegabytesV1,remoteExecutionLeaseRefusalV1} from "../../🛰️agent/🎟️lease/🟦️.ts";
import {decideRemoteExecutionNeedV1,remoteExecutionNeedInputV1,remoteExecutionNeedReportV1,type RemoteExecutionNeedClassV1} from "../../🌡️load/🧮️need/🟦️.ts";
import type {RemoteExecutionHostViewV1} from "../../🌡️load/🟦️.ts";
import fixture from "./🔣️.json";

const policy=BUILD_HOST_CAPACITY_POLICY_V1,scratch:string[]=[];
afterEach(()=>{for(const path of scratch.splice(0))rmSync(path,{recursive:true,force:true});});
const directory=():string=>{const path=mkdtempSync(join(testScratchRootV1("rexec-lease"),"gate-"));scratch.push(path);return path;};
const control={signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:()=>undefined,yieldContinuation:async()=>undefined};
const hostOf=(availableMegabytes:number,pressure:"normal"|"warn"|"critical"="normal",load=0.5):HostSampleV1=>({version:1,atMs:Date.now(),platform:"darwin",cores:8,totalMegabytes:16384,availableMegabytes,pressure,swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load,openFiles:1000,openFilesMaximum:200000,attachedImages:null} as unknown as HostSampleV1);
const lease=(path:string,host:HostSampleV1)=>{
 const view=async():Promise<RemoteExecutionHostViewV1>=>({host:{...host,atMs:Date.now()},grants:[],waiters:[]});
 return createRemoteExecutionLeaseV1({directory:path,policy,environment:{SEMIO_HOST_CAPACITY_DIRECTORY:path},simulated:true,view,now:Date.now,control});
};
const status=(path:string,host:HostSampleV1)=>readHostCapacityStatusV1({directory:path,policy,control,environment:{SEMIO_HOST_CAPACITY_DIRECTORY:path},sample:async()=>({host:{...host,atMs:Date.now()},swappedOutMegabytes:null})});

test("the vectors are the output of the independent Python oracle",()=>{
 const python=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),"--check"],{encoding:"utf8"});
 expect(python.status,python.stderr).toBe(0);
 expect(fixture.buildMegabytes).toBe(policy.kinds.build.megabytes);
});

test("the megabytes, the label and the refusal of a fleet lease equal the oracle on every vector",()=>{
 for(const row of fixture.cases){
  const task={megabytes:row.declared,...row.class===null?{}:{needClass:row.class as RemoteExecutionNeedClassV1}};
  expect(remoteExecutionLeaseMegabytesV1(task,policy,row.learned??undefined),JSON.stringify(row)).toBe(row.megabytes);
  expect(remoteExecutionLeaseLabelV1(task.needClass),JSON.stringify(row)).toBe(row.label);
 }
 for(const row of fixture.refusals)expect<string>(remoteExecutionLeaseRefusalV1(row.reason),row.reason).toBe(row.refusal);
});

test("an admitted fleet job, a gate action included, holds a grant of the local gate that repo capacity status lists, and gives it back when the job ends",async()=>{
 const path=directory(),host=hostOf(12000);
 let release!:()=>void,seen:string|undefined;
 const verdict=await lease(path,host)({megabytes:2048,needClass:"test-file",observedMegabytes:()=>300},async reservation=>{seen=reservation;await new Promise<void>(resolve=>{release=resolve;});});
 expect(verdict.admit).toBe(true);
 const held=(await status(path,host)).grants.filter(grant=>grant.operation==="remote-execution");
 expect(held.length).toBe(1);
 expect(held[0]).toMatchObject({id:seen,label:"fleet:test-file",reservedMegabytes:2048,jobs:1});
 release();
 if(verdict.admit)await verdict.finished;
 expect((await status(path,host)).grants.filter(grant=>grant.operation==="remote-execution")).toEqual([]);
});

test("a job the gate cannot admit is declined with its reason, runs nothing, holds no grant, and the machine says it cannot take even the smallest gate action",async()=>{
 let ran=false;
 for(const [host,reason] of [[hostOf(12000,"normal",99),"load"],[hostOf(12000,"warn"),"pressure-warn"],[hostOf(12000,"critical"),"pressure-critical"]] as const){
  const path=directory(),verdict=await lease(path,host)({megabytes:2048,needClass:"typecheck",observedMegabytes:()=>0},async()=>{ran=true;});
  expect(verdict,reason).toEqual({admit:false,reason});
  expect((await status(path,host)).grants.filter(grant=>grant.operation==="remote-execution")).toEqual([]);
 }
 expect(ran).toBe(false);
 const starved=hostOf(1500),path=directory();
 const verdict=await lease(path,starved)({megabytes:2048,needClass:"test-file",observedMegabytes:()=>0},async()=>{ran=true;});
 expect(verdict).toMatchObject({admit:false,reason:"memory"});
 const view=(host:HostSampleV1):RemoteExecutionHostViewV1=>({host,grants:[],waiters:[]});
 expect(remoteExecutionLeaseFitsV1(view(starved),policy,Date.now()),"a starved machine is busy").toBe(false);
 expect(remoteExecutionLeaseFitsV1(view(hostOf(12000)),policy,Date.now()),"a machine with room is available").toBe(true);
 expect(remoteExecutionLeaseFitsV1(view(hostOf(12000,"normal",99)),policy,Date.now()),"a saturated machine is busy").toBe(false);
 expect(ran).toBe(false);
});

test("a class that finished jobs is sized from the peak it measured, never from the flat default, and a class never seen keeps the default",async()=>{
 const path=directory(),host=hostOf(12000),fast={...policy,wait:{...policy.wait,heartbeatMilliseconds:20,progressMilliseconds:20}},view=async():Promise<RemoteExecutionHostViewV1>=>({host:{...host,atMs:Date.now()},grants:[],waiters:[]});
 const fleet=createRemoteExecutionLeaseV1({directory:path,policy:fast,environment:{SEMIO_HOST_CAPACITY_DIRECTORY:path},simulated:true,view,now:Date.now,control});
 expect(remoteExecutionLeaseLearnedV1(path,fast,"test-file",Date.now())).toBeUndefined();
 for(let at=0;at<12;at++){
  const verdict=await fleet({megabytes:0,needClass:"test-file",observedMegabytes:()=>700},async()=>{await new Promise(resolve=>setTimeout(resolve,80));});
  if(verdict.admit)await verdict.finished;else throw Error("refused "+verdict.reason);
 }
 const learned=remoteExecutionLeaseLearnedV1(path,fast,"test-file",Date.now());
 expect(learned).toBeGreaterThanOrEqual(700);
 expect(learned).toBeLessThan(1200);
 expect(remoteExecutionLeaseMegabytesV1({megabytes:0,needClass:"test-file"},fast,learned)).toBe(learned!);
 expect(remoteExecutionLeaseMegabytesV1({megabytes:0,needClass:"test-file"},fast)).toBe(2304);
 expect(remoteExecutionLeaseLearnedV1(path,fast,"typecheck",Date.now())).toBeUndefined();
 let release!:()=>void;
 const verdict=await fleet({megabytes:0,needClass:"test-file",observedMegabytes:()=>300},async()=>{await new Promise<void>(resolve=>{release=resolve;});});
 expect(verdict.admit).toBe(true);
 expect((await status(path,host)).grants.find(grant=>grant.operation==="remote-execution")).toMatchObject({reservedMegabytes:learned,label:"fleet:test-file",admission:{rule:"lent"}});
 release();
 if(verdict.admit)await verdict.finished;
});

test("the load admission judges a job by the same learned need as its grant: the learned 700 MB admits what the 2304 MB default declines, as the oracle says",()=>{
 const total=16384,floor=2048;
 for(const row of fixture.admissions){
  const klass=row.class as RemoteExecutionNeedClassV1,report=remoteExecutionNeedReportV1({admits:true,floorMegabytes:floor,host:{availableMegabytes:floor+row.room,swapOutMegabytesPerSecond:0},warden:null,nowMs:0,staleMilliseconds:1,...row.learned===null?{}:{learned:{[klass]:row.learned}}});
  const input=remoteExecutionNeedInputV1(klass,report,{totalMegabytes:total,pressure:"normal"});
  expect(input.need,JSON.stringify(row)).toBe(row.need);
  expect(input.need,JSON.stringify(row)).toBe(remoteExecutionLeaseMegabytesV1({megabytes:0,needClass:klass},policy,row.learned??undefined));
  expect<string>(decideRemoteExecutionNeedV1(input).verdict,JSON.stringify(row)).toBe(row.verdict);
 }
 const learned=fixture.admissions.find(row=>row.class==="test-file"&&row.learned===700&&row.room===1500)!,flat=fixture.admissions.find(row=>row.class==="test-file"&&row.learned===null&&row.room===1500)!;
 expect([learned.verdict,flat.verdict]).toEqual(["admit","refuse"]);
});
