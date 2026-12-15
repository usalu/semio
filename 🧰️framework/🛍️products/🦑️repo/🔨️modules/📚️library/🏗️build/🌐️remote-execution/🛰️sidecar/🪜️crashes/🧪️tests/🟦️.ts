import {describe,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import vectors from "./🧫️vectors.json" with {type:"json"};
import {SIDECAR_CRASH_POLICY_V1,publishSidecarCrashesV1,sidecarCrashPublicationV1,clearSidecarCrashV1,readSidecarCrashV1,sidecarCrashLoopV1,sidecarCrashLoopsV1,sidecarCrashNextV1,sidecarCrashWaitV1,takeSidecarRefusalV1,writeSidecarCrashV1,writeSidecarRefusalV1,type SidecarCrashRecordV1} from "../🟦️.ts";
import {sidecarRestartTextV1} from "../../🟦️.ts";

const policy=vectors.policy;
const play=(run:typeof vectors.runs[number])=>{let record:SidecarCrashRecordV1|undefined;return run.ranMilliseconds.map(ran=>{record=sidecarCrashNextV1(record,{role:"cache",code:1,refusal:run.refusal,ranMilliseconds:ran,nowMs:1000},policy);return{crashes:record.crashes,wait:sidecarCrashWaitV1(record.crashes,policy),loop:sidecarCrashLoopV1(record,policy),refusal:record.refusal};});};

describe("sidecar crash ladder",()=>{
 test("the shipped ladder is 15 s, 30 s, 1 min, 5 min",()=>{expect(SIDECAR_CRASH_POLICY_V1.ladderMilliseconds).toEqual([15000,30000,60000,300000]);});
 test("the vectors play as the independent oracle answers",()=>{
  const oracle=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🧫️vectors.json")],{encoding:"utf8"});
  expect(oracle.status).toBe(0);
  expect(vectors.runs.map(play)).toEqual(JSON.parse(oracle.stdout));
 });
 test("records survive, loops are found while current and healed records vanish",()=>{
  const directory=mkdtempSync(join(tmpdir(),"crashes-"));
  try{
   let record:SidecarCrashRecordV1|undefined;
   for(let index=0;index<3;index++){record=sidecarCrashNextV1(record,{role:"cache",code:1,refusal:"image-not-mounted",ranMilliseconds:10,nowMs:1000},policy);writeSidecarCrashV1(directory,record);}
   expect(readSidecarCrashV1(directory,"cache")).toEqual(record!);
   expect(sidecarCrashLoopsV1(directory,2000,policy).map(row=>row.role)).toEqual(["cache"]);
   expect(sidecarCrashLoopsV1(directory,10**9,policy)).toEqual([]);
   writeSidecarCrashV1(directory,sidecarCrashNextV1(undefined,{role:"spool",code:1,refusal:"",ranMilliseconds:10,nowMs:1000},policy));
   expect(sidecarCrashLoopsV1(directory,2000,policy).map(row=>row.role)).toEqual(["cache"]);
   clearSidecarCrashV1(directory,"cache");expect(readSidecarCrashV1(directory,"cache")).toBeUndefined();
   writeFileSync(join(directory,"bad.json"),"{");expect(readSidecarCrashV1(directory,"bad")).toBeUndefined();
   writeSidecarRefusalV1(directory,"cache","image-not-mounted-writer-refused");
   expect(takeSidecarRefusalV1(directory,"cache")).toBe("image-not-mounted-writer-refused");expect(takeSidecarRefusalV1(directory,"cache")).toBe("");
  }finally{rmSync(directory,{recursive:true,force:true});}
 });
 test("the crash loop line names the role, the count, the wait and the refusal in English and German",()=>{
  const line=sidecarRestartTextV1("crashLoop",{role:"cache",crashes:4,code:1,seconds:300,refusal:"image-not-mounted"});
  expect(line).toContain("cache: crashed 4 times in a row");expect(line).toContain("cache: 4-mal hintereinander abgestuerzt");expect(line).toContain("image-not-mounted");
 });
 test("the loops are published into the fleet store of the machine for the fleet status, and nothing without a store",()=>{
  const root=mkdtempSync(join(tmpdir(),"sidecar-publish-")),directory=join(root,"crashes");
  try{
   mkdirSync(directory,{recursive:true});mkdirSync(join(root,".cache","f"),{recursive:true});
   const now=Date.now();
   writeSidecarCrashV1(directory,{role:"cache",crashes:4,rung:3,code:1,refusal:"image-not-mounted",atMs:now,untilMs:now+300000});
   publishSidecarCrashesV1(root,directory,now);
   writeFileSync(join(root,".cache","f","machine.json"),JSON.stringify({originId:"g1-server",storeRoot:join(root,"store")}));
   mkdirSync(join(root,"store","v1","origins","g1-server"),{recursive:true});
   publishSidecarCrashesV1(root,directory,now);
   const published=JSON.parse(readFileSync(join(root,"store","v1","origins","g1-server","sidecar-crashes.json"),"utf8"));
   expect(published).toEqual(sidecarCrashPublicationV1(directory,now));
   expect(published.loops).toEqual([{role:"cache",crashes:4,code:1,seconds:300,refusal:"image-not-mounted"}]);
  }finally{rmSync(root,{recursive:true,force:true});}
 });
});
