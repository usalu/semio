/** 🛤️ Contract: a small request (the declared `lightLane`) starts at once against a lane of memory that heavy requests cannot consume, however saturated the host is and however long heavy requests wait; without a declared lane nothing changes. The lane decisions equal the independent Python oracle, and the TypeScript and Rust evaluators agree on every request that starts.
 * @see ./🐍️.py
 * @see ./🦀️.rs
 * @see ./🧫️fixtures/🔣️.json
 * @see ../../📏️decision/🟦️.ts (`hostLightLaneV1`) */
import {expect,test} from "bun:test";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {evaluateHostCapacityV1,hostLightLaneV1,readHostCapacityPolicyV1,withUnmanagedHostV1,type HostGrantV1,type HostSampleV1,type HostWaiterV1} from "../../🟦️.ts";
import {pinnedBuildPolicyV1 as buildPolicy} from "../📌️policy/🟦️.ts";
import shipped from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json";
import fixture from "./🧫️fixtures/🔣️.json";

const python=testPythonV1()??Bun.which("python3")??"python3",oracle=fileURLToPath(new URL("./🐍️.py",import.meta.url));
const expected=(()=>{const done=Bun.spawnSync([python,"-I",oracle]);if(done.exitCode!==0)throw Error(new TextDecoder().decode(done.stderr));return JSON.parse(new TextDecoder().decode(done.stdout)) as {laneAdmits:string[];heavyView:number}[];})();
const now=1000000000,hostCapacity=(buildPolicy as unknown as {hostCapacity:object}).hostCapacity;
const policyOf=(lane:boolean)=>readHostCapacityPolicyV1(lane?{...hostCapacity,lightLane:fixture.lane}:hostCapacity);

const setup=(row:(typeof fixture)["cases"][number])=>{
 const ledger:HostGrantV1[]=row.grants.map((grant,at)=>({id:`grant${at}xxxxxxxx`,operation:"command",jobs:1,cpu:1,reservedMegabytes:grant.reservedMegabytes,admittedAtMs:now-fixture.grantAgeSeconds*1000,observedMegabytes:grant.reservedMegabytes,pid:1,startMs:1,bootAtMs:0,...("nested" in grant&&grant.nested?{nestedIn:"grant0xxxxxxxx"}:{})}));
 const host:HostSampleV1=withUnmanagedHostV1({version:1,atMs:now,platform:"darwin",cores:10,totalMegabytes:fixture.totalMegabytes,availableMegabytes:row.availableMegabytes,pressure:row.pressure as "normal"|"critical",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:0,openFiles:1000,openFilesMaximum:245760,attachedImages:0},ledger);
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

test("every request that starts equals the shared vector, a small request starts on a saturated host and a heavy one never takes the lane",()=>{
 fixture.cases.forEach(row=>{
  const {ledger,host,queue}=setup(row),started=evaluateHostCapacityV1(policyOf(row.lane),host,ledger,queue,now).decisions.filter(decision=>decision.verdict==="admit").map(decision=>decision.id).sort();
  expect(started,row.name).toEqual([...row.admitted].sort());
 });
});

test("the shipped policy declares the lane and a policy without one decides as before",()=>{
 expect((shipped.hostCapacity as {lightLane?:unknown}).lightLane).toEqual({megabytes:2048,maximumRequestMegabytes:1024});
 const {ledger,host,queue}=setup(fixture.cases[1]!);
 expect(hostLightLaneV1(policyOf(false),host,ledger,queue)).toBeUndefined();
});
