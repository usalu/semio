import {readFileSync} from "node:fs";
import {pathToFileURL} from "node:url";
import {resolve} from "node:path";
import assert from "node:assert/strict";
const base="🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/",fixture=JSON.parse(readFileSync(base+"🧪️tests/🛠️install-priority/🧫️fixtures/🔣️.json","utf8")),document=JSON.parse(readFileSync(new URL("./🗑️generated/install-policy.json",import.meta.url),"utf8"));
const {evaluateHostCapacityV1,readHostCapacityPolicyV1,withUnmanagedHostV1}=await import(pathToFileURL(resolve(base+"📏️decision/🟦️.ts")).href),policy=readHostCapacityPolicyV1(document.hostCapacity),now=1000000000;
for(const row of fixture.cases){
 const ledger=row.grants.map((grant,at)=>({id:`grant${at}xxxxxxxx`,operation:"command",jobs:1,cpu:1,reservedMegabytes:grant.reservedMegabytes,admittedAtMs:now-fixture.grantAgeSeconds*1000,observedMegabytes:null,...grant.footprintUnknown?{footprintUnknown:true}:{},priority:"batch",pid:1,startMs:1,bootAtMs:0}));
 const host=withUnmanagedHostV1({version:1,atMs:now,platform:"darwin",cores:10,totalMegabytes:fixture.totalMegabytes,availableMegabytes:row.availableMegabytes,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:0,openFiles:1000,openFilesMaximum:245760,attachedImages:null},ledger);
 const queue=row.waiters.map((entry,at)=>({request:{id:entry.id,operation:"command",priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:entry.megabytes,perJobMegabytes:0,cpuPerJob:1,...entry.install?{install:true}:{}},arrivedAtMs:now-entry.waitedSeconds*1000,pid:at+1,startMs:1}));
 const actual=evaluateHostCapacityV1(policy,host,ledger,queue,now).decisions.filter(x=>x.verdict==="admit").map(x=>x.id).sort();
 assert.deepEqual(actual,[...row.admitted].sort(),row.name);
}
console.log("TypeScript install admission agrees with shared fixture on "+fixture.cases.length+" cases");
