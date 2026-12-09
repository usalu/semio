import{writeFileSync,readFileSync}from"node:fs";
import{evaluateHostCapacityV1,readHostCapacityPolicyV1,withUnmanagedHostV1}from"/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🟦️.ts";
import{pinnedBuildPolicyV1}from"/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/📌️policy/🟦️.ts";
const file="/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🛤️light-lane/🧫️fixtures/🔣️.json",fixture=JSON.parse(readFileSync(file,"utf8")),now=1000000000,base=(pinnedBuildPolicyV1 as any).hostCapacity;
for(const row of fixture.cases){
 const policy=readHostCapacityPolicyV1(row.lane?{...base,lightLane:fixture.lane}:base);
 const ledger=row.grants.map((g:any,at:number)=>({id:"grant"+at+"xxxxxxxx",operation:"command",jobs:1,cpu:1,reservedMegabytes:g.reservedMegabytes,admittedAtMs:now-fixture.grantAgeSeconds*1000,observedMegabytes:g.reservedMegabytes,pid:1,startMs:1,bootAtMs:0,...(g.nested?{nestedIn:"grant0xxxxxxxx"}:{})}));
 const host=withUnmanagedHostV1({version:1,atMs:now,platform:"darwin",cores:10,totalMegabytes:fixture.totalMegabytes,availableMegabytes:row.availableMegabytes,pressure:row.pressure,swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:0,openFiles:1000,openFilesMaximum:245760,attachedImages:0} as any,ledger as any);
 const queue=row.waiters.map((e:any,at:number)=>({request:{id:e.id,operation:"command",priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:e.megabytes,perJobMegabytes:0,cpuPerJob:1,...(e.elastic?{elastic:true}:{})},arrivedAtMs:now-e.waitedSeconds*1000,pid:at+1,startMs:1}));
 row.admitted=evaluateHostCapacityV1(policy,host,ledger as any,queue as any,now).decisions.filter((d:any)=>d.verdict==="admit").map((d:any)=>d.id).sort();
 console.log(row.name,JSON.stringify(row.admitted));
}
writeFileSync(file,JSON.stringify(fixture,null,1)+"\n");
