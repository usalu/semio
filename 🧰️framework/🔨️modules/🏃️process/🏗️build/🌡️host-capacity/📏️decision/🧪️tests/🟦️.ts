import neutral from "../../🧪️tests/🧫️fixtures/🔣️.json" with {type:"json"};
import {randomHostCaseV1,randomRampCaseV1,seededRandomV1,sqliteHostOracleV1} from "../../🧪️tests/🔮️sqlite/🟦️.ts";
import {expect, test} from "bun:test";
import {evaluateHostCapacityV1,readHostCapacityPolicyV1,type HostGrantV1,type HostRequestV1,type HostSampleV1,type HostWaiterV1} from "../🟦️.ts";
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
   return {...{id:"",operation:"command",pid:at+10,bootAtMs:0,jobs:1,cpu:1,reservedMegabytes:1024,observedMegabytes:null,admittedAtMs:now-(age??2000)-variation},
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

test("host admission matches the independent SQL reading for authored snapshots, perturbed arrivals and random hosts",()=>{
 const {corpus,sqlCases,neutralPolicy}=casesV1();
 expect(corpus.length).toBeGreaterThan(sqlCases.length);
 for(const [at,row] of sqlCases.entries()){
  const mine=corpus[corpus.length-sqlCases.length+at]!;
  expect(JSON.parse(JSON.stringify(evaluateHostCapacityV1(mine.policy,mine.host,mine.ledger,mine.waiters,mine.now))),row.name).toEqual(JSON.parse(JSON.stringify(sqliteHostOracleV1(neutralPolicy,row as never))));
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
