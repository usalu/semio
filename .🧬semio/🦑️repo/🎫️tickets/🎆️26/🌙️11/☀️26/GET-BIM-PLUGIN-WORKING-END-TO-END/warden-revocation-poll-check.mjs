import {hostPolicy,injectedLoop,loopBase,generated} from "./warden-stage-loader-poll-recovery.mjs";
import {mkdtempSync,existsSync,rmSync,readFileSync} from "node:fs";
import {join,resolve} from "node:path";
import {fileURLToPath,pathToFileURL} from "node:url";
import {spawn} from "node:child_process";
import assert from "node:assert/strict";

const loop=await injectedLoop(true),pure=await import(pathToFileURL(resolve(loopBase,"../🟦️.ts")).href);
const policy={...pure.HOST_WARDEN_POLICY_V1,codeCheckMilliseconds:1,idleMilliseconds:1_000_000,quietMilliseconds:1,calmMilliseconds:1};
const digest=loop.hostWardenCodeDigestV1(),start=loop.wardenProcessStartV1(process.pid),nonce="a".repeat(32),file=fileURLToPath(new URL("./warden-actual-loop-child-rebased.mjs",import.meta.url));
assert.ok(start);
for(const mode of ["remove","replace","signal","tick-error","outside-error"]){
 const directory=mkdtempSync(join(generated,"revocation-io-"));let child,exit,failures=0,samples=0,lastSample=0,signals=0,tickErrors=0,sleepFailures=0,messages=[],errors="";
 globalThis.__wardenScratchRm=(fn,path,...rest)=>{if(mode!=="replace"&&path===join(directory,"handover.json")){failures++;throw Error("injected remove failure");}return fn(path,...rest);};
 globalThis.__wardenScratchRename=(fn,from,to,...rest)=>{if(mode==="replace"&&to===join(directory,"handover.json")){failures++;throw Error("injected replace failure");}return fn(from,to,...rest);};
 try{
  const expiry=Date.now()+5000;
  child=spawn(process.execPath,[file,directory,nonce,String(expiry),String(process.pid),start,digest,"100"],{stdio:["ignore","ignore","pipe","ipc"]});
  child.on("message",m=>messages.push(m));child.stderr.on("data",x=>errors+=x);exit=new Promise(resolve=>child.once("exit",resolve));
  for(let i=0;i<200&&!messages.some(x=>x.kind==="ready");i++)await Bun.sleep(5);
  const ready=messages.find(x=>x.kind==="ready");assert.ok(ready,errors);
  let state="ready",attempts=0;const controller=new AbortController();const onSignal=()=>controller.abort();process.on("SIGTERM",onSignal);
  const ports={directory,now:Date.now,write:()=>{},mode:()=>"observe",sample:async()=>{if(mode==="tick-error"&&failures&&!tickErrors++){throw Error("injected sample failure");}samples++;lastSample=performance.now();return {totalMegabytes:16384,availableMegabytes:10000,swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,compressedMegabytes:0,pressure:"normal",swapFreeMegabytes:4000,swapVolumeFreeMegabytes:50000};},table:async()=>[],signal:()=>{signals++;},sleep:async(_ms,signal)=>{if(mode==="outside-error"&&failures){sleepFailures++;throw Error("injected sleep failure");}if(signal?.aborted)throw Error("unexpected aborted sleep");await Bun.sleep(5);}};
  const run=loop.runHostWardenLoopV1({hostPolicy,lightDoors:[],ports,policy,tables:{roots:["^/never"],never:[],kinds:[]},code:"old",sources:()=>digest,signal:controller.signal,maxTicks:["remove","tick-error","outside-error"].includes(mode)?5:90,successor:()=>{if(attempts++)return undefined;return {poll:()=>state,fence:()=>({version:1,parentPid:process.pid,parentStart:start,childPid:child.pid,childStart:ready.start,nonce,digest,expiresMs:expiry}),commit:()=>{child.send({kind:"commit",nonce});return false;},cancel:()=>{state="failed";}};}});
  for(let i=0;i<200&&!failures;i++)await Bun.sleep(5);assert.ok(failures);
  if(mode==="replace")child.send({kind:"commit",nonce});if(mode==="signal")process.kill(process.pid,"SIGTERM");
  const before=samples,beforeFence=mode==="outside-error"?readFileSync(join(directory,"handover.json"),"utf8"):undefined,beforeState=JSON.parse(readFileSync(join(directory,policy.stateFile),"utf8")).atMs;await Bun.sleep(200);if(mode==="outside-error")assert.ok(JSON.parse(readFileSync(join(directory,policy.stateFile),"utf8")).atMs>beforeState,"heartbeat must advance");assert.ok(samples>before,"owner must continue ticking");if(mode==="outside-error"){assert.ok(sleepFailures>0&&sleepFailures<=4,"sleep retry must back off");assert.equal(readFileSync(join(directory,"handover.json"),"utf8"),beforeFence,"fence authorization must remain unchanged");}if(["remove","tick-error"].includes(mode))assert.ok(samples>5,"owner must tick after the requested exit");if(mode==="tick-error")assert.ok(tickErrors>0);if(mode==="signal")assert.ok(controller.signal.aborted);assert.ok(existsSync(join(directory,"lock.json")),"owner must retain its lock");
  const result=await run;assert.equal(result.reason,mode==="signal"?"signal":"limit");if(mode!=="replace")assert.ok(performance.now()-lastSample<200,"ticks must continue through expiry");process.removeListener("SIGTERM",onSignal);await exit;assert.equal(messages.find(x=>x.kind==="result")?.reason,"locked",errors);assert.equal(signals,0);assert.ok(failures>0);
  console.log(`${mode}: late contender refused; owner kept ticking`);
 }finally{delete globalThis.__wardenScratchRm;delete globalThis.__wardenScratchRename;rmSync(directory,{recursive:true,force:true});}
}
