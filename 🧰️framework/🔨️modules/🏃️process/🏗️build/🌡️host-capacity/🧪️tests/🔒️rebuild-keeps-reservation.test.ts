import {expect,test} from "bun:test";
import {evaluateHostCapacityV1,hostRebuildKeepsReservationV1,readHostCapacityPolicyV1,type HostGrantV1,type HostRequestV1,type HostSampleV1} from "../🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json";

const policy=readHostCapacityPolicyV1({...fixture.policy,memory:{...fixture.policy.memory,rampMilliseconds:60000}});
const host:HostSampleV1={version:1,atMs:9000000,platform:"darwin",cores:10,totalMegabytes:16384,availableMegabytes:3500,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:8000,openFilesMaximum:245760,attachedImages:null};
const held:HostGrantV1={id:"runheldaa01",operation:"run",jobs:6,cpu:6,reservedMegabytes:6433,admittedAtMs:1000,observedMegabytes:4028,priority:"batch",pid:5,startMs:1,bootAtMs:1,arrivedAtMs:1000,rebuildScope:"scope-current"};
const install:HostGrantV1={id:"installaaa01",operation:"run",jobs:4,cpu:4,reservedMegabytes:2223,admittedAtMs:8000000,observedMegabytes:2019,priority:"interactive",pid:6,startMs:1,bootAtMs:1};
const quote=(megabytes:number):HostRequestV1=>({id:held.id,operation:"run",priority:"batch",minimumJobs:6,preferredJobs:6,fixedMegabytes:megabytes,perJobMegabytes:0,cpuPerJob:1});
const decide=(megabytes:number)=>evaluateHostCapacityV1(policy,host,[held,install],[{request:quote(megabytes),arrivedAtMs:8999000,pid:5,startMs:1,upgrade:true,rebuild:held.rebuildScope}],9000000).decisions[0]!;

test("Law: a rebuild of a run that asks for what its grant row still books is admitted unchanged although the free memory is short",()=>{
 expect(hostRebuildKeepsReservationV1({rebuild:"scope-current"},held,6,6433)).toBe(true);
 expect(hostRebuildKeepsReservationV1({rebuild:"scope-current"},held,6,6434)).toBe(false);
 expect(hostRebuildKeepsReservationV1({rebuild:"scope-current"},held,5,6433)).toBe(false);
 expect(hostRebuildKeepsReservationV1({},held,6,6433)).toBe(false);
 expect(hostRebuildKeepsReservationV1({rebuild:"scope-current"},undefined,6,6433)).toBe(false);
 const kept=decide(6433);
 expect([kept.verdict,kept.reservedMegabytes]).toEqual(["admit",6433]);
 expect(decide(6433+4096).verdict,"more than the booking still waits in the fair queue for the memory").toBe("wait");
});
