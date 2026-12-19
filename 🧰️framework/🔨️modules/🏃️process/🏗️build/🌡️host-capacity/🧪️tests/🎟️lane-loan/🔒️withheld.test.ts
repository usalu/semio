/** 🔒 Contract: while a lane borrower runs, the lane it borrowed is not withheld from the other requests a second time: a quiet request that fits beside it is admitted with the whole headroom above the floor; the vector is shared with the Rust evaluator.
 * @see ./🧫️fixtures/withheld.json
 * @see ./🦀️.rs
 * @see ../../📏️decision/🟦️.ts (`hostLightLaneV1`) */
import {expect,test} from "bun:test";
import {evaluateHostCapacityV1,readHostCapacityPolicyV1,withUnmanagedHostV1,type HostGrantV1,type HostSampleV1,type HostWaiterV1} from "../../🟦️.ts";
import shipped from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json";
import fixture from "./🧫️fixtures/withheld.json";

const now=1000000000,policy=readHostCapacityPolicyV1(shipped.hostCapacity as never);

test("a running lane borrower does not take the lane out of the main loop a second time",()=>{
 const borrower={id:"borrowerxxxxxx",operation:"command",jobs:1,cpu:1,reservedMegabytes:fixture.borrowerMegabytes,admittedAtMs:now-5000,observedMegabytes:fixture.borrowerMegabytes,priority:"batch",pid:1,startMs:1,bootAtMs:0,admission:{reason:"lane-loan",rule:"room",availableMegabytes:0,spareMegabytes:0,ahead:0}} as unknown as HostGrantV1;
 const host:HostSampleV1=withUnmanagedHostV1({version:1,atMs:now,platform:"darwin",cores:10,totalMegabytes:fixture.totalMegabytes,availableMegabytes:fixture.availableMegabytes,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:0,openFiles:1000,openFilesMaximum:245760,attachedImages:null} as HostSampleV1,[borrower]);
 const queue:HostWaiterV1[]=[{request:{id:"quietxxxxxxxxxx",operation:"run",priority:"batch" as const,minimumJobs:1,preferredJobs:1,fixedMegabytes:fixture.waiterMegabytes,perJobMegabytes:0,cpuPerJob:1,quiet:true},arrivedAtMs:now-1000,pid:2,startMs:1}];
 const evaluation=evaluateHostCapacityV1(policy,host,[borrower],queue,now),decision=evaluation.decisions[0]!;
 expect([decision.verdict,decision.reason]).toEqual([fixture.expect.verdict,fixture.expect.reason]);
 expect(evaluation.headroomMegabytes).toBe(fixture.expect.headroomMegabytes);
 expect(evaluation.laneMegabytes??0).toBe(fixture.expect.laneWithheldMegabytes);
});
