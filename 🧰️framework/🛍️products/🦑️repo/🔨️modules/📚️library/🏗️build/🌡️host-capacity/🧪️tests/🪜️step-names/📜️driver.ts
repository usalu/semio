import {join} from "node:path";
import {runCapacityCommandV1} from "../../⌨️command/🟦️.ts";
import {createFileSchedulerStoreV1} from "../../../🗓️scheduler/💾️store/🟦️.ts";
import {SCHEDULER_POLICY_V1} from "../../../🗓️scheduler/🟦️.ts";
import {readHostCapacityPolicyV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🌡️host-capacity/🟦️.ts";
import buildPolicy from "../../../🔣️policy.json" with {type:"json"};

const directory=process.argv[2]!;
const policy=readHostCapacityPolicyV1({...buildPolicy.hostCapacity,wait:{...buildPolicy.hostCapacity.wait,pollMilliseconds:10,progressMilliseconds:60000,sampleMaximumAgeMilliseconds:0}});
const sample=async()=>({host:{version:1,atMs:Date.now(),platform:process.platform,cores:10,totalMegabytes:32768,availableMegabytes:20000,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:8000,openFilesMaximum:245760,attachedImages:null},swappedOutMegabytes:0});
const store=createFileSchedulerStoreV1(join(directory,"scheduler"),{...SCHEDULER_POLICY_V1,pollMs:5},{host:()=>({budgetMegabytes:10000})});
process.exitCode=await runCapacityCommandV1(["run","--memory=100","--","sh","-c","exit 0"],{environment:process.env,cwd:directory,write:(line:string)=>process.stderr.write(line+"\n"),directory,policy,sample,waitForDisk:async()=>{},store} as never);
