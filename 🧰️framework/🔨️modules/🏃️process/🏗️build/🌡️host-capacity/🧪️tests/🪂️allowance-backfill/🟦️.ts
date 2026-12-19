/** 🪂️ Contract: the backfill allowance. When no shadow vouches for it (the grants that hold the memory carry no learned duration), a request that fits the room now runs ahead of a head of the line that cannot fit if it is expected to end within `wait.backfillAllowanceMilliseconds` (its learned duration, else `wait.backfillAssumedMilliseconds`, stretched by the margin) and the head waited less than `wait.backfillFreezeMilliseconds`; from the freeze on nothing runs ahead and the memory drains toward the head, so a head waits at most the freeze plus one allowance. The queue of 2026-12-09 is a vector: 2364 MB spare, a 4096 MB head that waited 567 s, three 1549 MB cargo requests that waited about 460 s.
 * @see ./🐍️.py
 * @see ./🧫️fixtures/🔣️.json
 * @see ../../📏️decision/🟦️.ts (`hostBackfillAllowanceV1`) */
import {expect,test} from "bun:test";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {evaluateHostCapacityV1,hostBackfillAllowanceV1,readHostCapacityPolicyV1,withUnmanagedHostV1,type HostGrantV1,type HostWaiterV1} from "../../📏️decision/🟦️.ts";
import {pinnedBuildPolicyV1 as pinned} from "../📌️policy/🟦️.ts";
import shipped from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json";
import fixture from "./🧫️fixtures/🔣️.json";

type Item={megabytes:number;expectedSeconds?:number};
type Case={name:string;spareMegabytes:number;headWaitedSeconds:number;headMegabytes:number;stream:Item[]};
const python=testPythonV1()??Bun.which("python3")??"python3",oracle=fileURLToPath(new URL("./🐍️.py",import.meta.url));
const expected=(()=>{const done=Bun.spawnSync([python,"-I",oracle]);if(done.exitCode!==0)throw Error(new TextDecoder().decode(done.stderr));return JSON.parse(new TextDecoder().decode(done.stdout)) as {cases:{ahead:number[];head:boolean}[];observed:{allowance:{ahead:number[];head:boolean};classic:{ahead:number[];head:boolean}}[]};})();
const wait={...shipped.hostCapacity.wait,backfillAllowanceMilliseconds:600000,backfillFreezeMilliseconds:900000},now=1_000_000_000,cases=fixture.cases as Case[];
const withAllowance=readHostCapacityPolicyV1({...pinned.hostCapacity,wait:{...pinned.hostCapacity.wait,backfillAllowanceMilliseconds:wait.backfillAllowanceMilliseconds,backfillAssumedMilliseconds:wait.backfillAssumedMilliseconds,backfillFreezeMilliseconds:wait.backfillFreezeMilliseconds}});
const classic=readHostCapacityPolicyV1(pinned.hostCapacity);

const ledgerOf=(grants:readonly number[]):HostGrantV1[]=>grants.map((megabytes,at)=>({id:`grant${at}xxxxxxxx`,operation:"command",jobs:1,cpu:1,reservedMegabytes:megabytes,admittedAtMs:now-900_000,observedMegabytes:megabytes,priority:"batch",pid:1,startMs:1,bootAtMs:0}) as HostGrantV1);
const ledger=ledgerOf(fixture.grants);
const hostOf=(available:number,ledger:readonly HostGrantV1[]=ledgerOf(fixture.grants))=>withUnmanagedHostV1({version:1,atMs:now,platform:"darwin",cores:10,totalMegabytes:fixture.totalMegabytes,availableMegabytes:available,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:0,openFiles:1000,openFilesMaximum:245760,attachedImages:null},ledger);
const request=(id:string,megabytes:number,extra:object={})=>({operation:"command",minimumJobs:1,cpuPerJob:1,id,priority:"batch" as const,preferredJobs:1,fixedMegabytes:megabytes,perJobMegabytes:0,...extra});
type Observed={name:string;spareMegabytes:number;availableMegabytes:number;headWaitedSeconds:number;headMegabytes:number;stream:Item[]};
const observedScene=(row:Observed)=>{
 const grants=ledgerOf(fixture.asObserved.grants);
 const queue:HostWaiterV1[]=[{request:request("head",row.headMegabytes),arrivedAtMs:now-row.headWaitedSeconds*1000,pid:1,startMs:1},...row.stream.map((item,at)=>({request:request(`later${at}xxxxxx`,item.megabytes),arrivedAtMs:now-(row.headWaitedSeconds-1-at)*1000,pid:1,startMs:1}))];
 return {queue,grants,host:hostOf(row.availableMegabytes,grants)};
};
const scene=(row:Case)=>{
 const queue:HostWaiterV1[]=[{request:request("head",row.headMegabytes),arrivedAtMs:now-row.headWaitedSeconds*1000,pid:1,startMs:1},...row.stream.map((item,at)=>({request:request(`later${at}xxxxxx`,item.megabytes,item.expectedSeconds===undefined?{}:{expectedMilliseconds:item.expectedSeconds*1000}),arrivedAtMs:now-(row.headWaitedSeconds-1-at)*1000,pid:1,startMs:1}))];
 return {queue,host:hostOf((fixture.availableBySpare as Record<string,number>)[String(row.spareMegabytes)]!)};
};
const play=(row:Case,used=withAllowance)=>{
 const {queue,host}=scene(row),evaluation=evaluateHostCapacityV1(used,host,ledger,queue,now),admitted=evaluation.decisions.filter(decision=>decision.verdict==="admit");
 return {evaluation,answer:{ahead:row.stream.flatMap((_,at)=>admitted.some(decision=>decision.id===`later${at}xxxxxx`)?[at]:[]),head:admitted.some(decision=>decision.id==="head")}};
};

test("the policy of the vectors carries the allowance numbers (the shipped policy replaced the allowance by the backfill horizon)",()=>{
 expect({marginBasisPoints:wait.backfillMarginBasisPoints,allowanceMilliseconds:wait.backfillAllowanceMilliseconds,assumedMilliseconds:wait.backfillAssumedMilliseconds,freezeMilliseconds:wait.backfillFreezeMilliseconds,bypassMilliseconds:wait.bypassMilliseconds,headOfLineMilliseconds:pinned.hostCapacity.wait.headOfLineMilliseconds}).toEqual(fixture.policy);
});

test("every scene measures the spare its vector names, and the requests that run ahead and the head equal the independent Python oracle on the live queue, the freeze bound and the sweeps",()=>{
 cases.forEach((row,index)=>{
  const {evaluation,answer}=play(row);
  expect(evaluation.headroomMegabytes,row.name).toBe(row.spareMegabytes);
  expect(answer,row.name).toEqual(expected.cases[index]!);
 });
 expect(expected.cases.some(row=>row.ahead.length>0&&!row.head)&&expected.cases.some(row=>row.ahead.length===0&&!row.head),"vectors reach both verdicts").toBe(true);
});

test("the live queue admits exactly one cargo request now and none once the head reached the freeze bound",()=>{
 expect(play(cases[0]!).answer).toEqual({ahead:[0],head:false});
 const frozen=cases.find(row=>row.name.startsWith("a head that waited the freeze"))!;
 expect(play(frozen).answer).toEqual({ahead:[],head:false});
});

test("the head is delayed by at most the freeze plus one allowance: past the freeze no request runs ahead whatever it is expected to take",()=>{
 const freeze=wait.backfillFreezeMilliseconds!;
 for(const [seconds,expectation] of [[freeze/1000-1,true],[freeze/1000,false],[freeze/1000+300,false]] as const){
  const row={...cases[0]!,headWaitedSeconds:seconds,stream:[{megabytes:1549,expectedSeconds:30}]};
  expect(play(row).answer.ahead.length>0,`${seconds} s`).toBe(expectation);
 }
});

test("without the allowance fields the decision is the classic one: the live queue admits nothing ahead of the head",()=>{
 expect(play(cases[0]!,classic).answer).toEqual({ahead:[],head:false});
});

test("the allowance rule alone: the stretched duration against the allowance and the head's wait against the freeze",()=>{
 const rule=(expectedMilliseconds:number|undefined,headWaitedMilliseconds:number)=>hostBackfillAllowanceV1(withAllowance,{...expectedMilliseconds===undefined?{}:{expectedMilliseconds},headWaitedMilliseconds});
 expect(rule(undefined,0),"the assumed duration").toBe(true);
 expect(rule(400_000,0)).toBe(true);
 expect(rule(400_001,0)).toBe(false);
 expect(rule(1,wait.backfillFreezeMilliseconds!-1)).toBe(true);
 expect(rule(1,wait.backfillFreezeMilliseconds!)).toBe(false);
 expect(hostBackfillAllowanceV1(classic,{expectedMilliseconds:1,headWaitedMilliseconds:0}),"no allowance, no backfill").toBe(false);
});

const native=process.env.SEMIO_NATIVE_CAPACITY_EVALUATOR;
test.skipIf(!native)("the native evaluator decides every vector like the TypeScript one",()=>{
 const rows=cases.map(row=>{const {queue,host}=scene(row);return {name:row.name,policy:withAllowance,host,ledger,waiters:queue,now};});
 const done=Bun.spawnSync([native!],{stdin:Buffer.from(JSON.stringify(rows)),stdout:"pipe",stderr:"pipe"});
 expect(done.exitCode,done.stderr.toString()).toBe(0);
 const answers=JSON.parse(done.stdout.toString()) as {decisions:{id:string;verdict:string}[]}[];
 cases.forEach((row,index)=>{
  const admitted=answers[index]!.decisions.filter(decision=>decision.verdict==="admit");
  expect(row.stream.flatMap((_,at)=>admitted.some(decision=>decision.id===`later${at}xxxxxx`)?[at]:[]),row.name).toEqual(expected.cases[index]!.ahead);
 });
});

test("the queue as it was first built from the live observation equals the oracle under both policies: the far-head yield alone under the classic one, the allowance on top of it under the shipped one, near head or far",()=>{
 (fixture.asObserved.cases as Observed[]).forEach((row,at)=>{
  for(const [used,key] of [[withAllowance,"allowance"],[classic,"classic"]] as const){
   const {queue,grants,host}=observedScene(row),evaluation=evaluateHostCapacityV1(used,host,grants,queue,now),admitted=evaluation.decisions.filter(decision=>decision.verdict==="admit");
   expect(evaluation.headroomMegabytes,row.name).toBe(row.spareMegabytes);
   expect({ahead:row.stream.flatMap((_,index)=>admitted.some(decision=>decision.id===`later${index}xxxxxx`)?[index]:[]),head:admitted.some(decision=>decision.id==="head")},`${row.name} (${key})`).toEqual(expected.observed[at]![key]);
  }
 });
 expect(expected.observed[1]!.allowance.ahead.length,"a near head at 3952 MB lets requests run ahead under the allowance").toBeGreaterThan(0);
 expect(expected.observed[1]!.classic.ahead,"and holds the line without it").toEqual([]);
});
