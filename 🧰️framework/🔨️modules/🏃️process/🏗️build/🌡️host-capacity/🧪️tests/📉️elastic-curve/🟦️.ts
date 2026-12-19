/** 📉️ Contract: a reservation follows the measured curve of its operation. A grant that retains its reservation is charged its whole reservation during the initial ramp window, then what it holds plus a growth margin read off its measured curve (the steepest rise of its own tree between two heartbeats, the share of what the measured peak of its class still adds); its own past peak is no floor. The replay of 02:45 on 2026-11-30 (two commands reserving 4500 and 5632 MB while holding 778 and 229 MB, five requests of 1.5 to 4 GB waiting 20 to 37 minutes under "-966 MB spare") admits the waiters earlier; a decayed grant whose resident set rises by its whole margin asks its reservation back as an in-place growth, which is admitted when the host carries it and otherwise preempts the lowest-priority youngest grant through hold-and-wait; and the warden tolerates exactly the figure the gate books. Every charge, headroom, verdict, ask and resolution equals the independent Python oracle.
 * @see ./🐍️oracle/🐍️.py
 * @see ./🧫️fixtures/🔣️.json
 * @see ../../📏️decision/🟦️.ts `elasticHostMegabytesV1` `chargedHostMegabytesV1` `hostRegrowMegabytesV1` */
import {afterAll,expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {pinnedBuildPolicyV1 as buildPolicy,pinnedPolicyFileV1} from "../📌️policy/🟦️.ts";
import {chargedHostMegabytesV1,elasticHostMegabytesV1,evaluateHostCapacityV1,hostRegrowMegabytesV1,readHostCapacityPolicyV1,withUnmanagedHostV1,type HostGrantV1,type HostSampleV1,type HostWaiterV1} from "../../📏️decision/🟦️.ts";
import {resolveHostHoldAndWaitV1} from "../../⛓️hold-and-wait/🟦️.ts";
import {readHostWardenGrantsV1} from "../../🛡️warden/🔁️loop/🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json";

type Oracle={cases:{name:string;charges:Record<string,number>;unrealizedMegabytes:number;headroomMegabytes:number;verdicts:Record<string,"admit"|"wait">}[];timeline:{ageSeconds:number;charge:number;headroomMegabytes:number;verdict:"admit"|"wait"}[];regrow:{name:string;ask:number|null}[];growth:{name:string;headroomMegabytes:number;verdict:"admit"|"wait"}[];preemption:{name:string;kind:"none"|"preempt";victims?:string[];releasedMegabytes?:number}[]};
import {chargeLawsPolicyV1} from "../🪨️unit-peak/🧰️plain.ts";
const python=testPythonV1()??Bun.which("python3")??"python3",script=fileURLToPath(new URL("./🐍️oracle/🐍️.py",import.meta.url));
const expected=(()=>{const done=Bun.spawnSync([python,"-I",script],{env:{...process.env,POLICY:pinnedPolicyFileV1()}});if(done.exitCode!==0)throw Error(new TextDecoder().decode(done.stderr));return JSON.parse(new TextDecoder().decode(done.stdout)) as Oracle;})();
const now=1_000_000_000_000,laws=chargeLawsPolicyV1(buildPolicy.hostCapacity),policy=readHostCapacityPolicyV1(laws),{memory:{elastic:_,...rigidMemory}}=laws,rigid=readHostCapacityPolicyV1({...laws,memory:rigidMemory} as never);
type Row=(typeof fixture)["grants"][number]&{curveMegabytes?:number};
type Case={name?:string;elastic?:boolean;ages?:Record<string,number>;overrides?:Record<string,Partial<Row>>};
const grantOf=(row:Row,ageSeconds:number):HostGrantV1=>({id:row.id,operation:row.operation,jobs:1,cpu:1,reservedMegabytes:row.reservedMegabytes,observedMegabytes:row.observedMegabytes,admittedAtMs:now-ageSeconds*1000,pid:100,startMs:1,bootAtMs:0,label:row.operation,priority:row.priority,session:`a3fba9d52db0.${row.session}`,retainReservation:true,peakMegabytes:row.peakMegabytes,observations:row.observations,riseMegabytes:row.riseMegabytes,...row.curveMegabytes===undefined?{}:{curveMegabytes:row.curveMegabytes}}) as HostGrantV1;
const ledgerOf=(row:Case):HostGrantV1[]=>fixture.grants.map(each=>{const over=row.overrides?.[each.id]??{};return grantOf({...each,...over} as Row,row.ages?.[each.id]??each.ageSeconds);});
const hostOf=(availableMegabytes:number):HostSampleV1=>({version:1,atMs:now,platform:"darwin",cores:fixture.host.cores,totalMegabytes:fixture.host.totalMegabytes,availableMegabytes,pressure:"normal",swapUsedMegabytes:fixture.host.swapUsedMegabytes,swapOutMegabytesPerSecond:fixture.host.swapOutMegabytesPerSecond,load:fixture.host.load,openFiles:6000,openFilesMaximum:122880,attachedImages:null,compressedMegabytes:fixture.host.compressedMegabytes}) as HostSampleV1;
const waiterOf=(row:(typeof fixture)["waiters"][number]):HostWaiterV1=>({arrivedAtMs:now-row.waitedSeconds*1000,pid:1,startMs:1,session:`a3fba9d52db0.${row.session}`,request:{id:row.id,operation:"command",priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:row.megabytes,perJobMegabytes:0,cpuPerJob:1,label:"command",retainReservation:true}}) as never;
const decide=(ledger:HostGrantV1[],waiters:HostWaiterV1[],use:typeof policy,availableMegabytes=fixture.host.availableMegabytes)=>evaluateHostCapacityV1(use,withUnmanagedHostV1(hostOf(availableMegabytes),ledger),ledger,waiters,now);
const alone=(ledger:HostGrantV1[],use:typeof policy,id:string)=>decide(ledger,[waiterOf(fixture.waiters.find(row=>row.id===id)!)],use).decisions[0]!.verdict;

test("every case gives the charges, the headroom and the verdicts of the oracle",()=>{
 expect(expected.cases.length).toBe(fixture.cases.length);
 for(const [at,row] of (fixture.cases as Case[]).entries()){
  const want=expected.cases[at]!,use=row.elastic===false?rigid:policy,ledger=ledgerOf(row),evaluation=decide(ledger,fixture.waiters.map(waiterOf),use);
  expect(want.name).toBe(row.name!);
  expect(Object.fromEntries(ledger.map(grant=>[grant.id,chargedHostMegabytesV1(use,grant,now)])),row.name).toEqual(want.charges);
  expect({unrealized:evaluation.unrealizedMegabytes,headroom:evaluation.headroomMegabytes},row.name).toEqual({unrealized:want.unrealizedMegabytes,headroom:want.headroomMegabytes});
  expect(Object.fromEntries(fixture.waiters.map(waiter=>[waiter.id,alone(ledger,use,waiter.id)])),row.name).toEqual(want.verdicts);
 }
});

test("the replay of 02:45: the same host that held every waiter under minus 966 MB spare carries them once the reservations decay to the measured curve",()=>{
 const observed=fixture.cases[0] as Case,ledger=ledgerOf(observed),elastic=decide(ledger,fixture.waiters.map(waiterOf),policy),plain=decide(ledger,fixture.waiters.map(waiterOf),rigid);
 expect(plain.headroomMegabytes,"the whole reservation of the 99 s old grant").toBeLessThan(0);
 expect(elastic.headroomMegabytes-plain.headroomMegabytes,"memory the over-reservation gave back").toBeGreaterThan(3000);
 const settled=fixture.cases[4] as Case,fitting=fixture.waiters.filter(row=>row.megabytes<=2048).map(waiterOf),after=decide(ledgerOf(settled),fitting,policy),admitted=after.decisions.filter(row=>row.verdict==="admit");
 expect(admitted.length,"the waiters that fit the decayed headroom start").toBeGreaterThan(0);
 expect(admitted.reduce((sum,row)=>sum+row.reservedMegabytes,0),"nothing is admitted beyond the headroom").toBeLessThanOrEqual(after.headroomMegabytes);
 expect(decide(ledgerOf(settled),fitting,rigid).decisions.filter(row=>row.verdict==="admit"),"under whole reservations nothing starts").toEqual([]);
 const queue=decide(ledgerOf(settled),fixture.waiters.map(waiterOf),policy);
 expect(queue.decisions.filter(row=>row.verdict==="admit").reduce((sum,row)=>sum+row.reservedMegabytes,0),"the queue order and its barrier admit nothing beyond the headroom either").toBeLessThanOrEqual(queue.headroomMegabytes);
});

test("the timeline: the first waiter is admitted when the ramp window and the convergence have passed, and never under whole reservations",()=>{
 const spec=fixture.timeline;
 expect(expected.timeline.map(row=>row.ageSeconds)).toEqual(spec.ages);
 for(const row of expected.timeline){
  const ledger=ledgerOf({ages:{[spec.grant]:row.ageSeconds}}),evaluation=decide(ledger,[waiterOf({id:"probe___",megabytes:spec.probeMegabytes,waitedSeconds:1557,session:"f"})],policy);
  expect({charge:chargedHostMegabytesV1(policy,ledger.find(grant=>grant.id===spec.grant)!,now),headroom:evaluation.headroomMegabytes,verdict:evaluation.decisions[0]!.verdict},`age ${row.ageSeconds} s`).toEqual({charge:row.charge,headroom:row.headroomMegabytes,verdict:row.verdict});
 }
 const first=expected.timeline.find(row=>row.verdict==="admit")!;
 expect(first.ageSeconds).toBe(policy.memory.elastic!.warmupMilliseconds/1000+policy.memory.elastic!.convergeMilliseconds/1000);
 expect(expected.timeline.filter(row=>row.ageSeconds<first.ageSeconds).every(row=>row.verdict==="wait")).toBe(true);
});

test("the charge: whole reservation during the ramp window, what it holds plus the margin of its curve after, never under what it holds, never over the reservation, no floor from its past peak",()=>{
 const grant=(over:Partial<HostGrantV1>):HostGrantV1=>({id:"g".repeat(8),operation:"command",jobs:1,cpu:1,reservedMegabytes:3600,observedMegabytes:1557,admittedAtMs:now-600000,priority:"batch",pid:1,startMs:1,bootAtMs:0,retainReservation:true,peakMegabytes:3500,observations:26,riseMegabytes:0,...over} as never);
 expect(elasticHostMegabytesV1(policy,grant({}),now),"a peak long past is no floor: 1557 held plus the floor margin").toBe(1557+256);
 expect(elasticHostMegabytesV1(policy,grant({riseMegabytes:300}),now),"twice the steepest rise").toBe(1557+600);
 expect(elasticHostMegabytesV1(policy,grant({curveMegabytes:3000}),now),"a quarter of what the curve of the class still adds").toBe(1557+Math.ceil(1443/4));
 expect(elasticHostMegabytesV1(policy,grant({admittedAtMs:now-59000}),now),"ramp window").toBeUndefined();
 expect(elasticHostMegabytesV1(policy,grant({observations:2}),now),"observations").toBeUndefined();
 expect(elasticHostMegabytesV1(policy,grant({peakMegabytes:undefined}),now),"no measurement yet").toBeUndefined();
 expect(elasticHostMegabytesV1(policy,grant({admittedAtMs:now-60000}),now),"converging starts at the reservation").toBe(3600);
 expect(elasticHostMegabytesV1(policy,grant({admittedAtMs:now-90000}),now)).toBe(3600-Math.floor((3600-1813)*30000/60000));
 expect(elasticHostMegabytesV1(policy,grant({resumedAtMs:now-1000}),now),"a resumed grant ramps again").toBeUndefined();
 expect(elasticHostMegabytesV1(policy,grant({observedMegabytes:3500}),now),"never over the reservation").toBe(3600);
 expect(elasticHostMegabytesV1(policy,grant({observedMegabytes:5000}),now)).toBe(3600);
 for(const over of [{quiet:true},{holder:"h".repeat(8)},{label:"graph-farm"}])expect(elasticHostMegabytesV1(policy,grant(over as never),now)).toBeUndefined();
 expect(elasticHostMegabytesV1(rigid,grant({}),now)).toBeUndefined();
 for(const held of [0,1,500,1557,3000,3599,3600,4200])for(const age of [60,61,75,119,120,121,600])expect(chargedHostMegabytesV1(policy,grant({observedMegabytes:held,admittedAtMs:now-age*1000}),now),`${held} MB held at ${age} s`).toBeGreaterThanOrEqual(Math.min(held,3600));
});

test("a graph plan keeps its own rule: its charge follows what it holds and never falls under its share of the peak",()=>{
 const plan:HostGrantV1={id:"plan____",operation:"graph-plan",jobs:1,cpu:1,reservedMegabytes:7536,observedMegabytes:3560,admittedAtMs:now-600000,priority:"interactive",pid:1,startMs:1,bootAtMs:0,retainReservation:true,peakMegabytes:4939,observations:39,riseMegabytes:1183,deviationMegabytes:1183} as never;
 expect(elasticHostMegabytesV1(policy,plan,now)).toBe(Math.ceil(4939*0.8)+Math.ceil((7536-Math.ceil(4939*0.8))*0.15));
 expect(hostRegrowMegabytesV1(policy,plan,9000,now),"a plan grows through its own growth request").toBeUndefined();
});

test("a decayed grant asks its reservation back when its resident set rises by its whole margin, and every other grant asks nothing; every ask equals the oracle",()=>{
 expect(expected.regrow.length).toBe(fixture.regrow.length);
 for(const [at,row] of fixture.regrow.entries()){
  const source=fixture.grants.find(grant=>grant.id===row.grant)!,grant=grantOf({...source,...("operation" in row?{operation:row.operation}:{})} as Row,"age" in row?row.age as number:source.ageSeconds),ask=hostRegrowMegabytesV1(policy,grant,row.observedNow,now);
  expect(expected.regrow[at]!.name).toBe(row.name);
  expect(ask??null,row.name).toBe(expected.regrow[at]!.ask);
  expect(ask!==undefined,row.name).toBe(row.expect==="ask");
 }
 expect(hostRegrowMegabytesV1(rigid,grantOf(fixture.grants[0] as Row,1567),1100,now),"without elastic reservations nothing decays, so nothing regrows").toBeUndefined();
});

test("the in-place growth of a decayed grant is admitted when the host carries its reservation in the world where the grant itself is released, and waits behind memory otherwise",()=>{
 expect(expected.growth.length).toBe(fixture.growth.length);
 for(const [at,row] of fixture.growth.entries()){
  const ledger=ledgerOf({}),mine=ledger.find(grant=>grant.id===row.grant)!,ask=hostRegrowMegabytesV1(policy,mine,mine.observedMegabytes!+400,now)!;
  expect(ask).toBe(row.ask);
  const waiter={arrivedAtMs:now-1000,pid:100,startMs:1,upgrade:true,request:{id:row.grant,operation:"command",priority:"interactive",minimumJobs:1,preferredJobs:1,fixedMegabytes:ask,perJobMegabytes:0,cpuPerJob:1,minimumMegabytes:ask,label:"command",retainReservation:true}} as unknown as HostWaiterV1;
  expect(decide(ledger,[waiter],policy,row.availableMegabytes).decisions[0]!.verdict,row.name).toBe(expected.growth[at]!.verdict);
 }
});

test("when every grant waits for its growth the lowest-priority youngest grant is preempted for the regrowth of the others; a grant that makes progress is never resolved against",()=>{
 const spec=fixture.preemption,limit=policy.wait.deadlockMilliseconds!;
 expect(limit).toBe(spec.deadlockMilliseconds);
 expect(expected.preemption.length).toBe(spec.cases.length);
 for(const [at,row] of spec.cases.entries()){
  const ledger=row.grants.map(each=>({id:each.id,operation:"command",jobs:1,cpu:1,reservedMegabytes:each.reserved,observedMegabytes:each.observed,admittedAtMs:now-each.admittedSecondsAgo*1000,pid:1,startMs:1,bootAtMs:0,priority:each.priority,label:"command",retainReservation:true}) as unknown as HostGrantV1);
  const waiters=row.asks.map(ask=>({arrivedAtMs:now-limit-1000,pid:1,startMs:1,upgrade:true,request:{id:ask.grant,operation:"command",priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:ask.megabytes,perJobMegabytes:0,cpuPerJob:1,minimumMegabytes:ask.megabytes,label:"command"}}) as unknown as HostWaiterV1);
  const verdict=resolveHostHoldAndWaitV1(policy,{ledger,waiters,decisions:waiters.map(waiter=>({id:waiter.request.id,verdict:"wait" as const})),spareMegabytes:row.spareMegabytes,nowMs:now}),want=expected.preemption[at]!;
  expect(verdict.kind,row.name).toBe(want.kind);
  if(verdict.kind==="preempt"){expect(verdict.victims,row.name).toEqual(want.victims!);expect(verdict.releasedMegabytes,row.name).toBe(want.releasedMegabytes!);}
 }
});

const roots:string[]=[];afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
test("the warden tolerates exactly the figure the gate books: a decayed grant is booked its charge, a grant without a valid sidecar and every grant without elastic reservations its whole reservation",()=>{
 const directory=mkdtempSync(join(tmpdir(),"hcec-"));roots.push(directory);mkdirSync(join(directory,"grants"),{recursive:true});mkdirSync(join(directory,"warden"),{recursive:true});
 const at=now,ledger=ledgerOf({ages:{NreQzh0D:120}});
 for(const grant of ledger){
  writeFileSync(join(directory,"grants",`${grant.id}.json`),JSON.stringify({...grant,peakMegabytes:undefined,observations:undefined,riseMegabytes:undefined,pid:process.pid}));
  writeFileSync(join(directory,"grants",`${grant.id}.stats`),JSON.stringify({peakMegabytes:grant.peakMegabytes,observations:grant.observations,deviationMegabytes:0,riseMegabytes:grant.riseMegabytes}));
 }
 writeFileSync(join(directory,"grants","nostats__.json"),JSON.stringify({...ledger[1]!,id:"nostats__",peakMegabytes:undefined,observations:undefined,riseMegabytes:undefined,pid:process.pid}));
 writeFileSync(join(directory,"grants","pinned___.json"),JSON.stringify({...ledger[1]!,id:"pinned___",rebuildBookedAtMs:at-1000000,pid:process.pid}));
 writeFileSync(join(directory,"grants","pinned___.stats"),JSON.stringify({peakMegabytes:ledger[1]!.peakMegabytes,observations:ledger[1]!.observations,deviationMegabytes:0,riseMegabytes:ledger[1]!.riseMegabytes}));
 const booked=new Map(readHostWardenGrantsV1(join(directory,"warden"),{policy,nowMs:at}).map(grant=>[grant.id,grant.reservedMegabytes])),plain=new Map(readHostWardenGrantsV1(join(directory,"warden")).map(grant=>[grant.id,grant.reservedMegabytes]));
 for(const grant of ledger)expect(booked.get(grant.id),`${grant.id}: the figure of the gate`).toBe(chargedHostMegabytesV1(policy,grant,at));
 expect(booked.get("NreQzh0D")).toBe(expected.cases[4]!.charges.NreQzh0D!);
 expect(booked.get("nostats__"),"no sidecar: the whole reservation").toBe(5632);
 expect(booked.get("pinned___"),"active custody: the whole reservation").toBe(5632);
 expect(booked.get("NreQzh0D")!,"a decayed grant is tolerated less than its reservation").toBeLessThan(5632);
 for(const grant of ledger)expect(plain.get(grant.id),"without the policy the whole reservation").toBe(grant.reservedMegabytes);
 for(const grant of ledger){
  const figure=booked.get(grant.id)!,tolerated=figure+Math.max(512,Math.floor(figure*2500/10000));
  expect(tolerated,`${grant.id}: what the grant holds is within what the warden tolerates`).toBeGreaterThanOrEqual(grant.observedMegabytes!);
 }
});

test("the policy carries the elastic rule and every field is bounded",()=>{
 expect(buildPolicy.hostCapacity.memory.elastic).toEqual({warmupMilliseconds:60000,convergeMilliseconds:60000,minimumObservations:3,marginMinimumMegabytes:256,riseFactor:2,riseWindowMilliseconds:300000,curveKeepBasisPoints:2500,regrowBasisPoints:10000,classKeepBasisPoints:1500,planPeakKeepBasisPoints:8000});
 for(const field of ["riseFactor","curveKeepBasisPoints","regrowBasisPoints","riseWindowMilliseconds"] as const)expect(()=>readHostCapacityPolicyV1({...buildPolicy.hostCapacity,memory:{...buildPolicy.hostCapacity.memory,elastic:{...buildPolicy.hostCapacity.memory.elastic,[field]:field==="riseFactor"?0:field==="riseWindowMilliseconds"?1:field==="regrowBasisPoints"?0:10001}}} as never),field).toThrow();
});
