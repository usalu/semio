import {loop,generated} from "./warden-stage-loader-poll-recovery.mjs";import {spawn} from "node:child_process";import {mkdtempSync,writeFileSync,renameSync,rmSync} from "node:fs";import {join} from "node:path";import {fileURLToPath} from "node:url";import assert from "node:assert/strict";
const dir=mkdtempSync(join(generated,"actual-loop-race-")),file=fileURLToPath(new URL("./warden-actual-loop-child-poll.mjs",import.meta.url)),digest=loop.hostWardenCodeDigestV1(),start=loop.wardenProcessStartV1(process.pid),expires=Date.now()+10000,a="a".repeat(32),b="c".repeat(32);assert.ok(start);
async function child(nonce){const p=spawn(process.execPath,[file,dir,nonce,String(expires),String(process.pid),start,digest],{stdio:["ignore","ignore","pipe","ipc"]});let messages=[],error="";p.on("message",m=>messages.push(m));p.stderr.on("data",x=>error+=x);const exit=new Promise(resolve=>p.once("exit",resolve));for(let i=0;i<500&&!messages.some(x=>x.kind==="ready");i++)await Bun.sleep(5);const ready=messages.find(x=>x.kind==="ready");assert.ok(ready,error);return {p,ready,messages,exit,error:()=>error};}
try{writeFileSync(join(dir,"lock.json"),JSON.stringify({pid:process.pid,start}));const old=await child(a),fresh=await child(b);const record={version:1,parentPid:process.pid,parentStart:start,childPid:old.p.pid,childStart:old.ready.start,nonce:a,digest,expiresMs:expires};writeFileSync(join(dir,"tmp"),JSON.stringify(record));renameSync(join(dir,"tmp"),join(dir,"handover.json"));old.p.send({kind:"commit",nonce:a});record.childPid=fresh.p.pid;record.childStart=fresh.ready.start;record.nonce=b;writeFileSync(join(dir,"tmp"),JSON.stringify(record));renameSync(join(dir,"tmp"),join(dir,"handover.json"));fresh.p.send({kind:"commit",nonce:b});await Bun.sleep(30);rmSync(join(dir,"lock.json"));await Promise.all([old.exit,fresh.exit]);assert.equal(old.messages.find(x=>x.kind==="result")?.reason,"locked",old.error());assert.equal(fresh.messages.find(x=>x.kind==="result")?.reason,"limit",fresh.error());assert.equal(old.messages.find(x=>x.kind==="result")?.signals,0);assert.equal(fresh.messages.find(x=>x.kind==="result")?.signals,0);console.log("staged actual loops and real IPC: stale contender refused, authorized contender took lock");}finally{rmSync(dir,{recursive:true,force:true});}

async function badFence(mode){
 const directory=mkdtempSync(join(generated,"actual-loop-bad-")),deadline=Date.now()+1500;
 let childProcess,exited;
 try{
  writeFileSync(join(directory,"lock.json"),JSON.stringify({pid:process.pid,start}));
  childProcess=spawn(process.execPath,[file,directory,a,String(deadline),String(process.pid),start,digest,...mode==="monotonic"?["100"]:[]],{stdio:["ignore","ignore","pipe","ipc"]});let messages=[],errors="";
  childProcess.on("message",m=>messages.push(m));childProcess.stderr.on("data",x=>errors+=x);exited=new Promise(resolve=>childProcess.once("exit",resolve));
  for(let i=0;i<200&&!messages.some(x=>x.kind==="ready");i++)await Bun.sleep(5);const ready=messages.find(x=>x.kind==="ready");assert.ok(ready,errors);
  const fence={version:1,parentPid:process.pid,parentStart:start,childPid:childProcess.pid,childStart:ready.start,nonce:a,digest,expiresMs:deadline};
  writeFileSync(join(directory,"handover.json"),mode==="partial"?"{":JSON.stringify(fence));childProcess.send({kind:"commit",nonce:a});
  if(mode==="monotonic")await Bun.sleep(200);
  if(mode==="expired")await Bun.sleep(Math.max(0,deadline-Date.now()+30));
  rmSync(join(directory,"lock.json"));await exited;assert.equal(messages.find(x=>x.kind==="result")?.reason,"locked",errors);assert.equal(messages.find(x=>x.kind==="result")?.signals,0);
 }finally{rmSync(directory,{recursive:true,force:true});}
}
await badFence("partial");await badFence("expired");await badFence("monotonic");console.log("staged actual loops: partial, wall-expired and monotonic-expired records refused under lock");
