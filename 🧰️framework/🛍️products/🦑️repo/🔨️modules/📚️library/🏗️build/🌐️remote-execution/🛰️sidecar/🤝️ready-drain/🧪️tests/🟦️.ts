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
 const root=join(process.cwd(),".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️31/GET-CAD-WORKING-END-TO-END/🗑️generated");mkdirSync(root,{recursive:true});const scratch=mkdtempSync(join(root,"ready-drain-")),events=join(scratch,"events"),cancel=new AbortController(),drain=new AbortController(),work={busy:false,restartPending:false},child=superviseGraphChildV1({root:process.cwd(),environment:{MODE:"wrong",EVENTS:events},signal:cancel.signal,drain:drain.signal,work,write:()=>{}},join(import.meta.dir,"🧪️child.mjs"),"ready",{graceMilliseconds:1000});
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
 const restart=createSidecarRestartV1({role:"agent",watch:{baseline:"old",closure:()=>({files:new Map<string,string>(),ownDigest:digest,digest}),changes:()=>[]},work,policy:{...policy,quietMilliseconds:0,maximumDeferralMilliseconds:0,minimumIntervalMilliseconds:0,graceMilliseconds:0,drainMaximumMilliseconds:100,drainPollMilliseconds:10},begin:()=>events.push("begin"),drain:()=>{work.childDraining=true;},abort:()=>events.push("abort"),write:()=>{},now:()=>now,after:(_ms,run)=>timers.push(run)});
 digest="new";restart.tick();restart.tick();
 for(let i=0;i<20&&!events.includes("abort");i++){now+=10;timers.shift()?.();}
 expect(events).toEqual(["begin","abort"]);
});
