import {hostPolicy,loop,loopBase,generated,moduleUrl} from "./warden-stage-loader-poll-recovery.mjs";
import {mkdtempSync,existsSync,rmSync,readFileSync} from "node:fs";
import {join,resolve} from "node:path";
import {fileURLToPath,pathToFileURL} from "node:url";
import {spawn} from "node:child_process";
import assert from "node:assert/strict";
const pure=await import(pathToFileURL(resolve(loopBase,"../🟦️.ts")).href),{createWardenCandidateV1}=await import(moduleUrl);
const policy={...pure.HOST_WARDEN_POLICY_V1,codeCheckMilliseconds:1,idleMilliseconds:1_000_000,quietMilliseconds:1,calmMilliseconds:1};
const dir=mkdtempSync(join(generated,"candidate-poll-")),digest=loop.hostWardenCodeDigestV1(),nonce="a".repeat(32),start=loop.wardenProcessStartV1(process.pid),expiry=Date.now()+5000;
const file=fileURLToPath(new URL("./warden-candidate-poll-child.mjs",import.meta.url));let child,exit;
try{
 child=spawn(process.execPath,[file,dir,nonce,String(expiry),String(process.pid),start,digest,"150"],{stdio:["ignore","ignore","pipe","ipc"]});let messages=[],errors="";child.on("message",m=>messages.push(m));child.stderr.on("data",x=>errors+=x);exit=new Promise(resolve=>child.once("exit",resolve));
 const real=createWardenCandidateV1({child,nonce,digest,start:loop.wardenProcessStartV1(child.pid),identity:loop.wardenProcessStartV1,current:()=>digest,now:Date.now,deadline:expiry,validate:x=>x?.kind==="ready"});
 let committed=false,allowPoll=false,polls=0,samples=0,signals=0,attempts=0;
 const candidate={poll:()=>{if(committed&&!allowPoll){polls++;throw Error("injected poll failure");}return real.poll();},fence:(...args)=>real.fence(...args),commit:()=>{const result=real.commit();committed=result;return result;},cancel:()=>real.cancel()};
 const ports={directory:dir,now:Date.now,write:()=>{},mode:()=>"observe",sample:async()=>{samples++;return {totalMegabytes:16384,availableMegabytes:10000,swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,compressedMegabytes:0,pressure:"normal",swapFreeMegabytes:4000,swapVolumeFreeMegabytes:50000};},table:async()=>[],signal:()=>{signals++;},sleep:async()=>{await Bun.sleep(5);}};
 const run=loop.runHostWardenLoopV1({hostPolicy,lightDoors:[],ports,policy,tables:{roots:["^/never"],never:[],kinds:[]},code:"old",sources:()=>digest,maxTicks:80,successor:()=>attempts++?undefined:candidate}).then(result=>({result}),error=>({error}));
 for(let i=0;i<200&&!polls;i++)await Bun.sleep(5);assert.ok(polls,"poll failure after commit must occur");
 const fence=readFileSync(join(dir,"handover.json"),"utf8"),authority=JSON.parse(fence);assert.equal(authority.parentPid,process.pid);assert.equal(authority.parentStart,start);assert.equal(authority.childPid,child.pid);const before=JSON.parse(readFileSync(join(dir,policy.stateFile),"utf8"));const beforeSamples=samples;await Bun.sleep(250);
 const current=JSON.parse(readFileSync(join(dir,policy.stateFile),"utf8"));assert.equal(current.pid,process.pid);assert.ok(current.atMs>before.atMs,"owner heartbeat must advance");assert.ok(samples>beforeSamples);assert.ok(polls<=5,"poll failures must back off");assert.equal(readFileSync(join(dir,"handover.json"),"utf8"),fence);assert.equal(JSON.parse(readFileSync(join(dir,"lock.json"),"utf8")).pid,process.pid);await exit;
 assert.equal(messages.find(x=>x.kind==="result")?.reason,"locked",errors);assert.equal(signals,0);allowPoll=true;
 const outcome=await run;assert.ifError(outcome.error);assert.equal(outcome.result.reason,"limit");assert.equal(existsSync(join(dir,"handover.json")),false);assert.equal(real.poll(),"failed");
 console.log("post-commit poll failures: current owner heartbeats and retains fence; expired contender refused; recovery observes terminal failure and retires fence");
}finally{rmSync(dir,{recursive:true,force:true});}
