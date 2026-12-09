import {loop,runHostWardenLoopV1,loopBase} from "./warden-stage-loader.mjs";
import {resolve} from "node:path";import {pathToFileURL} from "node:url";
const [directory,nonce,expiresText,parentText,parentStart,digest,limitText]=process.argv.slice(2),expiresMs=Number(expiresText),parentPid=Number(parentText);
const pure=await import(pathToFileURL(resolve(loopBase,"../🟦️.ts")).href);const policy={...pure.HOST_WARDEN_POLICY_V1,handoverWaitMilliseconds:2500,idleMilliseconds:1_000_000,quietMilliseconds:1,calmMilliseconds:1};
const handoverFence={version:1,parentPid,parentStart,childPid:process.pid,childStart:loop.wardenProcessStartV1(process.pid),nonce,digest,expiresMs};
const handoverDeadline=performance.now()+Math.min(expiresMs-Date.now(),policy.handoverWaitMilliseconds,limitText===undefined?Infinity:Number(limitText));
const committed=await new Promise(resolve=>{const t=setTimeout(()=>resolve(false),1500);process.once("message",m=>{clearTimeout(t);resolve(m?.kind==="commit"&&m.nonce===nonce);});process.send?.({kind:"ready",pid:process.pid,nonce,start:handoverFence.childStart});});if(!committed)process.exit(2);
let signals=0;const ports={directory,now:Date.now,write:()=>{},mode:()=>"observe",sample:async()=>({totalMegabytes:16384,availableMegabytes:10000,swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,compressedMegabytes:0,pressure:"normal",swapFreeMegabytes:4000,swapVolumeFreeMegabytes:50000}),table:async()=>[],signal:()=>{signals++;},sleep:async()=>{await Bun.sleep(5);}};
const result=await runHostWardenLoopV1({ports,policy,tables:{roots:["^/never"],never:[],kinds:[]},code:digest,handover:parentPid,handoverFence,handoverDeadline,maxTicks:1});process.send?.({kind:"result",reason:result.reason,signals});await Bun.sleep(10);process.disconnect?.();
