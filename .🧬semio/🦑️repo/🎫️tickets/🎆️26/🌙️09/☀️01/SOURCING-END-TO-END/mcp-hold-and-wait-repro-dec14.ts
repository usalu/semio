import {evaluateHostCapacityV1,readHostCapacityPolicyV1,withUnmanagedHostV1,type HostGrantV1,type HostWaiterV1} from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts";
import shipped from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json";
const policy=readHostCapacityPolicyV1((shipped as any).hostCapacity),now=1_000_000_000;
for(const loan of [false,true]){
 const ledger:HostGrantV1[]=[{id:"3LgudhliF7Pjvea8Xjjsvw",operation:"command",jobs:1,cpu:1,reservedMegabytes:2048,admittedAtMs:now-3217000,observedMegabytes:212,pid:91164,startMs:1,bootAtMs:0,...loan?{admission:{reason:"lane-loan",rule:"lane-loan" as const,availableMegabytes:0,spareMegabytes:0,ahead:0}}:{}} as HostGrantV1];
 const host=withUnmanagedHostV1({version:1,atMs:now,platform:"darwin",cores:10,totalMegabytes:16384,availableMegabytes:7062,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:0,openFiles:1000,openFilesMaximum:245760,attachedImages:0},ledger);
 const queue:HostWaiterV1[]=[
  {request:{id:"PUNscAAbBslGiaIp1uj_aw",operation:"interactive-service",priority:"interactive",minimumJobs:1,preferredJobs:1,fixedMegabytes:320,perJobMegabytes:0,cpuPerJob:1},arrivedAtMs:now-3251000,pid:91164,startMs:1},
  {request:{id:"biksXxxxxxxxxxxxxxxxxx",operation:"command",priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:3978,minimumMegabytes:768,perJobMegabytes:0,cpuPerJob:1},arrivedAtMs:now-3000000,pid:5,startMs:1}];
 console.log("loan",loan,JSON.stringify(evaluateHostCapacityV1(policy,host,ledger,queue,now).decisions));
}
