/** 🚦️ Reproduce admission when the oldest session has reached its share. */
import {join} from "node:path";
import {pathToFileURL} from "node:url";
import {readFileSync} from "node:fs";
const moduleRoot=join(process.cwd(),"🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity");
const {evaluateHostCapacityV1,readHostCapacityPolicyV1}=await import(pathToFileURL(join(moduleRoot,"🟦️.ts")));
const fixture=JSON.parse(readFileSync(join(moduleRoot,"🧪️tests/🧫️fixtures/🔣️.json")));
const snapshot=JSON.parse(readFileSync(process.argv[2]));
const policy=readHostCapacityPolicyV1({...fixture.policy,wait:{...fixture.policy.wait,headOfLineMilliseconds:10000},memory:{...fixture.policy.memory,sessionCapBasisPoints:4000}});
const at=1000000;
const make=(id,session,mb,time)=>({request:{id,operation:"command",priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:mb,perJobMegabytes:0,cpuPerJob:1},arrivedAtMs:time,pid:4,session});
const ledger=[{id:"held",operation:"command",jobs:1,cpu:1,reservedMegabytes:4000,admittedAtMs:at-3600000,observedMegabytes:4000,pid:2,bootAtMs:0,session:"busy"}];
const host={...snapshot.host,atMs:at,cores:10,totalMegabytes:16384,availableMegabytes:7800,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:0,attachedImages:0};
const waiters=[make("older","busy",5000,at-50000),make("smaller","free",2000,at-1000)];
console.log(JSON.stringify({waiters,decisions:evaluateHostCapacityV1(policy,host,ledger,waiters,at).decisions}));
