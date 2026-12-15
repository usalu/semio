import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {join} from "node:path";
import cases from "./🔣️.json";
import {createPhaseProfileV1} from "../🟨️.mjs";

type StepV1={op:string;at:number;rss:number;phase?:string};
const run=(steps:readonly StepV1[])=>{
 let at=0,rss=0;
 const profile=createPhaseProfileV1({now:()=>at,rss:()=>rss});
 let result:unknown;
 for(const step of steps){
  at=step.at;rss=step.rss;
  if(step.op==="mark")profile.mark(step.phase!);else if(step.op==="sample")profile.sample();else result=profile.finish();
 }
 return result;
};

test("the profile reports time and peak memory per phase",()=>{
 expect(run(cases[0]!.steps)).toEqual([{phase:"declaration",milliseconds:1000,peakMegabytes:Math.round(300000000/1048576)},{phase:"command-sources",milliseconds:3000,peakMegabytes:Math.round(900000000/1048576)}]);
 expect(run(cases[2]!.steps)).toEqual([]);
});

test("the profile agrees with an independent Python implementation",()=>{
 const process=spawnSync("python3",["-I",join(import.meta.dir,"🐍️oracle/🐍️.py")],{input:JSON.stringify(cases),encoding:"utf8"});
 expect(process.status).toBe(0);
 const oracle=JSON.parse(process.stdout) as {name:string;phases:unknown}[];
 for(const [index,c] of cases.entries())expect([c.name,run(c.steps)]).toEqual([c.name,oracle[index]!.phases]);
});
