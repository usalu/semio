import{tmpdir}from"node:os";
import {expect,test} from "bun:test";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {readyDrainAcknowledgableV1} from "../🟦️.ts";
import {superviseGraphChildV1} from "../../👷️agent/🟦️.ts";
import {join} from "node:path";
import {Database} from "bun:sqlite";
import {mkdirSync,mkdtempSync,readFileSync,rmSync} from "node:fs";
import {createSidecarRestartV1,sidecarRestartPolicyForV1} from "../../🟦️.ts";
import type {SidecarWorkV1} from "../../🧰️shared/🟦️.ts";

test("the drain gate and all tracked cleanup must settle before acknowledgment",()=>{
 const db=new Database(":memory:"),expected=schema.vectors.map(row=>Boolean(db.query<{value:number},[number,number]>("select (? <> 0 and ? = 0) as value").get(Number(row.gate),row.running)!.value));db.close();
 expect(schema.vectors.map(row=>readyDrainAcknowledgableV1(row.gate,row.running))).toEqual(expected);
 expect(expected).toEqual(schema.vectors.map(row=>row.ack));
});

test("supervised readiness completes its drain before parent retirement",async()=>{
 const root=tmpdir();mkdirSync(root,{recursive:true});const scratch=mkdtempSync(join(root,"ready-drain-")),events=join(scratch,"events"),cancel=new AbortController(),drain=new AbortController(),work={busy:false,restartPending:false},child=superviseGraphChildV1({root:process.cwd(),environment:{MODE:"wrong",EVENTS:events},signal:cancel.signal,drain:drain.signal,work,write:()=>{}},join(import.meta.dir,"🧪️child.mjs"),"ready",{graceMilliseconds:1000});
 try{
  for(let i=0;i<100;i++){try{if(readFileSync(events,"utf8").includes("started"))break;}catch{}await Bun.sleep(20);}
  expect(readFileSync(events,"utf8")).toContain("started");drain.abort();await child.stop();
  expect(readFileSync(events,"utf8").trim().split("\n")).toEqual(["started","drain","cleanup","term"]);
 }finally{cancel.abort();await child.stop();rmSync(scratch,{recursive:true,force:true});}
},5000);

test("an exiting child settles its own drain without spawning a replacement",async()=>{
 const cancel=new AbortController(),drain=new AbortController(),work:SidecarWorkV1={busy:false,restartPending:false},logs:string[]=[],child=superviseGraphChildV1({root:process.cwd(),environment:{MODE:"exit"},signal:cancel.signal,drain:drain.signal,work,write:line=>logs.push(line)},join(import.meta.dir,"🧪️child.mjs"),"ready",{graceMilliseconds:1000});
 try{await Bun.sleep(200);drain.abort();await child.stop();expect(work.childDraining).toBe(false);expect(logs.some(line=>line.includes("starting again"))).toBe(false);}finally{cancel.abort();await child.stop();}
},5000);

test("physical cancellation interrupts a child that never acknowledges",async()=>{
 const cancel=new AbortController(),drain=new AbortController(),work:SidecarWorkV1={busy:false,restartPending:false},child=superviseGraphChildV1({root:process.cwd(),environment:{MODE:"silent"},signal:cancel.signal,drain:drain.signal,work,write:()=>{}},join(import.meta.dir,"🧪️child.mjs"),"ready",{graceMilliseconds:1000});
 try{
  await Bun.sleep(200);drain.abort();expect(work.childDraining).toBe(true);const stopped=child.stop();cancel.abort();await stopped;expect(work.childDraining).toBe(false);
 }finally{cancel.abort();await child.stop();}
},5000);

test("a missing child acknowledgment cannot exceed the agent drain deadline",()=>{
 let now=0,digest="old";const timers:(()=>void)[]=[],events:string[]=[],work:SidecarWorkV1={busy:false,restartPending:false},policy=sidecarRestartPolicyForV1("agent");
 const restart=createSidecarRestartV1({role:"agent",watch:{baseline:"old",closure:()=>({files:new Map<string,string>(),ownDigest:digest,digest}),changes:()=>[]},work,policy:{...policy,quietMilliseconds:0,maximumDeferralMilliseconds:0,minimumIntervalMilliseconds:0,graceMilliseconds:0,drainMilliseconds:100,drainPollMilliseconds:10},begin:()=>events.push("begin"),drain:()=>{work.childDraining=true;},abort:()=>events.push("abort"),write:()=>{},now:()=>now,after:(_ms,run)=>timers.push(run)});
 digest="new";restart.tick();restart.tick();
 for(let i=0;i<20&&!events.includes("abort");i++){now+=10;timers.shift()?.();}
 expect(events).toEqual(["begin","abort"]);
});

test("a readiness child that never acknowledges is ended after its own bound, and an agent without other work goes on at once",async()=>{
 const scratch=mkdtempSync(join(tmpdir(),"ready-drain-")),events=join(scratch,"events"),cancel=new AbortController(),drain=new AbortController(),work:SidecarWorkV1={busy:false,restartPending:false},logs:string[]=[],child=superviseGraphChildV1({root:process.cwd(),environment:{MODE:"silent",EVENTS:events},signal:cancel.signal,drain:drain.signal,work,write:line=>logs.push(line)},join(import.meta.dir,"🧪️child.mjs"),"ready",{graceMilliseconds:1000,drainMilliseconds:300});
 try{
  for(let i=0;i<100;i++){try{if(readFileSync(events,"utf8").includes("started"))break;}catch{}await Bun.sleep(20);}
  drain.abort();expect(work.childDraining).toBe(true);
  const asked=performance.now();await Promise.race([child.stop(),Bun.sleep(3000)]);
  expect(work.childDraining,"the agent no longer waits for it").toBe(false);
  expect(performance.now()-asked).toBeGreaterThanOrEqual(290);
  expect(readFileSync(events,"utf8").trim().split("\n")).toEqual(["started","drain","term"]);
  expect(logs.filter(line=>line.includes("the bound of the drain")&&line.includes("der Grenze des Auslaufens"))).toHaveLength(1);
  expect(logs.some(line=>line.includes("starting again"))).toBe(false);
 }finally{cancel.abort();await child.stop();rmSync(scratch,{recursive:true,force:true});}
},8000);

test("the bound of the readiness child is the one of its own restart, far below the one of the agent",()=>{
 expect(sidecarRestartPolicyForV1("ready").drainMilliseconds!).toBeLessThan(sidecarRestartPolicyForV1("agent").drainMilliseconds!);
});

test("remote work served for others is never cut when the readiness child reaches its bound: the agent ends only after that work",()=>{
 let now=0,digest="old";const timers:{at:number;run:()=>void}[]=[],events:string[]=[],work:SidecarWorkV1={busy:true,running:1,restartPending:false},policy=sidecarRestartPolicyForV1("agent");
 const restart=createSidecarRestartV1({role:"agent",watch:{baseline:"old",closure:()=>({files:new Map<string,string>(),ownDigest:digest,digest}),changes:()=>[]},work,policy:{...policy,quietMilliseconds:0,maximumDeferralMilliseconds:0,minimumIntervalMilliseconds:0,serveDeferralMilliseconds:0},begin:()=>events.push("begin"),drain:()=>{work.childDraining=true;},abort:()=>events.push("abort"),write:()=>{},now:()=>now,after:(milliseconds,run)=>timers.push({at:now+milliseconds,run})});
 const until=(end:number):void=>{while(timers.length>0&&timers[0]!.at<=end){const next=timers.shift()!;now=next.at;next.run();}now=end;};
 digest="new";restart.tick();restart.tick();
 const child=sidecarRestartPolicyForV1("ready").drainMilliseconds!;
 until(child);work.childDraining=false;until(child*4);
 expect(events,"the served action still runs").toEqual(["begin"]);
 work.busy=false;work.running=0;until(child*4+policy.drainPollMilliseconds!);
 expect(events).toEqual(["begin","abort"]);
});
