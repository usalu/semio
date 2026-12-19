/** 💤️ Contract: a grant that sat idle (far below its reservation for longer than `memory.idle.afterMilliseconds`) books no cores, so idle holders (a placeholder server, a finished run's executor) never starve a `repo cargo` of jobs; busy holders still do. The answer is hand-computed in the fixture and equals the Rust evaluator.
 * @see ./🔣️.json
 * @see ./🦀️.rs
 * @see ../../📏️decision/🟦️.ts (`decideHostCapacityV1`) */
import {expect,test} from "bun:test";
import {evaluateHostCapacityV1,readHostCapacityPolicyV1,withUnmanagedHostV1,type HostGrantV1,type HostSampleV1,type HostWaiterV1} from "../../🟦️.ts";
import {pinnedBuildPolicyV1 as buildPolicy} from "../📌️policy/🟦️.ts";
import fixture from "./🔣️.json";

const now=1_000_000_000,shipped=(buildPolicy as unknown as {hostCapacity:{load:object}}).hostCapacity,policy=readHostCapacityPolicyV1({...shipped,load:{...shipped.load,perCoreCeiling:fixture.perCoreCeiling}} as never);

test.each(fixture.cases)("$name",row=>{
 const ledger:HostGrantV1[]=Array.from({length:fixture.holders},(_,at)=>({id:`holder${at}xxxxxxx`,operation:"command",jobs:fixture.holderCpu,cpu:fixture.holderCpu,reservedMegabytes:fixture.holderReservedMegabytes,admittedAtMs:now-fixture.idleAgeMilliseconds,observedMegabytes:row.observedMegabytes,lowSinceMs:row.observedMegabytes===0?now-fixture.idleAgeMilliseconds:undefined,priority:"batch",pid:at+10,startMs:1,bootAtMs:0}) as HostGrantV1);
 const host:HostSampleV1=withUnmanagedHostV1({version:1,atMs:now,platform:"darwin",cores:fixture.cores,totalMegabytes:fixture.totalMegabytes,availableMegabytes:fixture.availableMegabytes,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:fixture.busyCores,openFiles:1000,openFilesMaximum:245760,attachedImages:null},ledger);
 const waiter:HostWaiterV1={request:fixture.request as HostWaiterV1["request"],arrivedAtMs:now-1000,pid:1,startMs:1};
 const decision=evaluateHostCapacityV1(policy,host,ledger,[waiter],now).decisions.find(row=>row.id===fixture.request.id)!;
 expect(decision.verdict).toBe("admit");
 expect(decision.jobs).toBe(row.expectedJobs);
});
