import neutral from "../../🧪️tests/🧫️fixtures/🔣️.json" with {type:"json"};
import {randomHostCaseV1,randomRampCaseV1,seededRandomV1,sqliteHostOracleV1} from "../../🧪️tests/🔮️sqlite/🟦️.ts";
import {expect, test} from "bun:test";
import {evaluateHostCapacityV1,isHostCapacityV1,readHostCapacityPolicyV1,type HostGrantV1,type HostRequestV1,type HostSampleV1,type HostWaiterV1} from "../🟦️.ts";
import build from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json" with {type:"json"};
import fixture from "./native-cases.json" with {type:"json"};

const executable=process.env.SEMIO_NATIVE_CAPACITY_EVALUATOR;
const policy=readHostCapacityPolicyV1(build.hostCapacity), now=fixture.now;

const casesV1=()=>{
 const corpus=fixture.scenarios.flatMap(scenario=>[0,1,17,1000,60_000,600_000].map(variation=>{
  const host={version:1,atMs:now,platform:"darwin",cores:8,totalMegabytes:16384,availableMegabytes:12000,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,
   load:1,openFiles:0,openFilesMaximum:1,attachedImages:0,...scenario.host} as HostSampleV1;
  const grants=(scenario.grants??[]).map((row,at)=>{
   const {age,lowAge,childlessAge,...grant}=row as typeof row&{age?:number;lowAge?:number;childlessAge?:number};
   return {...{id:"",operation:"command",priority:"batch",pid:at+10,bootAtMs:0,jobs:1,cpu:1,reservedMegabytes:1024,observedMegabytes:null,admittedAtMs:now-(age??2000)-variation},
    ...lowAge===undefined?{}:{lowSinceMs:now-lowAge},...childlessAge===undefined?{}:{childlessSinceMs:now-childlessAge},...grant} as HostGrantV1;
  });
  const waiters=scenario.requests.map((row,at)=>{
   const {age,session,upgrade,rebuild,...request}=row as typeof row&{age?:number;session?:string;upgrade?:boolean;rebuild?:string};
   return {pid:at+30,arrivedAtMs:now-(age??2)-variation,session,upgrade,rebuild,request:{...{operation:"command",priority:"batch",minimumJobs:1,
    preferredJobs:1,fixedMegabytes:0,perJobMegabytes:0,cpuPerJob:1},...request} as HostRequestV1} as HostWaiterV1;
  });
  return {name:scenario.name+" "+variation,policy,host,ledger:grants,waiters,now};
 }));
 const random=seededRandomV1(407);
 const sql=Array.from({length:300},(_,index)=>index%2===0?randomHostCaseV1(random,index):randomRampCaseV1(random,index));
 corpus.push(...sql.map(row=>({name:row.name,policy,host:row.host,ledger:[...row.ledger],waiters:[...row.queue],now:row.nowMs})));
 const neutralPolicy=readHostCapacityPolicyV1(neutral.policy);
 const sqlCases=[...neutral.cases,...neutral.corpus,...neutral.rampCases,...neutral.rampCorpus];
 corpus.push(...sqlCases.map(row=>({name:row.name,policy:neutralPolicy,host:row.host as HostSampleV1,ledger:row.ledger as HostGrantV1[],waiters:row.queue as HostWaiterV1[],now:row.nowMs})));
 return {corpus,sqlCases,neutralPolicy};
};

const SLICES=12;
for(let slice=0;slice<SLICES;slice++)test(`host admission matches the independent SQL reading for authored snapshots, perturbed arrivals and random hosts (slice ${slice+1} of ${SLICES})`,()=>{
 const {corpus,sqlCases,neutralPolicy}=casesV1();
 expect(corpus.length).toBeGreaterThan(sqlCases.length);
 for(const [at,row] of sqlCases.entries()){
  if(at%SLICES!==slice)continue;
  const mine=corpus[corpus.length-sqlCases.length+at]!;
  expect(JSON.parse(JSON.stringify(evaluateHostCapacityV1(mine.policy,mine.host,mine.ledger,mine.waiters,mine.now))),row.name).toEqual(JSON.parse(JSON.stringify(sqliteHostOracleV1(neutralPolicy,row as never))));
 }
});

test("the budget boundary distinguishes a fitting minimum from an impossible request",()=>{
 const base=neutral.cases.find(row=>row.name==="foreign-pressure-never-creates-a-barrier")!;
 const neutralPolicy=readHostCapacityPolicyV1(neutral.policy);
 for(const [megabytes,verdict,reason] of [[26214,"admit","fits"],[26215,"admit","fits"],[26216,"wait","never"]] as const){
  const item={...base,host:{...base.host,availableMegabytes:base.host.totalMegabytes},queue:[{...base.queue[0]!,request:{...base.queue[0]!.request,fixedMegabytes:megabytes,minimumMegabytes:megabytes}}]};
  const actual=evaluateHostCapacityV1(neutralPolicy,item.host as HostSampleV1,item.ledger as HostGrantV1[],item.queue as HostWaiterV1[],item.nowMs);
  expect(actual.decisions[0]).toMatchObject({verdict,reason});
  expect(sqliteHostOracleV1(neutralPolicy,item as never)).toEqual(actual);
 }
});

test("an idle memory override dips at most half the host floor after waiting",()=>{
 const base=neutral.cases.find(row=>row.name==="foreign-pressure-never-creates-a-barrier")!,nowMs=3_000_000;
 const neutralPolicy=readHostCapacityPolicyV1(neutral.policy);
 for(const [megabytes,verdict,reason] of [[3447,"admit","fits"],[3448,"admit","override"],[6723,"admit","override"],[6724,"wait","memory"]] as const){
  const item={...base,nowMs,host:{...base.host,atMs:nowMs,availableMegabytes:10000,load:0,openFiles:null,openFilesMaximum:null,attachedImages:null},queue:[{...base.queue[0]!,arrivedAtMs:0,request:{...base.queue[0]!.request,fixedMegabytes:megabytes}}]};
  expect(isHostCapacityV1("Host",item.host)).toBe(true);
  expect(isHostCapacityV1("Waiter",item.queue[0])).toBe(true);
  const actual=evaluateHostCapacityV1(neutralPolicy,item.host as HostSampleV1,item.ledger as HostGrantV1[],item.queue as HostWaiterV1[],nowMs);
  expect(actual.floorMegabytes).toBe(6553);
  expect(actual.decisions[0]).toMatchObject({verdict,reason});
  expect(sqliteHostOracleV1(neutralPolicy,item as never)).toEqual(actual);
 }
});

test.skipIf(!executable)("native host admission matches independent decisions for authored snapshots and perturbed arrivals",()=>{
 const {corpus,sqlCases,neutralPolicy}=casesV1();
 const observed=Bun.spawnSync([executable!],{stdin:Buffer.from(JSON.stringify(corpus)),stdout:"pipe",stderr:"pipe"});
 expect(observed.exitCode,observed.stderr.toString()).toBe(0);
 const payload=observed.stdout.toString();
 expect(payload).not.toMatch(/"(?:floorMegabytes|unrealizedMegabytes|jobs|reservedMegabytes)":-?[0-9]+\.0(?=[,}])/u);
 const actual=JSON.parse(payload);
 for(const [at,row] of corpus.entries())expect(actual[at],row.name).toEqual(JSON.parse(JSON.stringify(evaluateHostCapacityV1(row.policy,row.host,row.ledger,row.waiters,row.now))));
 for(const [at,row] of sqlCases.entries())expect(actual[actual.length-sqlCases.length+at],row.name).toEqual(JSON.parse(JSON.stringify(sqliteHostOracleV1(neutralPolicy,row as never))));
});

test("a unit growth of a live parent is served by the memory the host has, a plain request of its size waits at the exhausted budget, and the waiting line says the host had the memory",()=>{
 const scenarios=fixture.scenarios.filter(row=>row.name.includes("exhausted budget"));
 expect(scenarios.length).toBe(2);
 const verdicts=scenarios.map(scenario=>{
  const host={version:1,atMs:now,platform:"darwin",cores:8,totalMegabytes:16384,availableMegabytes:12000,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:0,openFilesMaximum:1,attachedImages:0,...scenario.host} as HostSampleV1;
  const ledger=(scenario.grants??[]).map((row,at)=>({...{id:"",operation:"command",priority:"batch",pid:at+10,bootAtMs:0,jobs:1,cpu:1,reservedMegabytes:1024,observedMegabytes:null,admittedAtMs:now-(row as {age?:number}).age!},...row} as unknown as HostGrantV1));
  const waiters=scenario.requests.map((row,at)=>({pid:at+30,arrivedAtMs:now-2,request:{...{operation:"command",priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:0,perJobMegabytes:0,cpuPerJob:1},...row} as unknown as HostRequestV1} as HostWaiterV1));
  const evaluation=evaluateHostCapacityV1(policy,host,ledger,waiters,now);
  return {binding:evaluation.binding,room:evaluation.headroomMegabytes,verdict:evaluation.decisions[0]!.verdict,reason:evaluation.decisions[0]!.reason};
 });
 expect(verdicts[0]).toMatchObject({binding:"budget",verdict:"admit"});
 expect(verdicts[0]!.room,"the budget is exhausted: only the physical room admitted the growth").toBeLessThan(534);
 expect(verdicts[1]).toMatchObject({binding:"budget",verdict:"wait",reason:"memory"});
});

test("a session over its budget uses memory no competing session can use, and still serves a competitor that fits",()=>{
 const decide=(name:string)=>{
  const scenario=fixture.scenarios.find(row=>row.name.startsWith(name))!;
  const host={version:1,atMs:now,platform:"darwin",cores:8,totalMegabytes:16384,availableMegabytes:12000,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:0,openFilesMaximum:1,attachedImages:0,...scenario.host} as HostSampleV1;
  const ledger=(scenario.grants??[]).map((row,at)=>({...{id:"",operation:"command",priority:"batch",pid:at+10,bootAtMs:0,jobs:1,cpu:1,reservedMegabytes:1024,observedMegabytes:null,admittedAtMs:now-(row as {age?:number}).age!},...row} as unknown as HostGrantV1));
  const waiters=scenario.requests.map((row,at)=>({pid:at+30,arrivedAtMs:now-((row as {age?:number}).age??2),session:(row as {session?:string}).session,request:{...{operation:"command",priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:0,perJobMegabytes:0,cpuPerJob:1},...row} as unknown as HostRequestV1} as HostWaiterV1));
  return Object.fromEntries(evaluateHostCapacityV1({...policy,lightLane:undefined,memory:{...policy.memory,sessionCapBasisPoints:4000}} as typeof policy,host,ledger,waiters,now).decisions.map(row=>[row.id,row.verdict+":"+row.reason]));
 };
 expect(decide("a session-limited request is admitted when the competing session's").older,"nothing the other session asked fits the free memory: the budget leaves none idle").toMatch(/^admit/u);
 expect(decide("an older session-limited request leaves usable memory").smaller,"a competitor that fits is served first").toMatch(/^admit/u);
});

test("an idle host keeps a request waiting that not even the drained memory holds",()=>{
 const run=(name:string)=>{
  const scenario=fixture.scenarios.find(row=>row.name.startsWith(name))!;
  const host={version:1,atMs:now,platform:"darwin",cores:8,totalMegabytes:16384,availableMegabytes:12000,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:0,openFilesMaximum:1,attachedImages:0,...scenario.host} as HostSampleV1;
  const waiters=scenario.requests.map((row,at)=>{const {age,...request}=row as typeof row&{age?:number};return {pid:at+30,arrivedAtMs:now-(age??2),request:{...{operation:"command",priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:0,perJobMegabytes:0,cpuPerJob:1},...request}} as HostWaiterV1;});
  return evaluateHostCapacityV1(policy,host,[],waiters,now).decisions[0]!;
 };
 expect(run("idle host short of its floor")).toMatchObject({verdict:"wait",reason:"memory"});
 expect(run("idle host without the memory")).toMatchObject({verdict:"wait",reason:"memory"});
});
