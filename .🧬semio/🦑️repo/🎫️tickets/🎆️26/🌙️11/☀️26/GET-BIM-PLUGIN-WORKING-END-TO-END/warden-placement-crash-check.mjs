import assert from "node:assert/strict";
import {spawn} from "node:child_process";
import {existsSync,mkdtempSync,readFileSync,rmSync} from "node:fs";
import {join,resolve} from "node:path";
import {fileURLToPath,pathToFileURL} from "node:url";
import {Database} from "bun:sqlite";
import {hostPolicy,loop,loopBase,moduleUrl,runHostWardenLoopV1,generated} from "./warden-stage-loader-recovery.mjs";

const preload=fileURLToPath(new URL("./warden-placement-crash-preload.ts",import.meta.url));
const fixture=JSON.parse(readFileSync(new URL("./warden-placement-crash.fixture.json",import.meta.url),"utf8"));
const owner=pathToFileURL(resolve(loopBase,"🟦️.ts")).href;
const {HOST_WARDEN_POLICY_V1}=await import(pathToFileURL(resolve(loopBase,"../🟦️.ts")).href);
const {createWardenCandidateV1}=await import(moduleUrl);
const run=process.env.SEMIO_WARDEN_BASELINE==="1"?(await import(owner)).runHostWardenLoopV1:runHostWardenLoopV1;
const policy={...HOST_WARDEN_POLICY_V1,codeCheckMilliseconds:1,idleMilliseconds:1_000_000,quietMilliseconds:1,calmMilliseconds:1};
const table={roots:["^/never"],never:[],kinds:[]};
const directory=mkdtempSync(join(generated,"warden-placement-"));
const lock=join(directory,"lock.json");
const fence=join(directory,"handover.json");
const reported=new Database(":memory:");
reported.run("create table ticks (after_failure integer, lock_matches integer, fence_present integer)");

let child,exit,lockBytes,childExited=false,childClose,output="",messages=0,signals=0;
try{
 const ports={
  directory,now:Date.now,write:()=>{},mode:()=>"observe",table:async()=>[],signal:()=>{signals++;},
  sleep:async()=>{await Bun.sleep(8);},
  sample:async()=>{
   if(lockBytes!==undefined)reported.query("insert into ticks values (?,?,?)").run(
    Number(childExited),Number(readFileSync(lock,"utf8")===lockBytes),Number(existsSync(fence)));
   return {totalMegabytes:16384,availableMegabytes:10000,swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,
    compressedMegabytes:0,pressure:"normal",swapFreeMegabytes:4000,swapVolumeFreeMegabytes:50000};
  }
 };
 const digest="b".repeat(16);
 const result=await run({hostPolicy,lightDoors:[],ports,policy,tables:table,code:"old",sources:()=>digest,maxTicks:120,
  successor:()=>{
   if(child!==undefined)return;
   lockBytes=readFileSync(lock,"utf8");
   const nonce="a".repeat(32);
   child=spawn(process.execPath,["--preload",preload,"-e","await import(process.argv.at(-1))",owner],
    {stdio:["ignore","ignore","pipe","ipc"]});
   child.stderr.setEncoding("utf8").on("data",part=>{output+=part;});
   child.on("message",()=>{messages++;});
   child.on("exit",()=>{childExited=true;});
   childClose=new Promise((resolve,reject)=>{child.once("close",resolve);child.once("error",reject);});
   const start=loop.wardenProcessStartV1(child.pid);
   assert.ok(start);
   return createWardenCandidateV1({child,nonce,digest,start,identity:pid=>loop.wardenProcessStartV1(pid),
    current:()=>digest,now:Date.now,deadline:Date.now()+2500,validate:()=>false});
  }});
 assert.ok(child, "old owner must attempt recovery");
 exit=await childClose;
 const observed=reported.query("select sum(after_failure) as ticks_after_failure,min(lock_matches) as retained,max(fence_present) as fence from ticks").get();
 assert.equal(exit,fixture.childExitCode,output);
 assert.ok(output.includes(fixture.error),output);
 assert.equal(messages,fixture.candidateMessages);
 assert.equal(signals,fixture.childSignals);
 assert.equal(result.reason,"limit");
 assert.ok(observed.ticks_after_failure>=fixture.minimumTicksAfterFailure,JSON.stringify(observed));
 assert.equal(observed.retained,1);
 assert.equal(observed.fence,0);
 console.log(JSON.stringify({exit,ticksAfterFailure:observed.ticks_after_failure,ownerRetained:true,fenceCreated:false}));
}finally{
 if(child&&child.exitCode===null&&child.signalCode===null)child.kill();
 reported.close();
 rmSync(directory,{recursive:true,force:true});
}
