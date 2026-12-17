/** 🧪 Checks process lifetime against the actual machine capacity gate. */
import { expect,test } from "bun:test";
import { mkdirSync,mkdtempSync,rmSync } from "node:fs";
import { join } from "node:path";
import { openRemoteGrant } from "./remote-capacity-lifetime-dec13";
const base=join(process.cwd(),"🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity");
const gate=await import(join(base,"🟦️.ts"));
const fixture=await Bun.file(join(base,"🧪️tests/🧫️fixtures/🔣️.json")).json();
const policy=gate.readHostCapacityPolicyV1({...fixture.policy,memory:{...fixture.policy.memory,budgetBasisPoints:10000},wait:{...fixture.policy.wait,pollMilliseconds:10,progressMilliseconds:20,heartbeatMilliseconds:20,sampleMaximumAgeMilliseconds:0,lockStaleMilliseconds:2000,staleMilliseconds:60000,deadlineBatchMilliseconds:1000}});
const sample=async()=>({host:{version:1,atMs:Date.now(),platform:"darwin",cores:10,totalMegabytes:16384,availableMegabytes:16000,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:8000,openFilesMaximum:245760,attachedImages:0},swappedOutMegabytes:0});
const work=(directory:string,signal:AbortSignal,immediate=false,environment:Record<string,string>={LANG:"en_US.UTF-8"})=>{
 const request={id:gate.newHostCapacityIdV1(),operation:"run",priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:8000,perJobMegabytes:0,cpuPerJob:1,minimumMegabytes:8000,label:"remote"};
 const control={signal,remainingMilliseconds:()=>null,publish:async()=>undefined,yieldContinuation:async()=>undefined};
 const options={directory,policy,request,control,environment,write:()=>undefined,sample,immediate};
 return {options, invoke:(body:any)=>gate.withHostCapacityV1(options,body)};
};
test("shared gate, nested child and reaping lifetime",async()=>{
 expect((globalThis as any).__remoteCoordinatorGateLoaded).toMatch(/^[a-f0-9]{64}$/);
 const root=join(import.meta.dir,"🗑️generated");mkdirSync(root,{recursive:true});
 const dir=mkdtempSync(join(root,"remote-gate-"));const controller=new AbortController();
 try {
  const first=await openRemoteGrant(work(dir,controller.signal).invoke,controller.signal,8000);
  expect(first.environment.SEMIO_HOST_CAPACITY_GRANT).toBeTruthy();
  await gate.withHostCapacityV1(work(dir,controller.signal,false,{LANG:"en_US.UTF-8",...first.environment}).options,async(handle:any)=>expect(handle.inherited).toBe(true));
  await expect(first.releaseAfter(Promise.reject(Error("not reaped")))).rejects.toThrow("not reaped");
  await expect(openRemoteGrant(work(dir,controller.signal,true).invoke,controller.signal,8000)).rejects.toThrow();
  const waitingController=new AbortController();
  const waiting=openRemoteGrant(work(dir,waitingController.signal).invoke,waitingController.signal,8000);
  const stayed=await Promise.race([waiting.then(()=>"admitted",()=>"refused"),new Promise<string>(resolve=>setTimeout(()=>resolve("waiting"),80))]);
  expect(stayed).toBe("waiting");
  waitingController.abort(new Error("cancel queued"));
  await expect(waiting).rejects.toThrow();
  await first.releaseAfter(Promise.resolve());
  const second=await openRemoteGrant(work(dir,controller.signal,true).invoke,controller.signal,8000);
  await second.releaseAfter(Promise.resolve());
 } finally {controller.abort();rmSync(dir,{recursive:true,force:true});}
},30000);
test("rejects inherited, bypassed and underfunded gates",async()=>{
 const signal=new AbortController().signal;
 for(const grant of [{inherited:true,bypassed:false,reservedMegabytes:8000},{inherited:false,bypassed:true,reservedMegabytes:8000},{inherited:false,bypassed:false,reservedMegabytes:7999}])
  await expect(openRemoteGrant(body=>body({...grant,environment:{}}),signal,8000)).rejects.toThrow();
});
test("cancelled request never publishes authority",async()=>{
 const controller=new AbortController();controller.abort();
 await expect(openRemoteGrant(body=>body({inherited:false,bypassed:false,reservedMegabytes:8000,environment:{}}),controller.signal,8000)).rejects.toThrow();
});
