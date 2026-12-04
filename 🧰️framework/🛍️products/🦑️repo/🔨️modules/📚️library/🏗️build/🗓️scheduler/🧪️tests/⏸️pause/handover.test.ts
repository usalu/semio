import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {elapsedOutsideWardenPauseV1,inspectWardenPauseV1,publishWardenPauseV1,publishWardenPauseWithRetryV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/⏸️pause/🟦️.ts";
import {resumeHostWardenSuspensionV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts";
import fixture from "./handover.json" with {type:"json"};
import {createFileSchedulerStoreV1} from "../../💾️store/🟦️.ts";
import {decideSubmitV1,SCHEDULER_POLICY_V1,type SchedulerEventV1} from "../../🟦️.ts";

test.skipIf(process.platform==="win32")("pause evidence validates the exact owner through handover",()=>{
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"pause-owner-"));
 const subject={pid:201,start:"subject"},old={pid:202,start:"old"},next={pid:203,start:"next"};
 const starts=new Map([[201,"subject"],[202,"old"],[203,"next"]]);let stopped=true;
 const publish=(warden:typeof old,resumedAtMs?:number)=>publishWardenPauseV1(root,{version:1,subject,warden,suspendedAtMs:fixture.suspendedAtMs,...resumedAtMs===undefined?{}:{resumedAtMs}},(file,text)=>writeFileSync(file,text,{mode:0o600}));
 const read=(who=subject)=>{const value=inspectWardenPauseV1(root,who,fixture.at,pid=>starts.get(pid)??"",()=>stopped);return value.kind==="accepted"?"accepted":value.reason;};
 try{
  publish(old);expect(read()).toBe(fixture.cases[0]!.reason);
  writeFileSync(join(root,"lock.json"),JSON.stringify(next),{mode:0o600});expect(read()).toBe(fixture.cases[1]!.reason);
  publish(next);expect(read()).toBe(fixture.cases[2]!.reason);
  const proof=inspectWardenPauseV1(root,subject,fixture.at,pid=>starts.get(pid)??"",()=>stopped);
  expect(proof.kind).toBe("accepted");
  if(proof.kind==="accepted")expect(elapsedOutsideWardenPauseV1(1000,fixture.at,90000,proof.pause)).toBe(9000);
  stopped=false;expect(read()).toBe(fixture.cases[3]!.reason);
  expect(read({...subject,start:"reused"})).toBe(fixture.cases[4]!.reason);
  publish(next,fixture.at-1);expect(read()).toBe(fixture.cases[5]!.reason);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("lost runner keeps its pause rejection after journal compaction",async()=>{
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"pause-lost-")),loss=fixture.loss;let now=loss.lastSeenMs;
 const seen:string[]=[],recorded:SchedulerEventV1[]=[];
 const store=createFileSchedulerStoreV1(root,{...SCHEDULER_POLICY_V1,heartbeatTimeoutMs:loss.timeoutMs,liveSilenceMs:loss.timeoutMs,compactEveryEvents:1},{now:()=>now,host:()=>({budgetMegabytes:4096,ownerOf:()=>"alive"}),inspectPause:()=>({kind:"rejected",reason:loss.evidence as "authority"}),onPauseInspection:row=>seen.push(row.evidence),onEvents:events=>recorded.push(...events)});
 const request={id:"runner",agent:"test",workspace:root,class:"plan",priority:"interactive",depth:0,key:"runner",estimate:{class:"plan",floorMegabytes:1,limitMegabytes:1},process:{pid:201,start:"subject"}} as const;
 try{
  await store.transact((state,at)=>{const selected=decideSubmitV1(store.policy,state,request,at);return{events:selected.events,result:undefined};});
  now=loss.atMs;await store.transact(()=>({events:[],result:undefined}));
  expect(seen).toEqual([loss.evidence]);
  expect(recorded.find(row=>row.type==="lost")?.pauseEvidence).toBe(loss.evidence as "authority");
  expect(readFileSync(join(root,"log.ndjson"),"utf8")).toBe("");
  const checkpoint=JSON.parse(readFileSync(join(root,"state.json"),"utf8"));
  expect(checkpoint.state.finished).toMatchObject([{jobId:"runner",exit:loss.exit,reason:loss.reason}]);
 }finally{rmSync(root,{recursive:true,force:true});}
});


test.skipIf(process.platform==="win32")("completion published between receipt and state reads keeps the runner",()=>{
 const base=join(process.cwd(),".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-PROCESS-WORKING-END-TO-END/🗑️generated");
 const root=mkdtempSync(join(base,"pause-race-")),subject={pid:201,start:"subject"},warden={pid:202,start:"warden"};
 const {lastSeen:last,at,suspendedAtMs,resumedAtMs,timeout}=fixture.race;
 const publish=(end?:number)=>publishWardenPauseV1(root,{version:1,subject,warden,suspendedAtMs,...end===undefined?{}:{resumedAtMs:end}},(file,text)=>writeFileSync(file,text,{mode:0o600}));
 try{
  publish();writeFileSync(join(root,"lock.json"),JSON.stringify(warden),{mode:0o600});
  const result=inspectWardenPauseV1(root,subject,at,pid=>pid===201?subject.start:warden.start,()=>{publish(resumedAtMs);return false;},()=>resumedAtMs);
  expect(result.kind).toBe("accepted");
  if(result.kind==="accepted"){
   using db=new Database(":memory:");
   const oracle=db.query("SELECT (? - ?) - (min(?, ?) - max(?, ?)) AS elapsed");
   const expected=(oracle.get(at,last,resumedAtMs,at,last,suspendedAtMs) as {elapsed:number}).elapsed;
   expect(elapsedOutsideWardenPauseV1(last,at,timeout,result.pause)).toBe(expected);
   expect(expected).toBeLessThan(timeout);
  }
  expect(inspectWardenPauseV1(root,subject,at,pid=>pid===201?subject.start:warden.start,()=>false).kind).toBe("rejected");
  expect(inspectWardenPauseV1(root,subject,at,pid=>pid===201?subject.start:warden.start,()=>false,()=>resumedAtMs).kind).toBe("accepted");
 }finally{rmSync(root,{recursive:true,force:true});}
});


test.skipIf(process.platform==="win32")("completion publication retries are bounded and report failure",()=>{
 const base=join(process.cwd(),".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-PROCESS-WORKING-END-TO-END/🗑️generated");
 const root=mkdtempSync(join(base,"pause-write-")),subject={pid:201,start:"subject"},warden={pid:202,start:"warden"},receipt={version:1 as const,subject,warden,suspendedAtMs:1000,resumedAtMs:2000};
 try{
  let attempts=0;
  expect(publishWardenPauseWithRetryV1(root,receipt,(file,text)=>{if(++attempts<3)throw Error("unwritable");writeFileSync(file,text,{mode:0o600});})).toBe(true);
  expect(attempts).toBe(3);
  attempts=0;
  expect(publishWardenPauseWithRetryV1(root,receipt,()=>{attempts++;throw Error("unwritable");})).toBe(false);
  expect(attempts).toBe(3);
 }finally{rmSync(root,{recursive:true,force:true});}
});


test.skipIf(process.platform==="win32")("release follows proof attempts and excludes reused processes",()=>{
 const base=join(process.cwd(),".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-PROCESS-WORKING-END-TO-END/🗑️generated");
 const root=mkdtempSync(join(base,"pause-release-")),subject={pid:201,start:"subject"},warden={pid:202,start:"warden"},events:string[]=[];
 const entry={id:"subject",pid:201,start:"subject",kind:"test",sinceMs:1000,members:[subject,{pid:203,start:"old"}]};
 try{
  resumeHostWardenSuspensionV1(entry,[],{startOf:pid=>pid===201?"subject":"reused",signal:(pid,name)=>events.push(`${name}:${pid}`)},undefined,false,members=>{
   expect(members).toEqual([subject]);
   const ok=publishWardenPauseWithRetryV1(root,{version:1,subject,warden,suspendedAtMs:1000,resumedAtMs:2000},()=>{events.push("write");throw Error("unwritable");});
   expect(ok).toBe(false);
  });
  expect(events).toEqual(["write","write","write","SIGCONT:201"]);
  expect(inspectWardenPauseV1(root,subject,2000,pid=>pid===201?subject.start:warden.start,()=>false).kind).toBe("rejected");
 }finally{rmSync(root,{recursive:true,force:true});}
});


test.skipIf(process.platform==="win32")("completed successor receipt survives authority handover during inspection",()=>{
 const base=join(process.cwd(),".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-PROCESS-WORKING-END-TO-END/🗑️generated");
 const root=mkdtempSync(join(base,"pause-successor-")),subject={pid:201,start:"subject"},old={pid:202,start:"old"},next={pid:203,start:"next"},at=fixture.at;
 const write=(warden:typeof old,end?:number)=>publishWardenPauseV1(root,{version:1,subject,warden,suspendedAtMs:fixture.suspendedAtMs,...end===undefined?{}:{resumedAtMs:end}},(file,text)=>writeFileSync(file,text,{mode:0o600}));
 try{
  write(old);writeFileSync(join(root,"lock.json"),JSON.stringify(old),{mode:0o600});let swapped=false;
  const result=inspectWardenPauseV1(root,subject,at,pid=>{if(pid===subject.pid&&!swapped){swapped=true;write(next,at);writeFileSync(join(root,"lock.json"),JSON.stringify(next),{mode:0o600});}return pid===subject.pid?subject.start:pid===old.pid?old.start:next.start;},()=>false);
  expect(result.kind).toBe("accepted");
  if(result.kind==="accepted")expect(result.pause.warden).toEqual(next);
 }finally{rmSync(root,{recursive:true,force:true});}
});
