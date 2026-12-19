/** 🌱 Contract: the growth of the only running grant is admitted on an idle 16 GB host (the light lane is lent), while a second running grant keeps it waiting; the vectors are shared with the Rust evaluator.
 * @see ./🧫️fixtures/growth.json
 * @see ./🦀️growth.rs
 * @see ../../📏️decision/🟦️.ts (`lendHostLaneV1`) */
import {expect,test} from "bun:test";
import {evaluateHostCapacityV1,hostGrowthLabelV1,readHostCapacityPolicyV1,withUnmanagedHostV1,type HostGrantV1,type HostSampleV1,type HostWaiterV1} from "../../🟦️.ts";
import {fullLaneHostPolicyV1} from "../📌️policy/🟦️.ts";
import shipped from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json";
import fixture from "./🧫️fixtures/growth.json";

const now=1000000000,policy=readHostCapacityPolicyV1(fullLaneHostPolicyV1 as never);
const grant=(id:string,megabytes:number,observed=megabytes):HostGrantV1=>({id,operation:"command",jobs:1,cpu:1,reservedMegabytes:megabytes,admittedAtMs:now-5000,observedMegabytes:observed,priority:"batch",pid:1,startMs:1,bootAtMs:0}) as unknown as HostGrantV1;

test("a growth of the only running grant borrows the idle lane and a second running grant keeps it waiting",()=>{
 fixture.cases.forEach(row=>{
  const ledger=[grant("parentxxxxxxxx",fixture.parentMegabytes,fixture.parentObservedMegabytes),...row.others.map((other,at)=>grant(`other${at}xxxxxxx`,other.reservedMegabytes))];
  const host:HostSampleV1=withUnmanagedHostV1({version:1,atMs:now,platform:"darwin",cores:10,totalMegabytes:fixture.totalMegabytes,availableMegabytes:fixture.availableMegabytes,compressedMegabytes:fixture.compressedMegabytes,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:0,openFiles:1000,openFilesMaximum:245760,attachedImages:null} as HostSampleV1,ledger);
  const queue:HostWaiterV1[]=[{request:{id:"growthxxxxxxxx",operation:"command",priority:"batch" as const,minimumJobs:1,preferredJobs:1,fixedMegabytes:fixture.growthMegabytes,perJobMegabytes:0,cpuPerJob:1,label:hostGrowthLabelV1("parentxxxxxxxx")},arrivedAtMs:now-1000,pid:2,startMs:1}];
  const decision=evaluateHostCapacityV1(policy,host,ledger,queue,now).decisions.find(row=>row.id==="growthxxxxxxxx")!;
  expect([decision.verdict,decision.reason],row.name).toEqual([row.verdict,row.reason]);
 });
});
