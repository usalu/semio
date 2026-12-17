import {expect, test} from "bun:test";
import {mkdtempSync, rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {runHostWardenLoopV1, type HostWardenPortsV1} from "../../🔁️loop/🟦️.ts";
import {TEST_WARDEN_INPUT_V1} from "../🎛️policy/🟦️.ts";
import {HOST_WARDEN_POLICY_V1, decideHostWardenV1, grantedWardenSubjectsV1, type HostWardenHostV1, type HostWardenSubjectV1} from "../../🟦️.ts";
import {applyHostMemorySafetyV1, decideHostMemorySafetyV1} from "../../🪓️memory-safety/🟦️.ts";
import fixture from "./early-overrun.json";

for(const [name, facts, patch, releasing, expected] of fixture.cases as unknown as readonly [string, Partial<HostWardenHostV1>, Partial<HostWardenSubjectV1>, boolean, boolean][]){
 test(name,()=>{
  const host={...fixture.host,...facts} as HostWardenHostV1;
  const subject={...fixture.subject,...patch} as HostWardenSubjectV1;
  const foreground={...subject,id:"foreground",pid:78,speculative:false,speculativeRoot:false};
  const policy=HOST_WARDEN_POLICY_V1;
  const subjects=[subject,foreground];
  const pending=releasing?new Map([["earlier",2400]]):undefined;
  const safety=decideHostMemorySafetyV1(policy,host,subjects,{swapSustained:false,pending});
  const raw=decideHostWardenV1(policy,host,subjects,{level:"calm",calmTicks:0});
  const {decision,terminated}=applyHostMemorySafetyV1(raw,safety,subjects);
  expect([...terminated]).toEqual(expected?[["publisher","grant"]]:[]);
  if(expected){
   expect(decision.level).toBe("guard");
   expect(decision.hold).toBe(true);
   expect(decision.actions.filter(action=>action.action==="cancel")).toEqual([{action:"cancel",id:"publisher",reason:"guard"}]);
  }
 });
}

test("only a directly admitted speculative tree with verified identity and no separate foreground grant qualifies",()=>{
 const now=100000;
 const row=(pid:number,parent:number)=>({pid,parent,command:"synthetic",memoryKilobytes:4096,elapsedSeconds:1,start:String(pid),stopped:false});
 const rows=[row(77,1),row(88,77),row(99,1)];
 const child={...fixture.subject,id:"child",pid:88,speculativeRoot:undefined} as HostWardenSubjectV1;
 const granted={id:"owned",pid:77,startMs:99000,reservedMegabytes:2048,speculative:true};
 const foreground={id:"independent",pid:88,startMs:99000,reservedMegabytes:512};
 const mark=(grants:Parameters<typeof grantedWardenSubjectsV1>[2])=>grantedWardenSubjectsV1(rows,[child],grants,now);
 expect(mark([granted]).find(subject=>subject.pid===77)?.speculativeRoot).toBe(true);
 expect(mark([granted]).find(subject=>subject.pid===88)?.speculativeRoot).toBeUndefined();
 expect(mark([{...granted,startMs:undefined}]).find(subject=>subject.pid===77)?.speculativeRoot).toBeUndefined();
 expect(mark([{...granted,startMs:50000}]).find(subject=>subject.pid===77)?.speculativeRoot).toBeUndefined();
 expect(mark([granted,foreground]).find(subject=>subject.pid===77)?.speculativeRoot).toBeUndefined();
});

for(const mode of ["enforce","observe"] as const) test("warning reaches the loop in "+mode+" mode",async()=>{
 const directory=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"spec-grant-"));
 try{
  const now=Date.now();
  const row=(pid:number,parent:number,megabytes:number,command:string)=>({pid,parent,group:pid,memoryKilobytes:megabytes*1024,command,elapsedSeconds:1,start:String(pid),stopped:false});
  const table=[row(77,1,600,"fixture-publisher"),row(79,77,3100,"fixture-child"),row(78,1,3700,"fixture-foreground")];
  const signals:string[]=[];
  const ports:HostWardenPortsV1={
   directory,now:()=>now,mode:()=>mode,sample:async()=>fixture.host as HostWardenHostV1,table:async()=>table,start:pid=>String(pid),
   signal:(pid,name)=>{signals.push(name+"."+pid);},write:()=>{},sleep:async()=>{},
  };
  const result=await runHostWardenLoopV1({...TEST_WARDEN_INPUT_V1,ports,code:"early-overrun-fixture",tables:{roots:[],never:[],kinds:[]},maxTicks:1,
   grants:()=>[{id:"owned",pid:77,startMs:now-1000,reservedMegabytes:2048,speculative:true},{id:"foreground",pid:78,startMs:now-1000,reservedMegabytes:2048}]});
  expect(result.counters.cancelled).toBe(mode==="enforce"?1:0);
  expect(signals.filter(line=>line.startsWith("SIGTERM")).sort()).toEqual(mode==="enforce"?["SIGTERM.77","SIGTERM.79"]:[]);
  expect(signals.some(line=>line.endsWith(".78"))).toBe(false);
 }finally{rmSync(directory,{recursive:true,force:true});}
});
