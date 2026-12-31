/** 🏠️ Contract: small grants held for `wait.agingMilliseconds` or longer, above all services that live as long as their client, do not occupy the light lane; the small requests of real queues of 16 GB workers start again, a critical host, three young commands and a flood of new services still close the lane.
 * @see ../../📏️decision/🟦️.ts (`hostResidentGrantV1`, `hostLightLaneV1`) */
import {expect,test} from "bun:test";
import {join} from "node:path";
import shipped from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};
import {evaluateHostCapacityV1,hostLightLaneV1,hostResidentGrantV1,readHostCapacityPolicyV1,type HostGrantV1,type HostSampleV1,type HostWaiterV1} from "../../📏️decision/🟦️.ts";

const policy=readHostCapacityPolicyV1(shipped.hostCapacity),NOW=1_800_000_000_000;
type Row=(typeof fixture.cases)[number];
const grants=(row:Row):HostGrantV1[]=>row.grants.map((grant,at)=>({id:`grant-${at}`,operation:grant.operation,priority:grant.priority,jobs:1,cpu:1,reservedMegabytes:grant.reservedMegabytes,observedMegabytes:grant.observedMegabytes,admittedAtMs:NOW-grant.ageSeconds*1000,pid:100+at,startMs:1,bootAtMs:1}) as unknown as HostGrantV1);
const waiters=(row:Row):HostWaiterV1[]=>row.waiting.map((asked,at)=>({request:{id:`waiter-${at}`,operation:asked.operation,priority:asked.priority,minimumJobs:1,preferredJobs:1,fixedMegabytes:asked.wantedMegabytes,perJobMegabytes:0,minimumMegabytes:asked.leastMegabytes,cpuPerJob:1},arrivedAtMs:NOW-asked.waitingSeconds*1000,pid:1000+at,startMs:1}) as unknown as HostWaiterV1);
const sample=(row:Row):HostSampleV1=>({version:1,atMs:NOW,platform:"darwin",cores:10,totalMegabytes:row.totalMegabytes,availableMegabytes:row.availableMegabytes,pressure:row.pressure,load:null,swapUsedMegabytes:row.swapUsedMegabytes,swapOutMegabytesPerSecond:0,openFiles:100,openFilesMaximum:100000,attachedImages:null}) as unknown as HostSampleV1;
const answer=(row:Row)=>{const host=sample(row),lane=hostLightLaneV1(policy,host,grants(row),waiters(row),NOW)!;return {name:row.name,started:lane.decisions.map(found=>Number(found.id.slice(7))).sort((left,right)=>left-right),withheld:host.availableMegabytes-lane.host.availableMegabytes};};

test("the lane starts what the independent model starts",()=>{
 const oracle=Bun.spawnSync(["python3","-I",join(import.meta.dir,"🐍️.py")],{stdin:Buffer.from(JSON.stringify({policy:shipped.hostCapacity,cases:fixture.cases}))});
 expect(oracle.stderr.toString()).toBe("");
 expect(fixture.cases.map(answer)).toEqual(JSON.parse(oracle.stdout.toString()));
});

test("a queue of small requests behind resident services moves, also through the whole decision",()=>{
 for(const name of ["fourteen small requests behind eight services","twelve small requests behind four services, swap in use","five small requests behind services"]){
  const row=fixture.cases.find(found=>found.name===name)!,decided=evaluateHostCapacityV1(policy,sample(row),grants(row),waiters(row),NOW);
  expect(answer(row).started.length,name).toBeGreaterThan(0);
  expect(decided.decisions.filter(found=>found.verdict==="admit"&&found.reason==="light-lane").length,name).toBeGreaterThan(0);
 }
});

test("a critical host and three young commands keep the lane closed; the same commands after the aging bound open it",()=>{
 const started=(name:string)=>answer(fixture.cases.find(found=>found.name===name)!).started.length;
 expect(started("the same queue at critical pressure")).toBe(0);
 expect(started("the same queue behind three young commands of 340 MB")).toBe(0);
 expect(started("the same three commands after six minutes")).toBeGreaterThan(0);
});

test("a flood of new services fills the lane and stops",()=>{
 const flood=fixture.cases.find(found=>found.name==="a flood of twenty new services")!,after=fixture.cases.find(found=>found.name==="the flood after three of its services started")!;
 expect(answer(flood).started).toEqual([0,1,2]);
 expect(answer(after).started).toEqual([]);
});

test("a large request that waited long starts beside old services no later than before",()=>{
 const {large}=fixture,admits=(need:number,available:number)=>{
  const row={...fixture.cases[0]!,availableMegabytes:available,pressure:"normal",swapUsedMegabytes:0,grants:Array.from({length:large.services},()=>({operation:"interactive-service",priority:"interactive",reservedMegabytes:large.serviceMegabytes,observedMegabytes:210,ageSeconds:3600})),waiting:[{operation:"command",priority:"interactive",wantedMegabytes:need,leastMegabytes:need,waitingSeconds:large.waitingSeconds}]} as Row;
  return evaluateHostCapacityV1(policy,sample(row),grants(row),waiters(row),NOW).decisions[0]!.verdict;
 };
 for(const {needMegabytes,availableMegabytes} of large.starts){
  expect(admits(needMegabytes,availableMegabytes),`${needMegabytes} MB`).toBe("admit");
  expect(admits(needMegabytes,availableMegabytes-500),`${needMegabytes} MB, 500 less`).toBe("wait");
 }
});

test("a resident is an old grant, whatever its operation",()=>{
 const aging=policy.wait.agingMilliseconds!;
 expect(hostResidentGrantV1(policy,{admittedAtMs:NOW},NOW)).toBe(false);
 expect(hostResidentGrantV1(policy,{admittedAtMs:NOW-aging+1},NOW)).toBe(false);
 expect(hostResidentGrantV1(policy,{admittedAtMs:NOW-aging},NOW)).toBe(true);
});
