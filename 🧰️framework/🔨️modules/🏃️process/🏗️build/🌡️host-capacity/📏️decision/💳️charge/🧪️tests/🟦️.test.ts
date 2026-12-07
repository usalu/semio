import {expect,test} from "bun:test";
import {committedHostMegabytesV1,decideHostCapacityV1,idleHostGrantReportV1,readHostCapacityPolicyV1,type HostGrantV1,type HostSampleV1} from "../../🟦️.ts";
import build from "../../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json" with {type:"json"};
import cases from "./fixed-scope.json" with {type:"json"};

const policy=readHostCapacityPolicyV1(build.hostCapacity);
test("fixed rebuild scope remains fully charged while ramping, low and above booking",()=>{
 const host:HostSampleV1={version:1,atMs:10000,platform:"darwin",cores:8,totalMegabytes:16384,availableMegabytes:14000,
  pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:0,openFilesMaximum:1,attachedImages:0};
 for(const row of cases){
  const grant:HostGrantV1={id:"scope-1234",operation:"command",priority:"interactive",jobs:1,cpu:1,retainReservation:true,
   rebuildScope:"scope-1234",rebuildScopeMode:"fixed-retained",reservedMegabytes:768,admittedAtMs:10000,pid:1,startMs:1,bootAtMs:1,
   lowSinceMs:10000,observedMegabytes:row.observedMiB};
  const at=grant.admittedAtMs+row.ageMs;
  expect(committedHostMegabytesV1(policy,grant,at),row.case).toBe(row.committedMiB);
  expect(decideHostCapacityV1(policy,{...host,atMs:at},[grant],[],at).unrealizedMegabytes,row.case).toBe(row.unrealizedMiB);
  expect(idleHostGrantReportV1(policy,grant,at)).toBeUndefined();
 }
});
