/** 🎰️ Contract: a host admits at most as many concurrent runs as its memory carries (`slotMegabytes` of the run operations, never a host list), and a run whose full booking misses the free memory starts at its measured least instead of waiting; slots, booking and minimum equal an independent Python model.
 * @see ./🐍️.py
 * @see ./🧫️fixtures.json */
import {expect,test} from "bun:test";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {evaluateHostCapacityV1,hostRunSlotsV1,readHostCapacityPolicyV1,sizeHostRequestV1,type HostGrantV1,type HostSampleV1,type HostWaiterV1} from "../../🟦️.ts";
import buildPolicyFull from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json" with {type:"json"};
const {lightLane:_lane,...laneless}=buildPolicyFull.hostCapacity,buildPolicy={...buildPolicyFull,hostCapacity:laneless};
import fixture from "./🧫️fixtures.json";

const python=testPythonV1()??Bun.which("python3")??"python3",oracle=fileURLToPath(new URL("./🐍️.py",import.meta.url));
const expected=(()=>{const done=Bun.spawnSync([python,"-I",oracle]);if(done.exitCode!==0)throw Error(new TextDecoder().decode(done.stderr));return JSON.parse(new TextDecoder().decode(done.stdout)) as {slots:number[];need:number;minimum:number|null};})();
const policy=readHostCapacityPolicyV1((buildPolicy as unknown as {hostCapacity:unknown}).hostCapacity),host=(over:Partial<HostSampleV1>={}):HostSampleV1=>({...fixture.host,...over} as never);

test("the slots of a run follow the host memory and equal the oracle",()=>{
 fixture.totals.forEach((total,index)=>expect(hostRunSlotsV1(policy,{totalMegabytes:total},"run"),String(total)).toBe(expected.slots[index]));
 expect(hostRunSlotsV1(policy,{totalMegabytes:16384},"run"),"m08: 16 GB host, floor 4096, 6144 MB slots").toBe(2);
 expect(hostRunSlotsV1(policy,{totalMegabytes:16384},"command"),"an operation without a slot size is never capped").toBeUndefined();
});

test("a run is booked at its full size and carries the measured least as its reduced start",()=>{
 const request=sizeHostRequestV1(policy,{id:"sized-run-1",operation:"run",host:{totalMegabytes:16384}})!;
 expect(request.fixedMegabytes+request.perJobMegabytes).toBe(expected.need);
 expect(request.minimumMegabytes??null).toBe(expected.minimum);
});

test("a run that misses the free memory by a few hundred megabytes starts at its least instead of waiting",()=>{
 const request=sizeHostRequestV1(policy,{id:"sized-run-1",operation:"run",host:{totalMegabytes:16384}})!,waiter:HostWaiterV1={request,arrivedAtMs:1000000-120000,pid:1} as never;
 const roomy=evaluateHostCapacityV1(policy,host(),[],[waiter],1000000).decisions[0]!;
 expect(roomy.verdict).toBe("admit");expect(roomy.reservedMegabytes).toBe(expected.need);
 const tight=evaluateHostCapacityV1(policy,host({availableMegabytes:fixture.tight.availableMegabytes}),[],[waiter],1000000).decisions[0]!;
 expect(tight.verdict,JSON.stringify(tight)).toBe("admit");expect(tight.reservedMegabytes).toBeLessThan(expected.need);expect(tight.reservedMegabytes).toBeGreaterThanOrEqual(expected.minimum!);
});

test("only as many runs as the slots admitted at once, the rest wait with the reason run-slots, and the first of an empty class is always served",()=>{
 const small=(at:number):HostWaiterV1=>({request:{id:`run-slot-${at}xxxx`,operation:"run",priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:256,perJobMegabytes:0,cpuPerJob:1},arrivedAtMs:1000000-1000+at,pid:1} as never);
 const waiters=Array.from({length:fixture.waiting},(_,at)=>small(at)),slots=expected.slots[1]!;
 const decisions=evaluateHostCapacityV1(policy,host(),[],waiters,1000000).decisions;
 expect(decisions.filter(row=>row.verdict==="admit").length).toBe(slots);
 expect(decisions.filter(row=>row.verdict==="wait").map(row=>row.reason)).toEqual(Array(fixture.waiting-slots).fill("run-slots"));
 const held:HostGrantV1[]=Array.from({length:slots},(_,at)=>({id:`held-run-${at}xxxx`,operation:"run",jobs:1,cpu:1,reservedMegabytes:256,admittedAtMs:0,observedMegabytes:256,priority:"interactive",pid:1,bootAtMs:0}) as never);
 expect(evaluateHostCapacityV1(policy,host(),held,[small(9)],1000000).decisions[0]!.reason,"slots held by granted runs count too").toBe("run-slots");
 expect(evaluateHostCapacityV1(policy,host({totalMegabytes:8192,availableMegabytes:6000}),[],[small(1)],1000000).decisions[0]!.verdict,"a host that carries less than one slot still serves one run").toBe("admit");
});

test("m08: a 16 GB host never admits a third build tree, nor a second one while the first shows a footprint that leaves no room for a slot",()=>{
 const small=(at:number):HostWaiterV1=>({request:{id:`m08-run-${at}xxxxx`,operation:"run",priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:256,perJobMegabytes:0,cpuPerJob:1},arrivedAtMs:1000000-1000+at,pid:1} as never);
 const tree=(at:number,observed:number):HostGrantV1=>({id:`m08-held-${at}xxxxx`,operation:"run",jobs:1,cpu:1,reservedMegabytes:1920,admittedAtMs:0,observedMegabytes:observed,priority:"interactive",pid:1,bootAtMs:0}) as never;
 const verdict=(held:HostGrantV1[])=>evaluateHostCapacityV1(policy,host({totalMegabytes:16384,availableMegabytes:14000}),held,[small(1)],1000000).decisions[0]!;
 expect(verdict([]).verdict).toBe("admit");
 expect(verdict([tree(1,3700)]).verdict,"one tree of the observed 3.7 GB leaves room for a second slot").toBe("admit");
 expect(verdict([tree(1,3700),tree(2,3700)]),"two trees fill the 2 slots").toMatchObject({verdict:"wait",reason:"run-slots"});
 expect(verdict([tree(1,9000)]),"one tree that grew to 9 GB leaves less than a slot of the 12288 MB above the floor").toMatchObject({verdict:"wait",reason:"run-slots"});
});
