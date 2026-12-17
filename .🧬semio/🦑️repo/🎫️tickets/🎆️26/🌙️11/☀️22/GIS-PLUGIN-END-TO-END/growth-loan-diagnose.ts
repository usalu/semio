import * as d from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts";
import fixture from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/⛓️growth-loan/🧫️fixtures/🔣️.json";
import {pinnedBuildPolicyV1 as pinned} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/📌️policy/🟦️.ts";
const policy=d.readHostCapacityPolicyV1(pinned.hostCapacity),now=fixture.nowMs;
for(const row of fixture.cases){
 const ledger:any[]=[{id:"parent",operation:"cargo",jobs:1,cpu:1,reservedMegabytes:row.parent.reserved,observedMegabytes:row.parent.observed,admittedAtMs:now-1900000,priority:"interactive",pid:10,bootAtMs:0,...row.parent.lowSeconds===null?{}:{lowSinceMs:now-row.parent.lowSeconds*1000},startMs:1},...row.holders.map((h,i)=>({id:`holder${i}xxxx`,operation:"cargo",jobs:1,cpu:1,reservedMegabytes:h.reserved,observedMegabytes:h.observed,unitPeakMegabytes:h.unitPeak,admittedAtMs:now-1900000,pid:20+i,bootAtMs:0,...h.lowSeconds===null?{}:{lowSinceMs:now-h.lowSeconds*1000}}))];
 const waiters:any[]=[{pid:99,arrivedAtMs:now-row.waitedSeconds*1000,request:{id:"growthxx",operation:"cargo",priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:row.growthMegabytes??fixture.growthMegabytes,perJobMegabytes:0,cpuPerJob:1,...row.growth?{label:d.hostGrowthLabelV1("parent")}:{}} ,startMs:1}];
 const host=d.withUnmanagedHostV1({version:1,atMs:now,platform:"darwin",cores:10,totalMegabytes:fixture.totalMegabytes,availableMegabytes:fixture.availableMegabytes,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:0,openFilesMaximum:1,attachedImages:0} as any,ledger);
 const loan=d.lendIdleToStalledGrowthV1(policy,ledger,waiters,now),plain=d.evaluateHostCapacityV1(policy,host,ledger,waiters,now),again=loan&&d.evaluateHostCapacityV1(policy,host,loan,waiters,now);
 console.log(JSON.stringify({name:row.name,expected:row.expected.verdict,plain:plain.decisions[0],headroom:plain.headroomMegabytes,loan:again?.decisions[0],loanHeadroom:again?.headroomMegabytes,charge:ledger.map(g=>d.committedHostMegabytesV1(policy,g,now))}));
}
