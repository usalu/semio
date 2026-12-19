import {runCapacityCommandV1} from "../../⌨️command/🟦️.ts";
import {createCapacitySettleV1} from "../../⌨️command/🏁️settle/🟦️.ts";
import {readHostCapacityPolicyV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🌡️host-capacity/🟦️.ts";
import buildPolicy from "../../../🔣️policy.json" with {type:"json"};

const policy=readHostCapacityPolicyV1({...buildPolicy.hostCapacity,wait:{...buildPolicy.hostCapacity.wait,pollMilliseconds:10,progressMilliseconds:20,sampleMaximumAgeMilliseconds:0}});
const sample=async()=>({host:{version:1,atMs:Date.now(),platform:process.platform,cores:10,totalMegabytes:32768,availableMegabytes:20000,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:8000,openFilesMaximum:245760,attachedImages:null},swappedOutMegabytes:0});
process.stderr.write("driver wrote a diagnostic line\n");
const settle=process.env.SEMIO_TEST_SETTLE_MILLISECONDS===undefined?undefined:createCapacitySettleV1({milliseconds:Number(process.env.SEMIO_TEST_SETTLE_MILLISECONDS)});
process.exitCode=await runCapacityCommandV1(["run","--memory=100","--",...process.argv.slice(3)],{environment:process.env,write:(line:string)=>process.stderr.write(line+"\n"),directory:process.argv[2]!,policy,sample,waitForDisk:async()=>{},...settle===undefined?{}:{settle}} as never);
if(process.env.SEMIO_TEST_LEAK==="1")setInterval(()=>undefined,1000);
