/** 🛤️ Contract: a small request (the declared `lightLane`) starts at once against a reserved lane of memory even while heavy requests wait; without a declared lane nothing changes, and a small request then starts past a heavy head only as one of the at most `wait.maximumBypasses` bypasses of a far head past its batch deadline. The lane decisions equal the independent Python oracle, and the TypeScript and Rust evaluators agree on every request that starts.
 * @see ./🐍️.py
 * @see ./🦀️.rs
 * @see ./🧫️fixtures/🔣️.json
 * @see ./🧫️fixtures/🗓️scheduled.json
 * @see ../../📏️decision/🟦️.ts (`hostLightLaneV1`) */
import {expect,test} from "bun:test";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {evaluateHostCapacityV1,hostLightLaneV1,readHostCapacityPolicyV1,withUnmanagedHostV1,type HostGrantV1,type HostSampleV1,type HostWaiterV1} from "../../🟦️.ts";
import {fullLaneHostPolicyV1,pinnedBuildPolicyV1 as buildPolicy} from "../📌️policy/🟦️.ts";
import shipped from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json";
import fixture from "./🧫️fixtures/🔣️.json";
import scheduled from "./🧫️fixtures/🗓️scheduled.json";

const python=testPythonV1()??Bun.which("python3")??"python3",oracle=fileURLToPath(new URL("./🐍️.py",import.meta.url));
const expected=(()=>{const done=Bun.spawnSync([python,"-I",oracle]);if(done.exitCode!==0)throw Error(new TextDecoder().decode(done.stderr));return JSON.parse(new TextDecoder().decode(done.stdout)) as {laneAdmits:string[];heavyView:number;farAdmits:string[]}[];})();
const now=1000000000,hostCapacity=(buildPolicy as unknown as {hostCapacity:object}).hostCapacity;
const policyOf=(lane:boolean)=>readHostCapacityPolicyV1(lane?{...hostCapacity,lightLane:fixture.lane}:hostCapacity);

const setup=(row:(typeof fixture)["cases"][number])=>{
 const ledger:HostGrantV1[]=row.grants.map((grant,at)=>({id:`grant${at}xxxxxxxx`,operation:"command",jobs:1,cpu:1,reservedMegabytes:grant.reservedMegabytes,admittedAtMs:now-fixture.grantAgeSeconds*1000,observedMegabytes:grant.reservedMegabytes,priority:"batch",pid:1,startMs:1,bootAtMs:0,...("nested" in grant&&grant.nested?{nestedIn:"grant0xxxxxxxx"}:{})}));
 const host:HostSampleV1=withUnmanagedHostV1({version:1,atMs:now,platform:"darwin",cores:10,totalMegabytes:fixture.totalMegabytes,availableMegabytes:row.availableMegabytes,pressure:row.pressure as "normal"|"critical",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:0,openFiles:1000,openFilesMaximum:245760,attachedImages:null},ledger);
 const queue:HostWaiterV1[]=row.waiters.map((entry,at)=>({request:{id:entry.id,operation:"command",priority:"batch" as const,minimumJobs:1,preferredJobs:1,fixedMegabytes:entry.megabytes,perJobMegabytes:0,cpuPerJob:1,...("elastic" in entry&&entry.elastic?{elastic:true}:{})},arrivedAtMs:now-entry.waitedSeconds*1000,pid:at+1,startMs:1}));
 return{ledger,host,queue};
};

test("the lane admits and withholds exactly what the independent Python oracle says",()=>{
 fixture.cases.forEach((row,index)=>{
  const {ledger,host,queue}=setup(row),lane=hostLightLaneV1(policyOf(row.lane),host,ledger.filter(grant=>grant.nestedIn===undefined),queue);
  expect(lane?.decisions.map(decision=>decision.id).sort()??[],row.name).toEqual([...expected[index]!.laneAdmits].sort());
  expect(lane?.host.availableMegabytes??host.availableMegabytes,row.name).toBe(expected[index]!.heavyView);
  expect(lane?.decisions.every(decision=>decision.reason==="light-lane"&&decision.verdict==="admit")??true).toBe(true);
 });
});

/** 🛤️ The ids a vector row declares as idle-lane loans; rows without loans declare none. */
const loanAdmitsV1=(row:object):string[]=>"loanAdmits" in row&&Array.isArray(row.loanAdmits)?row.loanAdmits.filter((id):id is string=>typeof id==="string"):[];
test("small requests of scheduled jobs use the lane at raised pressure as the independent Python oracle says",()=>{
 const done=Bun.spawnSync([python,"-I",oracle,"🗓️scheduled.json"]);expect(done.exitCode).toBe(0);
 const answers=JSON.parse(new TextDecoder().decode(done.stdout)) as {laneAdmits:string[]}[];
 scheduled.cases.forEach((row,index)=>{
  const {ledger,host,queue}=setup(row as never),asked=queue.map((waiter,at)=>({...waiter,request:{...waiter.request,inherit:row.waiters[at]!.job}})),lane=hostLightLaneV1(policyOf(true),host,ledger,asked);
  expect(lane!.decisions.map(decision=>decision.id).sort(),row.name).toEqual([...answers[index]!.laneAdmits].sort());
  expect(evaluateHostCapacityV1(policyOf(true),host,ledger,asked,now).decisions.filter(decision=>decision.verdict==="admit").map(decision=>decision.id).sort(),row.name).toEqual([...row.admitted].sort());
 });
});

test("the shared vectors distinguish reserved-lane admissions from idle-lane loans",()=>{
 fixture.cases.forEach((row,index)=>{
  const {ledger,host,queue}=setup(row),decisions=evaluateHostCapacityV1(policyOf(row.lane),host,ledger,queue,now).decisions;
  const started=decisions.filter(decision=>decision.verdict==="admit").map(decision=>decision.id).sort();
  const loans=decisions.filter(decision=>decision.reason==="lane-loan");
  expect(loans.map(decision=>decision.id).sort(),row.name).toEqual(loanAdmitsV1(row).sort());
  expect(loans.every(decision=>decision.verdict==="admit"&&decision.trace?.rule!==undefined&&decision.trace.rule!=="lane-loan" as string),row.name).toBe(true);
  expect(started,row.name).toEqual([...row.admitted].sort());
  const bypassed=expected[index]!.farAdmits;
  expect(bypassed.length,`at most maximumBypasses run ahead of a far head: ${row.name}`).toBeLessThanOrEqual(policyOf(row.lane).wait.maximumBypasses);
  expect(started,row.name).toEqual(expect.arrayContaining(bypassed));
  if(!row.lane&&bypassed.length>0) expect(started,row.name).toEqual([...bypassed].sort());
 });
});

test("the shipped policy declares the lane and a policy without one decides as before",()=>{
 expect(fullLaneHostPolicyV1.lightLane).toEqual({megabytes:2048,maximumRequestMegabytes:1024});expect(shipped.hostCapacity.lightLane.scaleBasisPoints).toBe(625);
 const {ledger,host,queue}=setup(fixture.cases[1]!);
 expect(hostLightLaneV1(policyOf(false),host,ledger,queue)).toBeUndefined();
});
