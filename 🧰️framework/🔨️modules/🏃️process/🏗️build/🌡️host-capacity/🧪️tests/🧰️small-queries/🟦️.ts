/** 🧰️ Contract: a small fixed request (a tool query, a formatter run, one test file) is admitted by the light lane of the shipped policy at once, at its least need, beside a running build and a queued build, whatever the head of the line and the 20 percent floor do to the heavy requests. The Rust gate (`pick` in `🎫️gate/🚪️selection/policy.rs`) accepts exactly these decisions; it once left them in "Waiting for full reservation".
 * @see ./🧫️fixtures/🔣️.json
 * @see ../../🎫️gate/🚪️selection/🧪️tests/🦀️.rs
 * @see ../🛤️light-lane/🟦️.ts */
import {expect,test} from "bun:test";
import {evaluateHostCapacityV1,readHostCapacityPolicyV1,withUnmanagedHostV1,type HostGrantV1,type HostSampleV1,type HostWaiterV1} from "../../🟦️.ts";
import shipped from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json";
import fixture from "./🧫️fixtures/🔣️.json";

const policy=readHostCapacityPolicyV1(shipped.hostCapacity);
const ledger=fixture.grants as unknown as HostGrantV1[];
const host:HostSampleV1=withUnmanagedHostV1({version:1,atMs:fixture.nowMs,platform:"darwin",cores:10,totalMegabytes:fixture.totalMegabytes,availableMegabytes:fixture.availableMegabytes,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:100,openFilesMaximum:250000,attachedImages:null},ledger);

for(const row of fixture.cases)test(row.name,()=>{
 const own:HostWaiterV1={request:{id:"pending-1234",operation:row.operation,priority:row.priority as "batch"|"interactive",minimumJobs:1,preferredJobs:1,fixedMegabytes:row.fixedMegabytes,perJobMegabytes:0,cpuPerJob:1,...("minimumMegabytes" in row?{minimumMegabytes:row.minimumMegabytes}:{})},arrivedAtMs:fixture.nowMs,pid:process.pid,startMs:1};
 const decision=evaluateHostCapacityV1(policy,host,ledger,[fixture.queued as unknown as HostWaiterV1,own],fixture.nowMs).decisions.find(entry=>entry.id==="pending-1234");
 expect(decision).toMatchObject({verdict:"admit",reason:"light-lane",reservedMegabytes:row.memory,jobs:1});
});

test("the same host leaves a heavy request of the same moment waiting, so the lane is what admits the small ones",()=>{
 const heavy:HostWaiterV1={request:{id:"pending-1234",operation:"command",priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:2048,perJobMegabytes:0,cpuPerJob:1,minimumMegabytes:1536},arrivedAtMs:fixture.nowMs,pid:process.pid,startMs:1};
 const decision=evaluateHostCapacityV1(policy,host,ledger,[fixture.queued as unknown as HostWaiterV1,heavy],fixture.nowMs).decisions.find(entry=>entry.id==="pending-1234");
 expect(decision?.reason).not.toBe("light-lane");
});
