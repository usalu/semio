import {evaluateHostCapacityV1,readHostCapacityPolicyV1,withUnmanagedHostV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts";
import {readFileSync} from "node:fs";
const policy=readHostCapacityPolicyV1(JSON.parse(readFileSync("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json","utf8")).hostCapacity),now=1000000000;
const host=withUnmanagedHostV1({version:1,atMs:now,platform:"darwin",cores:10,totalMegabytes:32768,availableMegabytes:14000,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:0,openFiles:1000,openFilesMaximum:245760,attachedImages:0},[]);
const req=(id:string,age:number,install:boolean)=>({request:{id,operation:"command",priority:"batch" as const,minimumJobs:1,preferredJobs:1,fixedMegabytes:7000,perJobMegabytes:0,cpuPerJob:1,...install?{install:true}:{}},arrivedAtMs:now-age,pid:install?2:1,startMs:1});
const result=evaluateHostCapacityV1(policy,host,[],[req("foreground",600000,false),req("install",1000,true)],now);
const foregroundAlone=evaluateHostCapacityV1(policy,host,[],[req("foreground",600000,false)],now);
console.log(JSON.stringify({alone:foregroundAlone.decisions.map(row=>({id:row.id,verdict:row.verdict,reason:row.reason})),together:result.decisions.map(row=>({id:row.id,verdict:row.verdict,reason:row.reason}))}));
