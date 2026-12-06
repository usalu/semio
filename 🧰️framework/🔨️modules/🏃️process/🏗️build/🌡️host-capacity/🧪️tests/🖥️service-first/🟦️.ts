/** 🖥️ Contract: the request of a user-facing interactive service (operation `interactive-service`) is admitted before every older batch request that does not fit, whatever those waited, and may use the memory the interactive reserve keeps back; the admitted ids equal an independent Python oracle. The preview handoff of 2026-12-05 waited 430 s for 768 MB behind two aged batch requests.
 * @see ./🐍️.py
 * @see ./🧫️fixtures/🔣️.json
 * @see ../../📏️decision/🟦️.ts (`hostServiceWaiterV1`) */
import {expect,test} from "bun:test";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {evaluateHostCapacityV1,hostServiceWaiterV1,readHostCapacityPolicyV1,withUnmanagedHostV1,type HostGrantV1,type HostSampleV1,type HostWaiterV1} from "../../🟦️.ts";
import buildPolicy from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json" with {type:"json"};
import fixture from "./🧫️fixtures/🔣️.json";

const python=testPythonV1()??Bun.which("python3")??"python3",oracle=fileURLToPath(new URL("./🐍️.py",import.meta.url));
const expected=(()=>{const done=Bun.spawnSync([python,"-I",oracle]);if(done.exitCode!==0)throw Error(new TextDecoder().decode(done.stderr));return JSON.parse(new TextDecoder().decode(done.stdout)) as string[][];})();
const policy=readHostCapacityPolicyV1((buildPolicy as unknown as {hostCapacity:unknown}).hostCapacity),now=1000000000;

const play=(row:(typeof fixture)["cases"][number])=>{
 const ledger:HostGrantV1[]=row.heldMegabytes===0?[]:[{id:"holderxxxxxx",operation:"run",jobs:1,cpu:1,reservedMegabytes:row.heldMegabytes,admittedAtMs:now-fixture.grantAgeSeconds*1000,observedMegabytes:row.heldMegabytes,pid:1,bootAtMs:0}];
 const host:HostSampleV1=withUnmanagedHostV1({version:1,atMs:now,platform:"darwin",cores:10,totalMegabytes:fixture.totalMegabytes,availableMegabytes:row.availableMegabytes,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:0,openFiles:1000,openFilesMaximum:245760,attachedImages:0},ledger);
 const queue:HostWaiterV1[]=fixture.waiters.map((entry,at)=>({request:{id:entry.id,operation:entry.operation,priority:entry.priority as "batch"|"interactive",minimumJobs:1,preferredJobs:1,fixedMegabytes:entry.megabytes,perJobMegabytes:0,cpuPerJob:1},arrivedAtMs:now-entry.waitedSeconds*1000,pid:at+1}));
 return evaluateHostCapacityV1(policy,host,ledger,queue,now).decisions.filter(decision=>decision.verdict==="admit").map(decision=>decision.id);
};

test("the admitted requests, in admission order, equal the independent Python oracle",()=>{
 fixture.cases.forEach((row,index)=>expect(play(row),row.name).toEqual(expected[index]!));
});

test("a service that arrives after older batch waiters is admitted first when it fits",()=>{
 expect(play(fixture.cases[0]!)).toEqual(["preview"]);
 expect(play(fixture.cases[1]!)[0]).toBe("preview");
 expect(play(fixture.cases[3]!),"nothing starts that does not fit the kernel's memory").toEqual([]);
});

test("only the operation interactive-service with the interactive class is a service",()=>{
 const request=(operation:string,priority:"batch"|"interactive")=>({request:{id:"x",operation,priority,minimumJobs:1,preferredJobs:1,fixedMegabytes:1,perJobMegabytes:0,cpuPerJob:1}});
 expect(hostServiceWaiterV1(request("interactive-service","interactive"))).toBe(true);
 expect(hostServiceWaiterV1(request("interactive-service","batch"))).toBe(false);
 expect(hostServiceWaiterV1(request("command","interactive"))).toBe(false);
});
