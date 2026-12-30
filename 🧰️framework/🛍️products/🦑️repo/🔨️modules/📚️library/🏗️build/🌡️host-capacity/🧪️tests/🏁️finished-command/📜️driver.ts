import {createServer} from "node:net";
import {join} from "node:path";
import {runCapacityCommandV1} from "../../⌨️command/🟦️.ts";
import {createCapacitySettleV1} from "../../⌨️command/🏁️settle/🟦️.ts";
import {createFileSchedulerStoreV1} from "../../../🗓️scheduler/💾️store/🟦️.ts";
import {SCHEDULER_POLICY_V1} from "../../../🗓️scheduler/🟦️.ts";
import {readHostCapacityPolicyV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🌡️host-capacity/🟦️.ts";
import buildPolicy from "../../../🔣️policy.json" with {type:"json"};

const [directory,given,script]=process.argv.slice(2) as [string,string,string];
const scenario=JSON.parse(given) as {limits:Record<string,number>;leftover?:"timer"|"socket"|"promise";recordingTakes?:number};
const policy=readHostCapacityPolicyV1({...buildPolicy.hostCapacity,wait:{...buildPolicy.hostCapacity.wait,pollMilliseconds:10,progressMilliseconds:20,sampleMaximumAgeMilliseconds:0}});
const sample=async()=>({host:{version:1,atMs:Date.now(),platform:process.platform,cores:10,totalMegabytes:32768,availableMegabytes:20000,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:8000,openFilesMaximum:245760,attachedImages:null},swappedOutMegabytes:0});
const inner=scenario.recordingTakes===undefined?undefined:createFileSchedulerStoreV1(join(directory,"scheduler"),{...SCHEDULER_POLICY_V1,pollMs:5},{host:()=>({budgetMegabytes:10000})});
const store=inner===undefined?undefined:{...inner,transact:async(...call:Parameters<typeof inner.transact>)=>{
 if(call[2]==="complete")await new Promise<void>(done=>{if(scenario.recordingTakes!>=0)setTimeout(done,scenario.recordingTakes);});
 return inner.transact(...call);
}};
process.exitCode=await runCapacityCommandV1(["run","--memory=100","--","sh","-c",script],{environment:{...process.env,SEMIO_SCHEDULED_JOB:undefined},cwd:directory,write:(line:string)=>process.stderr.write(line+"\n"),directory,policy,sample,waitForDisk:async()=>{},settle:createCapacitySettleV1({limits:scenario.limits}),...store===undefined?{}:{store}} as never);
if(scenario.leftover==="timer")setInterval(()=>undefined,500);
if(scenario.leftover==="socket")createServer().listen(0);
if(scenario.leftover==="promise")await new Promise(()=>undefined);
