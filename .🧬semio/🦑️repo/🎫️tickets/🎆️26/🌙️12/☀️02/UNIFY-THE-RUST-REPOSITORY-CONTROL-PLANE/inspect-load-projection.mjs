/** 🔎️ Read the live scheduler projection of a synthetic reported need. */
import {pathToFileURL} from "node:url";
import {join} from "node:path";
const root=process.cwd();
const {RemoteExecutionSchedulerV1}=await import(pathToFileURL(join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🗓️scheduler/🟦️.ts")).href);
const scheduler=new RemoteExecutionSchedulerV1({content:{},unmatchedSeconds:30,lingerSeconds:0.05,leaseSeconds:10,maximumAttempts:3,defaultActionSeconds:60,maximumActionSeconds:600,maximumQueued:100,heartbeatSeconds:2,pollSeconds:5,loadExpireSeconds:15,refusalCooldownSeconds:2,cache:{url:"http://c",relative:false},language:"none",sweepMilliseconds:0,now:()=>1000000});
scheduler.acceptLoad({version:1,origin:"one",platform:{key:"macos-arm64-a",os:"macos",arch:"arm64",toolchain:"aaaaaaaaaaaaaaaa",target:"aarch64-apple-darwin"},capacity:{cores:8,memoryMegabytes:16384},running:0,queued:0,pressure:"normal",freeMegabytes:8000,load:1,headroom:true,wallMs:1000000,worker:{state:"idle",concurrency:4,running:0,sandbox:null,confinement:null,network:null},counters:{unit:{localHit:0,remoteHit:0,miss:0,stored:0},offload:{out:0,refused:0,fellBack:0}},need:{admits:true,availableMegabytes:0,floorMegabytes:2048,swapOutMegabytesPerSecond:null,warden:null,background:[]}});
console.log(JSON.stringify(scheduler.fleetLoad().machines));
