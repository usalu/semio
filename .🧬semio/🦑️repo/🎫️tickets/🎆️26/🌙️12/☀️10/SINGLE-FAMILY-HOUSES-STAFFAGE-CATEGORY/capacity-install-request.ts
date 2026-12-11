import {requireHostCapacityV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts";
const request={id:"abcdefgh12",operation:"command",priority:"interactive",minimumJobs:1,preferredJobs:1,fixedMegabytes:2048,perJobMegabytes:0,cpuPerJob:1,install:true};
try{requireHostCapacityV1("Request",request);console.log("ok");}catch(e){console.log("FAIL",String(e).slice(0,300));process.exitCode=1;}
