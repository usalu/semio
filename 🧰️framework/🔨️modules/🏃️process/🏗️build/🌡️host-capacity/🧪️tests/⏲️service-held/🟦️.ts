/** ⏲️ Contract: a request waits only while its admission is plausibly reachable within a bounded time. Grants of long-lived services (a dev server, a daemon) never count as freeing soon, the time a request spent blocked by them is summed over its whole wait (memory that other applications give back for a moment never restarts it), progress lines name the services and the time left in both languages, and the refusal at the limit names them with their sizes. The incident of 2026-12-15 (a request waited 8 h behind a dev server and was refused only when the last cycle ended in the low) is replayed in simulated time; the outcome of every scenario equals an independent Python oracle.
 * @see ./🐍️.py
 * @see ./🧫️fixtures/🔣️.json
 * @see ./🦀️.rs */
import {afterAll,expect,test} from "bun:test";
import {mkdtempSync,realpathSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {formatHostCapacityErrorV1,formatHostCapacityV1,hostFloorMegabytesV1,newHostCapacityIdV1,readHostCapacityPolicyV1,withHostCapacityV1,type HostGrantV1,type HostRequestV1,type HostSampleV1} from "../../🟦️.ts";
import {hostPossibleMegabytesV1,hostRequestUnreachableV1,hostServiceBlockedV1,hostServiceClockV1,hostServiceHeldExceededV1,hostServiceHoldV1,hostUnreachableSinceV1,type HostServiceClockV1} from "../../⛓️hold-and-wait/🟦️.ts";
import buildPolicy from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json" with {type:"json"};
import base from "../🧫️fixtures/🔣️.json";
import fixture from "./🧫️fixtures/🔣️.json";
import expected from "./expected.json";

type Outcome={admittedAtSecond:number|null;refusedAtSecond:number|null;rule:string|null};
const python=testPythonV1()??Bun.which("python3")??"python3",oracle=fileURLToPath(new URL("./🐍️.py",import.meta.url));
const shipped=(buildPolicy as unknown as {hostCapacity:{wait:Record<string,unknown>;memory:Record<string,unknown>}}).hostCapacity,policy=readHostCapacityPolicyV1(shipped);

const grantOf=(row:{id:string;operation:string;label?:string;jobs?:number;reservedMegabytes:number;observedMegabytes:number;lentSinceMs?:number;nestedIn?:string}):HostGrantV1=>({jobs:1,cpu:1,admittedAtMs:1,pid:1,startMs:1,bootAtMs:0,priority:"batch",...row}) as HostGrantV1;
const hostOf=(total:number,foreign:number,grants:readonly HostGrantV1[]):HostSampleV1=>({version:1,atMs:1,platform:"darwin",cores:10,totalMegabytes:total,availableMegabytes:total-foreign-grants.reduce((sum,row)=>sum+(row.observedMegabytes??0),0),pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:0,openFiles:100,openFilesMaximum:245760,attachedImages:null}) as HostSampleV1;
const foreignAt=(spec:typeof fixture.scenarios[number]["foreign"],second:number):number=>{
 let value=spec.baseMegabytes;
 const peaks=(spec as {peaks?:{firstSecond:number;everySeconds:number;lengthSeconds:number;megabytes:number}}).peaks,settle=(spec as {settle?:{fromSecond:number;megabytes:number}}).settle;
 if(peaks!==undefined&&second>=peaks.firstSecond&&(second-peaks.firstSecond)%peaks.everySeconds<peaks.lengthSeconds)value=peaks.megabytes;
 if(settle!==undefined&&second>=settle.fromSecond)value=settle.megabytes;
 return value;
};

const play=(scenario:typeof fixture.scenarios[number],bounded:boolean):Outcome=>{
 let since:number|undefined,clock:HostServiceClockV1|undefined;
 for(let second=0;second<scenario.horizonSeconds;second+=scenario.tickSeconds){
  const grants=scenario.grants.filter(row=>row.fromSecond<=second&&(!("toSecond" in row)||second<(row as {toSecond:number}).toSecond)).map(({fromSecond:_from,...row})=>grantOf(row)),nowMs=second*1000;
  const host=hostOf(scenario.totalMegabytes,foreignAt(scenario.foreign,second),grants),floor=hostFloorMegabytesV1(policy,host),budget=Math.max(0,scenario.totalMegabytes-floor);
  if(scenario.least<=Math.min(host.availableMegabytes-floor,budget-grants.reduce((sum,row)=>sum+row.reservedMegabytes,0)))return {admittedAtSecond:second,refusedAtSecond:null,rule:null};
  since=hostUnreachableSinceV1(since,{leastMegabytes:scenario.least,possibleMegabytes:hostPossibleMegabytesV1(policy,host,grants.filter(row=>row.nestedIn===undefined)).possibleMegabytes,nowMs});
  if(hostRequestUnreachableV1(policy,since,nowMs))return {admittedAtSecond:null,refusedAtSecond:second,rule:"unreachable"};
  if(bounded){
   const blocked=hostServiceBlockedV1(hostServiceHoldV1(policy,host,grants),scenario.least);
   clock=hostServiceClockV1(clock,{blocked,nowMs,capMilliseconds:policy.wait.heartbeatMilliseconds});
   if(hostServiceHeldExceededV1(policy,blocked,clock))return {admittedAtSecond:null,refusedAtSecond:second,rule:"service-held"};
  }
 }
 return {admittedAtSecond:null,refusedAtSecond:null,rule:null};
};

test("the oracle output is the stored expectation, and the shipped policy declares what it models",()=>{
 const done=Bun.spawnSync([python,"-I",oracle]);
 if(done.exitCode!==0)throw Error(new TextDecoder().decode(done.stderr));
 expect(JSON.parse(new TextDecoder().decode(done.stdout))).toEqual(expected);
 for(const key of ["floorBasisPoints","floorMinimumMegabytes","floorMaximumMegabytes","budgetBasisPoints"])expect(shipped.memory[key],key).toBe((fixture.policy.memory as Record<string,number>)[key]);
 for(const key of ["heartbeatMilliseconds","unreachableMilliseconds","serviceHeldMilliseconds","longLivedOperations"])expect(shipped.wait[key],key).toEqual((fixture.policy.wait as Record<string,unknown>)[key]);
});

test("what could free up without the services equals the oracle: a service never counts, short runs do, lent and nested grants are not ours",()=>{
 fixture.holds.forEach((row,index)=>{
  const grants=row.grants.map(grant=>grantOf(grant)),host=hostOf(row.totalMegabytes,row.foreignMegabytes,grants),found=hostServiceHoldV1(policy,host,grants),answer=expected.holds[index]!;
  expect(hostFloorMegabytesV1(policy,host),row.name).toBe(answer.floor);
  expect(found.soonMegabytes,row.name).toBe(answer.soon);
  expect(found.heldMegabytes,row.name).toBe(answer.held);
  expect(found.holders,row.name).toEqual(answer.holders);
  expect(hostServiceBlockedV1(found,row.least),row.name).toBe(answer.blocked);
 });
});

test("the 8 h incident is refused at the service limit instead of when the last cycle ended in the low, and every scenario equals the oracle",()=>{
 for(const scenario of fixture.scenarios){
  const answer=(expected.scenarios as Record<string,{legacy:Outcome;bounded:Outcome}>)[scenario.name]!;
  expect(play(scenario,false),`${scenario.name} (the old rule)`).toMatchObject({admittedAtSecond:answer.legacy.admittedAtSecond,refusedAtSecond:answer.legacy.refusedAtSecond,rule:answer.legacy.rule});
  expect(play(scenario,true),scenario.name).toMatchObject({admittedAtSecond:answer.bounded.admittedAtSecond,refusedAtSecond:answer.bounded.refusedAtSecond,rule:answer.bounded.rule});
 }
 const incident=(expected.scenarios as Record<string,{legacy:Outcome;bounded:Outcome}>).incident!;
 expect(incident.legacy.refusedAtSecond).toBeGreaterThan(8*3600-60);
 expect(incident.bounded.refusedAtSecond).toBe(policy.wait.serviceHeldMilliseconds!/1000);
 expect((expected.scenarios as Record<string,{bounded:Outcome}>)["fast-refusal-kept"]!.bounded).toMatchObject({refusedAtSecond:policy.wait.unreachableMilliseconds!/1000,rule:"unreachable"});
});

test("the clock sums the blocked time over the whole wait, counts a step at most the heartbeat and never restarts",()=>{
 const step=(clock:HostServiceClockV1|undefined,blocked:boolean,nowMs:number)=>hostServiceClockV1(clock,{blocked,nowMs,capMilliseconds:15000});
 let clock=step(undefined,true,0);
 expect(clock.milliseconds).toBe(0);
 clock=step(clock,true,5000);
 clock=step(clock,false,10000);
 clock=step(clock,true,15000);
 expect(clock.milliseconds).toBe(10000);
 expect(step(clock,true,15000+3_600_000).milliseconds,"a suspended machine does not count").toBe(25000);
 expect(hostServiceHeldExceededV1(policy,true,{milliseconds:policy.wait.serviceHeldMilliseconds!,atMs:0})).toBe(true);
 expect(hostServiceHeldExceededV1(policy,false,{milliseconds:policy.wait.serviceHeldMilliseconds!,atMs:0}),"memory that fits again stops the count").toBe(false);
 const {serviceHeldMilliseconds:_limit,...open}=shipped.wait;
 expect(hostServiceHeldExceededV1(readHostCapacityPolicyV1({...shipped,wait:open}),true,{milliseconds:1e12,atMs:0}),"a policy without the field never refuses").toBe(false);
});

test("the progress line and the refusal name the services and their sizes in English and German",()=>{
 const holders="dev server (running, 1 job(s), 1500 MB)";
 expect(formatHostCapacityV1("en","waitingServices",{held:1500,holders,need:2112,soon:1608,left:1200})).toBe("; long-running services hold 1500 MB and do not end soon (dev server (running, 1 job(s), 1500 MB)): the request needs 2112 MB but only 1608 MB can free up without them, so this wait ends in 1200s unless they stop");
 expect(formatHostCapacityV1("de","waitingServices",{held:1500,holders:"Dev-Server (läuft, 1 Job(s), 1500 MB)",need:2112,soon:1608,left:1200})).toContain("langlaufende Dienste belegen 1500 MB");
 const values={operation:"cargo",minimum:2112,held:1500,holders,soon:1608,floor:3276,total:16384,seconds:1800,limit:1800};
 expect(formatHostCapacityErrorV1("en","memoryHeldByServices",values)).toContain("long-running services hold 1500 MB and do not end on their own (dev server (running, 1 job(s), 1500 MB))");
 expect(formatHostCapacityErrorV1("en","memoryHeldByServices",values)).toContain("lower --memory to at most 1608 MB");
 expect(formatHostCapacityErrorV1("de","memoryHeldByServices",values)).toContain("langlaufende Dienste belegen 1500 MB und enden nicht von selbst (dev server");
 expect(formatHostCapacityErrorV1("de","memoryHeldByServices",values)).toContain("--memory auf höchstens 1608 MB senken");
});

const roots:string[]=[];
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const fast=readHostCapacityPolicyV1({...base.policy,wait:{...base.policy.wait,pollMilliseconds:10,progressMilliseconds:50,heartbeatMilliseconds:1000,sampleMaximumAgeMilliseconds:0,unreachableMilliseconds:60000,longLivedOperations:["interactive-service"],serviceHeldMilliseconds:300}} as never);
const control=()=>({signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:async()=>undefined,yieldContinuation:async()=>undefined});
const ask=(fixedMegabytes:number,more:object={})=>({id:newHostCapacityIdV1(),operation:"command",priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes,perJobMegabytes:0,cpuPerJob:1,...more}) as HostRequestV1;

test("the gate refuses a request that waits on a running service after the service limit, naming it, in English and German",async()=>{
 for(const [language,marker] of [["en_US.UTF-8","long-running services hold 1500 MB"],["de_DE.UTF-8","langlaufende Dienste belegen 1500 MB"]] as const){
  const root=mkdtempSync(join(realpathSync(tmpdir()),"service-held-"));roots.push(root);
  const lines:string[]=[],sample=async()=>({host:{...hostOf(16384,0,[]),atMs:Date.now(),availableMegabytes:8000},swappedOutMegabytes:0}),shared={directory:root,policy:fast,environment:{LANG:language},write:(line:string)=>{lines.push(line);},observe:async()=>null,sample};
  let release:()=>void=()=>undefined,entered:()=>void=()=>undefined;
  const holding=new Promise<void>(done=>{release=done;}),running=new Promise<void>(done=>{entered=done;});
  const service=withHostCapacityV1({...shared,request:ask(1500,{operation:"interactive-service",priority:"interactive",label:"dev server"}),control:control()},async()=>{entered();await holding;});
  await running;
  const started=Date.now();
  await expect(withHostCapacityV1({...shared,request:ask(4500,{minimumMegabytes:4500}),control:control()},async granted=>granted)).rejects.toThrow(marker);
  expect(Date.now()-started).toBeGreaterThanOrEqual(fast.wait.serviceHeldMilliseconds!);
  expect(Date.now()-started).toBeLessThan(20_000);
  expect(lines.some(line=>line.includes(marker.split(" hold")[0]!)),"the progress lines name the services").toBe(true);
  release();
  await service;
 }
},60000);
