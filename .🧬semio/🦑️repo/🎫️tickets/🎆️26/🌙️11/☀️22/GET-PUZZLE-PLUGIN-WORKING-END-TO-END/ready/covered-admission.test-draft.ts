import{expect,test}from"bun:test";
import{mkdtempSync,readdirSync,rmSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{wardenProcessStartV1}from"../../📖️process/🟦️.ts";
import{admitUnadmittedTreeV1}from"../../🔁️loop/🟦️.ts";
import{newHostCapacityIdV1,tryHoldHostCapacityV1}from"../../../🎫️gate/🟦️.ts";
import{readHostCapacityPolicyV1,type HostRequestV1,type HostSampleV1}from"../../../📏️decision/🟦️.ts";
import decisionFixture from "../../../🧪️tests/🧫️fixtures/🔣️.json";
import fixture from "./🔣️.json";

test("an unadmitted-run claim is refused for a tree that a grant on one of its ancestors covers, whatever the warden's tick saw",async()=>{
 const policy=readHostCapacityPolicyV1(decisionFixture.policy),directory=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_ROOT??tmpdir(),"warden-covered-"));
 const host:HostSampleV1={...decisionFixture.cases[0]!.host as HostSampleV1,atMs:Date.now(),totalMegabytes:65536,availableMegabytes:49152};
 const sample=async()=>({host,swappedOutMegabytes:null});
 try{
  for(const entry of fixture.covered){
   const holder=entry.holderPid===null?undefined:await tryHoldHostCapacityV1({directory,policy,pid:entry.holderPid,sample,observe:async()=>0,environment:{},holder:{startMs:1796251193000,read:()=>1796251193000},control:{signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:()=>undefined,yieldContinuation:async()=>undefined},request:{id:newHostCapacityIdV1(),operation:"command",priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:4000,perJobMegabytes:0,cpuPerJob:1,retainReservation:true} satisfies HostRequestV1},async()=>undefined);
   const before=readdirSync(join(directory,"grants")).length;
   const answer=await admitUnadmittedTreeV1({pid:process.pid,start:wardenProcessStartV1(process.pid),kind:"cargo",megabytes:512,label:"test"},{hostPolicy:policy,directory,sample,ancestry:()=>entry.ancestors});
   expect(answer,entry.name).toBe(entry.expected);
   if(entry.expected==="refused")expect(readdirSync(join(directory,"grants")).length,entry.name).toBe(before);
   if(holder?.admit)await holder.finished;
  }
 }finally{rmSync(directory,{recursive:true,force:true});}
});
