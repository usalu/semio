/** 🪶️ Contract: a light cargo request (`cargo metadata`, `tree`, ...: `request.light`) is not held behind an older compile request that waits for memory and starts as soon as its own small reservation fits; the same request without the flag waits behind the head of the line; the admitted ids equal an independent Python oracle.
 * @see ./🐍️.py
 * @see ./🧫️fixtures/🔣️.json
 * @see ../../📏️decision/🟦️.ts (`light`) */
import {expect,test} from "bun:test";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {evaluateHostCapacityV1,readHostCapacityPolicyV1,withUnmanagedHostV1,type HostGrantV1,type HostSampleV1,type HostWaiterV1} from "../../🟦️.ts";
import {pinnedBuildPolicyV1 as buildPolicy,pinnedPolicyFileV1} from "../📌️policy/🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json";

const python=testPythonV1()??Bun.which("python3")??"python3",oracle=fileURLToPath(new URL("./🐍️.py",import.meta.url));
const expected=(()=>{const done=Bun.spawnSync([python,"-I",oracle],{env:{...process.env,POLICY:pinnedPolicyFileV1()}});if(done.exitCode!==0)throw Error(new TextDecoder().decode(done.stderr));return JSON.parse(new TextDecoder().decode(done.stdout)) as string[][];})();
const policy=readHostCapacityPolicyV1((buildPolicy as unknown as {hostCapacity:unknown}).hostCapacity),now=1000000000;

const play=(row:(typeof fixture)["cases"][number])=>{
 const ledger:HostGrantV1[]=row.heldMegabytes===0?[]:[{id:"holderxxxxxx",operation:"run",jobs:1,cpu:1,reservedMegabytes:row.heldMegabytes,admittedAtMs:now-fixture.grantAgeSeconds*1000,observedMegabytes:row.heldMegabytes,priority:"interactive",pid:1,startMs:1,bootAtMs:0}];
 const host:HostSampleV1=withUnmanagedHostV1({version:1,atMs:now,platform:"darwin",cores:10,totalMegabytes:fixture.totalMegabytes,availableMegabytes:row.availableMegabytes,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:0,openFiles:1000,openFilesMaximum:245760,attachedImages:null},ledger);
 const queue:HostWaiterV1[]=row.waiters.map((entry,at)=>({request:{id:entry.id,operation:entry.operation,priority:"batch" as const,minimumJobs:1,preferredJobs:1,fixedMegabytes:entry.megabytes,perJobMegabytes:0,cpuPerJob:1,...("light" in entry&&entry.light?{light:true}:{})},arrivedAtMs:now-entry.waitedSeconds*1000,pid:at+1,startMs:1}));
 return evaluateHostCapacityV1(policy,host,ledger,queue,now).decisions.filter(decision=>decision.verdict==="admit").map(decision=>decision.id).sort();
};

test("the admitted requests equal the independent Python oracle",()=>{
 fixture.cases.forEach((row,index)=>expect(play(row),row.name).toEqual(expected[index]!));
});

test("a light request starts ahead of older compile requests that wait for memory, the same request without the flag does not",()=>{
 expect(play(fixture.cases[0]!)).toEqual(["metadata"]);
 expect(play(fixture.cases[1]!)).toEqual([]);
 expect(play(fixture.cases[3]!),"nothing starts that does not fit the kernel's memory").toEqual([]);
});
