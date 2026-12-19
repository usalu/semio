import {evaluateHostCapacityV1,readHostCapacityPolicyV1} from "../../🟦️.ts";
import decisionFixture from "../🧫️fixtures/🔣️.json";
const policy=readHostCapacityPolicyV1(decisionFixture.policy);
console.log(JSON.stringify(decisionFixture.policy.memory),JSON.stringify(decisionFixture.policy.wait).slice(0,300));
const now=Date.now();
const host={version:1,atMs:now,platform:"darwin",cores:10,totalMegabytes:32768,availableMegabytes:20000,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:8000,openFilesMaximum:245760,attachedImages:null} as never;
const req=(id:string)=>({id,operation:"run",priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:8000,perJobMegabytes:0,cpuPerJob:1});
for(const obs of [100,8000]){
const g={id:"a",operation:"run",jobs:1,cpu:1,reservedMegabytes:8000,admittedAtMs:now-100,observedMegabytes:obs,pid:process.pid,startMs:1,bootAtMs:0} as never;
const e=evaluateHostCapacityV1(policy,host,[g],[{request:req("b"),arrivedAtMs:now-50,pid:2,startMs:1}] as never,now);
console.log(obs,JSON.stringify(e.decisions),e.headroomMegabytes,e.unrealizedMegabytes);}
