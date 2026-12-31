/** 💤️ Contract: a grant never outlives the work it funds. A `repo run` that held 5382 MB at 284 MB observed with no job under it for hours stalled every build of the host; the broker now charges such a grant what it holds plus bounded headroom (`memory.idle`), reports it as idle or orphaned, and charges it in full again at the heartbeat that sees its tree grow.
 * @see ./🔣️.json
 * @see ./🐍️oracle/🐍️.py
 * @see ../../📏️decision/🟦️.ts `idleHostMegabytesV1` */
import {afterAll,expect,test} from "bun:test";
import {existsSync,mkdtempSync,readFileSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {setTimeout as sleep} from "node:timers/promises";
import {testPythonV1} from "../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {pinnedBuildPolicyV1 as buildPolicy,pinnedPolicyFileV1} from "../📌️policy/🟦️.ts";
import {hostChargeViewV1,chargedHostMegabytesV1,evaluateHostCapacityV1,idleHostGrantReportV1,idleHostMegabytesV1,newHostCapacityIdV1,readHostCapacityPolicyV1,withHostCapacityV1,withUnmanagedHostV1,formatHostCapacityV1,type HostCapacityOptionsV1,type HostGrantV1,type HostSampleV1,type HostWaiterV1} from "../../🟦️.ts";
import decisionFixture from "../🧫️fixtures/🔣️.json";
import fixture from "./🔣️.json";
import {decideLaneAdmissionV1,hostLaneRowV1} from "../../🛤️lanes/🚪️admission/🟦️.ts";
import laneCase from "./lane.json";
import reportFixture from "./🔣️report.json";

const now=1_000_000_000,policy=readHostCapacityPolicyV1(buildPolicy.hostCapacity),{memory:{idle:_idle,...without}}=buildPolicy.hostCapacity,bare=readHostCapacityPolicyV1({...buildPolicy.hostCapacity,memory:without} as never);
const python=testPythonV1()??Bun.which("python3")??"python3",script=fileURLToPath(new URL("./🐍️oracle/🐍️.py",import.meta.url));
const oracle=(()=>{const done=Bun.spawnSync([python,"-I",script],{env:{...process.env,POLICY:pinnedPolicyFileV1()}});if(done.exitCode!==0)throw Error(new TextDecoder().decode(done.stderr));return JSON.parse(new TextDecoder().decode(done.stdout)) as (number|null)[];})();
type Row=(typeof fixture)["cases"][number];
const grantOf=(row:Row):Parameters<typeof idleHostMegabytesV1>[1]=>{
 const {lentAgeMilliseconds,...grant}=row.grant as Row["grant"]&{lentAgeMilliseconds?:number};
 return {...grant,observedMegabytes:grant.observedMegabytes??null,...row.lowAgeMilliseconds===null?{}:{lowSinceMs:now-row.lowAgeMilliseconds},...row.childlessAgeMilliseconds===null?{}:{childlessSinceMs:now-row.childlessAgeMilliseconds},...lentAgeMilliseconds===undefined?{}:{lentSinceMs:now-lentAgeMilliseconds}} as never;
};

test("the shipped policy is the policy of the language-agnostic cases",()=>{
 expect(buildPolicy.hostCapacity.memory.idle).toEqual(fixture.idle);
});

test("the release threshold is the break-even of the keep margin, so no grant that a shrink would relieve stays outside the idle rule",()=>{
 const {releaseBasisPoints,keepBasisPoints,observedBasisPoints}=fixture.idle;
 expect(releaseBasisPoints*keepBasisPoints).toBeGreaterThanOrEqual(10000*10000);
 expect(observedBasisPoints).toBeLessThan(releaseBasisPoints);
});

test("every case of the snapshot is charged as the hand-written answer and the independent Python oracle say",()=>{
 expect(oracle.length).toBe(fixture.cases.length);
 for(const [at,row] of fixture.cases.entries()){
  const got=idleHostMegabytesV1(policy,grantOf(row),now);
  expect(got??null,row.name).toBe(row.expected);
  expect(oracle[at],row.name).toBe(row.expected);
  expect(idleHostMegabytesV1(bare,grantOf(row),now),"without the policy nothing is idle").toBeUndefined();
 }
});

const host=(available:number):HostSampleV1=>({version:1,atMs:now,platform:"darwin",cores:fixture.admission.cores,totalMegabytes:fixture.admission.totalMegabytes,availableMegabytes:available,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:8000,openFilesMaximum:245760,attachedImages:null});
const decide=(row:(typeof fixture)["admission"]["cases"][number])=>{
 const base=fixture.admission.grant,over=row.grant as Partial<typeof base&{lowAgeMilliseconds:number|null;childlessAgeMilliseconds:number|null}>,merged={...base,...over} as typeof base&{lowAgeMilliseconds:number|null;childlessAgeMilliseconds:number|null};
 const grant:HostGrantV1={id:merged.id,operation:merged.operation,jobs:merged.jobs,cpu:merged.cpu,reservedMegabytes:merged.reservedMegabytes,observedMegabytes:merged.observedMegabytes,admittedAtMs:now-merged.ageMilliseconds,priority:(merged.operation)==="command"?"batch":"interactive",pid:100,startMs:1,bootAtMs:0,rampMilliseconds:merged.rampMilliseconds,...merged.lowAgeMilliseconds===null?{}:{lowSinceMs:now-merged.lowAgeMilliseconds},...merged.childlessAgeMilliseconds===null?{}:{childlessSinceMs:now-merged.childlessAgeMilliseconds}};
 const request=fixture.admission.request,waiter:HostWaiterV1={arrivedAtMs:now-1000,pid:200,startMs:1,request:{id:request.id,operation:request.operation,priority:request.priority as "interactive",minimumJobs:1,preferredJobs:1,fixedMegabytes:request.megabytes,perJobMegabytes:0,cpuPerJob:1}};
 const sample=host(fixture.admission.availableMegabytes),use=row.policy==="idle"?policy:bare;
 return evaluateHostCapacityV1(use,withUnmanagedHostV1(sample,[grant]),[grant],[waiter],now).decisions.find(each=>each.id===request.id)!;
};

test("a 5 GB grant at 284 MB observed with no children for 30 minutes does not block a 4 GB request, and every contrast case keeps its charge",()=>{
 for(const row of fixture.admission.cases)expect(decide(row).verdict,row.name).toBe(row.expected as "admit"|"wait");
});

test("status and doctor name an idle or orphaned grant with its idle age and what it is charged, in both languages",()=>{
 const full=(row:Row)=>({...grantOf(row),id:"gggggggg1",jobs:1,cpu:1,admittedAtMs:now-3600000,pid:1,bootAtMs:0,retainReservation:true}) as HostGrantV1;
 const orphan=full(fixture.cases[0]!),idle=full(fixture.cases[1]!);
 expect(idleHostGrantReportV1(policy,orphan,now)).toEqual({kind:"orphaned",idleMilliseconds:30*60000,chargedMegabytes:540});
 expect(idleHostGrantReportV1(policy,idle,now)).toEqual({kind:"idle",idleMilliseconds:30*60000,chargedMegabytes:540});
 expect(idleHostGrantReportV1(policy,full(fixture.cases[2]!),now)).toBeUndefined();
 const settled={...idle,retainReservation:false,observedMegabytes:0};
 expect(idleHostGrantReportV1(policy,settled,now)?.chargedMegabytes).toBe(0);
 expect(idleHostGrantReportV1(policy,{...settled,admittedAtMs:now-700000,rampMilliseconds:1200000,lowSinceMs:now-650000},now)?.chargedMegabytes).toBeGreaterThan(0);
 const values={id:"gggggggg1",operation:"run",reserved:5382,observed:284,idle:1800,charged:540,pid:74501,seconds:18000};
 expect(formatHostCapacityV1("en","grantOrphaned",values)).toBe("[capacity]   orphaned gggggggg1 run: 5382 MB reserved but only 284 MB observed and no job or compiler under it for 1800s, so 540 MB are charged, pid 74501, since 18000s");
 expect(formatHostCapacityV1("de","grantIdle",values)).toBe("[capacity]   untätig gggggggg1 run: 5382 MB reserviert, aber seit 1800 s nur 284 MB beobachtet, darum werden 540 MB angerechnet, pid 74501, seit 18000 s");
});

test("idle reports equal the committed budget in admission for each shared case",()=>{
 const sample={...host(16384),totalMegabytes:16384,unmanagedMegabytes:2048},empty=evaluateHostCapacityV1(policy,sample,[],[],now);
 expect(empty.binding).toBe("budget");
 for(const row of reportFixture.cases){
  const grant=row.grant as HostGrantV1,result=evaluateHostCapacityV1(policy,sample,[grant],[],now);
  expect(result.binding,row.name).toBe("budget");
  expect(empty.headroomMegabytes-result.headroomMegabytes,row.name).toBe(row.expected);
  expect(idleHostGrantReportV1(policy,grant,now)?.chargedMegabytes,row.name).toBe(row.expected);
 }
});

/** 🔥️ The CPU clock of a holder that is always busy: it grows by the call, not with the time, because the heartbeat reads the time before it looks for children and the CPU after; between beats of 20 ms that gap made a busy holder look idle. */
const busyCpu=()=>{let used=0;return()=>used+=1e9;};
const roots:string[]=[];afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const control={signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:async()=>undefined,yieldContinuation:async()=>undefined};
const read=(path:string)=>JSON.parse(readFileSync(path,"utf8")) as Record<string,unknown>;

test("the holder writes the clocks of a low grant beside its row and clears them at the heartbeat that sees its tree grow",async()=>{
 const rules={afterMilliseconds:1000,childlessAfterMilliseconds:1000,observedBasisPoints:1500,keepMegabytes:512,keepBasisPoints:20000};
 const live=readHostCapacityPolicyV1({...decisionFixture.policy,memory:{...decisionFixture.policy.memory,idle:rules},wait:{...decisionFixture.policy.wait,pollMilliseconds:10,progressMilliseconds:20,heartbeatMilliseconds:20,sampleMaximumAgeMilliseconds:0,lockStaleMilliseconds:2000,staleMilliseconds:60000}});
 const directory=mkdtempSync(join(tmpdir(),"hcid-"));roots.push(directory);
 let level=100,kids:readonly number[]=[];
 const options:HostCapacityOptionsV1={directory,policy:live,request:{id:newHostCapacityIdV1(),operation:"command",priority:"batch" as const,minimumJobs:1,preferredJobs:1,fixedMegabytes:4000,perJobMegabytes:0,cpuPerJob:1,retainReservation:true},control,environment:{LANG:"en_US.UTF-8"},write:()=>undefined,sample:async()=>({host:{...host(20000),totalMegabytes:32768,atMs:Date.now()},swappedOutMegabytes:0}),observe:async()=>level,children:()=>kids,cpuMicroseconds:busyCpu()};
 await withHostCapacityV1(options,async handle=>{
  const row=join(directory,"grants",`${handle.id}.json`),stats=join(directory,"grants",`${handle.id}.stats`);
  await sleep(1400);
  const idle={...read(row),...read(stats)} as unknown as HostGrantV1;
  expect(idle.lowSinceMs,"the clock of a low grant").toBeDefined();
  expect(idle.childlessSinceMs,"no live child").toBeDefined();
  expect(idleHostGrantReportV1(live,idle,Date.now())).toMatchObject({kind:"orphaned",chargedMegabytes:512});
  expect(chargedHostMegabytesV1(live,idle,Date.now())).toBe(512);
  kids=[4242];await sleep(100);
  const withChild={...read(row),...read(stats)} as unknown as HostGrantV1;
  expect(withChild.childlessSinceMs,"a child ends the childless clock").toBeUndefined();
  expect(withChild.lowSinceMs,"the low clock runs on").toBeDefined();
  level=2000;await sleep(100);
  const grown={...read(row),...read(stats)} as unknown as HostGrantV1;
  expect(grown.lowSinceMs,"a grown tree clears the clock").toBeUndefined();
  expect(chargedHostMegabytesV1(live,grown,Date.now()),"charged in full again").toBe(4000);
 });
},20000);

test("the lane uses the same idle memory charge as the global budget and retains the running slot",()=>{
 for(const row of reportFixture.cases){
  const grant=row.grant as HostGrantV1;
  const lane=decideLaneAdmissionV1({operation:"command",rows:[hostLaneRowV1(grant,hostChargeViewV1(policy,host(16384),[grant],now))],waiters:[],requestId:"next",nowMs:now,needMegabytes:1,wantedMegabytes:1,budgetMegabytes:16384,waitedMilliseconds:0});
  expect(lane.ask.generalHeldMegabytes+lane.ask.interactiveHeldMegabytes+lane.ask.highMemoryHeldMegabytes,row.name).toBe(row.expected);
  expect(lane.ask.runningTotal,row.name).toBe(1);
  const active={...grant,observedMegabytes:grant.reservedMegabytes};
  expect(hostLaneRowV1(active,hostChargeViewV1(policy,host(16384),[active],now)).heldMegabytes,row.name).toBe(grant.reservedMegabytes);
 }
});

test("an idle holder releases lane memory to a real waiting command",async()=>{
 const shared=readHostCapacityPolicyV1({...decisionFixture.policy,memory:{...decisionFixture.policy.memory,idle:{...fixture.idle,afterMilliseconds:1000,childlessAfterMilliseconds:1000}},wait:{...decisionFixture.policy.wait,pollMilliseconds:10,heartbeatMilliseconds:20,sampleMaximumAgeMilliseconds:0,lockStaleMilliseconds:2000,staleMilliseconds:60000}});
 const directory=mkdtempSync(join(tmpdir(),"idle-lane-"));roots.push(directory);
 const options=(memory:number):HostCapacityOptionsV1=>({directory,policy:shared,request:{id:newHostCapacityIdV1(),operation:"command",priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:memory,perJobMegabytes:0,cpuPerJob:1,minimumMegabytes:memory,retainReservation:true},control:{...control,signal:AbortSignal.timeout(15000)},environment:{LANG:"en_US.UTF-8"},write:()=>undefined,sample:async()=>({host:{...host(laneCase.availableMegabytes),totalMegabytes:laneCase.totalMegabytes,atMs:Date.now()},swappedOutMegabytes:0}),observe:async()=>laneCase.observedMegabytes,children:()=>[],cpuMicroseconds:busyCpu()});
 await withHostCapacityV1(options(laneCase.holderMegabytes),async holder=>{
  const row=join(directory,"grants",holder.id+".json"),stats=join(directory,"grants",holder.id+".stats");
  const limit=Date.now()+6000;
  while(Date.now()<limit){
   if(existsSync(stats)&&idleHostGrantReportV1(shared,{...read(row),...read(stats)} as unknown as HostGrantV1,Date.now())?.chargedMegabytes===laneCase.idleChargeMegabytes)break;
   await sleep(20);
  }
  expect(idleHostGrantReportV1(shared,{...read(row),...read(stats)} as unknown as HostGrantV1,Date.now())?.chargedMegabytes).toBe(laneCase.idleChargeMegabytes);
  const actual=await withHostCapacityV1({...options(laneCase.requestMegabytes),immediate:true},async handle=>handle.reservedMegabytes);
  expect(actual).toBe(laneCase.requestMegabytes);
 });
},20000);
