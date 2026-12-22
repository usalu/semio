/** 🗿️ Contract: a grant of a persistent operation (`wait.persistentOperations`, a resident service) never releases, so the memory it holds is not reachable for a head of the line: a head that fits only once it ended is unreachable and holds no line, and the stream behind it runs instead of freezing. Counted as reachable, such a head is a far head that only `wait.maximumBypasses` requests may pass once it waited its batch deadline.
 * @see ./🐍️.py
 * @see ./🧫️fixtures/🔣️.json
 * @see ../../📏️decision/🟦️.ts (`decideHostCapacityV1`) */
import {expect,test} from "bun:test";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {evaluateHostCapacityV1,readHostCapacityPolicyV1,withUnmanagedHostV1,type HostGrantV1,type HostWaiterV1} from "../../📏️decision/🟦️.ts";
import {pinnedBuildPolicyV1 as pinned} from "../📌️policy/🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json";

type Answer={ahead:number[];head:boolean};
const python=testPythonV1()??Bun.which("python3")??"python3",oracle=fileURLToPath(new URL("./🐍️.py",import.meta.url));
const expected=(()=>{const done=Bun.spawnSync([python,"-I",oracle]);if(done.exitCode!==0)throw Error(new TextDecoder().decode(done.stderr));return JSON.parse(new TextDecoder().decode(done.stdout)) as {persistent:Answer;classic:Answer}[];})();
const now=1_000_000_000,{persistentOperations:_persistent,...classicWait}=pinned.hostCapacity.wait as typeof pinned.hostCapacity.wait&{persistentOperations?:readonly string[]};
const withPersistent=readHostCapacityPolicyV1({...pinned.hostCapacity,wait:{...classicWait,persistentOperations:["interactive-service"]}});
const classic=readHostCapacityPolicyV1({...pinned.hostCapacity,wait:classicWait});
const ledger=fixture.grants.map((grant,at)=>({id:`grant${at}xxxxxxxx`,operation:grant.operation,jobs:1,cpu:1,reservedMegabytes:grant.megabytes,admittedAtMs:now-900_000,observedMegabytes:grant.megabytes,priority:(grant.operation)==="command"?"batch":"interactive",pid:1,startMs:1,bootAtMs:0}) as HostGrantV1);
const held=fixture.grants.reduce((sum,grant)=>sum+grant.megabytes,0);
const host=withUnmanagedHostV1({version:1,atMs:now,platform:"darwin",cores:10,totalMegabytes:fixture.totalMegabytes,availableMegabytes:fixture.totalMegabytes-fixture.unmanagedMegabytes-held,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:0,openFiles:1000,openFilesMaximum:245760,attachedImages:null},ledger);
const request=(id:string,megabytes:number)=>({operation:"command",minimumJobs:1,cpuPerJob:1,id,priority:"batch" as const,preferredJobs:1,fixedMegabytes:megabytes,perJobMegabytes:0});
const streamOf=(row:object):number[]=>(row as {stream?:number[]}).stream??fixture.stream;
const play=(row:(typeof fixture.cases)[number],used:typeof classic):Answer=>{
 const stream=streamOf(row),waited=row.headWaitedSeconds*1000,queue:HostWaiterV1[]=[{request:request("head",(row as {headMegabytes?:number}).headMegabytes??fixture.headMegabytes),arrivedAtMs:now-waited,pid:1,startMs:1},...stream.map((megabytes,at)=>({request:request(`later${at}xxxxxx`,megabytes),arrivedAtMs:now-waited+(1+at)*1000,pid:1,startMs:1}))];
 const admitted=evaluateHostCapacityV1(used,host,ledger,queue,now).decisions.filter(decision=>decision.verdict==="admit");
 return {ahead:stream.flatMap((_,at)=>admitted.some(decision=>decision.id===`later${at}xxxxxx`)?[at]:[]),head:admitted.some(decision=>decision.id==="head")};
};

test("the shipped policy declares the resident service as persistent",()=>{
 expect((pinned.hostCapacity.wait as {persistentOperations?:readonly string[]}).persistentOperations).toEqual(["interactive-service"]);
});

test("every scene equals the independent Python oracle with and without the persistent holder, and the persistent count lets strictly more run on an unreachable head",()=>{
 fixture.cases.forEach((row,at)=>{
  expect(play(row,withPersistent),`${row.name} (persistent)`).toEqual(expected[at]!.persistent);
  expect(play(row,classic),`${row.name} (classic)`).toEqual(expected[at]!.classic);
 });
 expect(expected.some(row=>row.persistent.ahead.length>row.classic.ahead.length),"the vectors reach the difference").toBe(true);
 const long=fixture.cases.findIndex(row=>streamOf(row).length>pinned.hostCapacity.wait.maximumBypasses);
 expect(play(fixture.cases[long]!,classic).ahead.length,"at most maximumBypasses run ahead of a far head").toBe(pinned.hostCapacity.wait.maximumBypasses-fixture.grants.length);
});

const native=process.env.SEMIO_NATIVE_CAPACITY_EVALUATOR;
test.skipIf(!native)("the native evaluator decides every vector like the TypeScript one",()=>{
 const rows=fixture.cases.map(row=>{const waited=row.headWaitedSeconds*1000;return {name:row.name,policy:withPersistent,host,ledger,waiters:[{request:request("head",(row as {headMegabytes?:number}).headMegabytes??fixture.headMegabytes),arrivedAtMs:now-waited,pid:1,startMs:1},...streamOf(row).map((megabytes,at)=>({request:request(`later${at}xxxxxx`,megabytes),arrivedAtMs:now-waited+(1+at)*1000,pid:1,startMs:1}))],now};});
 const done=Bun.spawnSync([native!],{stdin:Buffer.from(JSON.stringify(rows)),stdout:"pipe",stderr:"pipe"});
 expect(done.exitCode,done.stderr.toString()).toBe(0);
 const answers=JSON.parse(done.stdout.toString()) as {decisions:{id:string;verdict:string}[]}[];
 fixture.cases.forEach((row,at)=>{
  const admitted=answers[at]!.decisions.filter(decision=>decision.verdict==="admit");
  expect(streamOf(row).flatMap((_,index)=>admitted.some(decision=>decision.id===`later${index}xxxxxx`)?[index]:[]),row.name).toEqual(expected[at]!.persistent.ahead);
 });
});
