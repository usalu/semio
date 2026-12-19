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
 const ledger:HostGrantV1[]=row.heldMegabytes===0?[]:[{id:"holderxxxxxx",operation:"run",jobs:1,cpu:1,reservedMegabytes:row.heldMegabytes,admittedAtMs:now-fixture.grantAgeSeconds*1000,observedMegabytes:row.heldMegabytes,priority:"interactive",pid:1,startMs:1,bootAtMs:0}];
 const host:HostSampleV1=withUnmanagedHostV1({version:1,atMs:now,platform:"darwin",cores:10,totalMegabytes:fixture.totalMegabytes,availableMegabytes:row.availableMegabytes,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:0,openFiles:1000,openFilesMaximum:245760,attachedImages:null},ledger);
 const queue:HostWaiterV1[]=fixture.waiters.map((entry,at)=>({request:{id:entry.id,operation:entry.operation,priority:entry.priority as "batch"|"interactive",minimumJobs:1,preferredJobs:1,fixedMegabytes:entry.megabytes,perJobMegabytes:0,cpuPerJob:1},arrivedAtMs:now-entry.waitedSeconds*1000,pid:at+1,startMs:1}));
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

test("a resident stdio service is charged what it measurably holds once idle, a user-facing service keeps its whole reservation while it is busy, and a command keeps the build floor",async()=>{
 const {chargedHostMegabytesV1}=await import("../../📏️decision/🟦️.ts"),{pinnedBuildPolicyV1}=await import("../📌️policy/🟦️.ts"),{readHostCapacityPolicyV1}=await import("../../📏️decision/🟦️.ts");
 const policy=readHostCapacityPolicyV1(pinnedBuildPolicyV1.hostCapacity),at=1_000_000_000,grant=(operation:string,observed:number,lowAge:number|undefined)=>({operation,reservedMegabytes:320,observedMegabytes:observed,admittedAtMs:at-3_600_000,retainReservation:true,...lowAge===undefined?{}:{lowSinceMs:at-lowAge,childlessSinceMs:at-lowAge}});
 expect(chargedHostMegabytesV1(policy,grant("interactive-service",36,1_800_000) as never,at)).toBe(72);
 expect(chargedHostMegabytesV1(policy,grant("interactive-service",36,undefined) as never,at)).toBe(320);
 expect(chargedHostMegabytesV1(policy,grant("interactive-service",200,1_800_000) as never,at)).toBe(320);
 expect(chargedHostMegabytesV1(policy,grant("command",36,1_800_000) as never,at)).toBeGreaterThan(72);
});
