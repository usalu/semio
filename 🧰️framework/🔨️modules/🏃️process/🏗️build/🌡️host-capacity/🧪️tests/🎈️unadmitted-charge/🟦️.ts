/** 🎈️ Contract: a tree the warden booked without being asked is charged its booking only while it ramps or cannot be read; then what it holds and a margin, never below what is resident.
 * @see ./🔣️.json
 * @see ./🐍️.py
 * @see ../../📏️decision/🟦️.ts `hostChargeViewV1` */
import {afterAll,expect,test} from "bun:test";
import {mkdtempSync,readFileSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {setTimeout as sleep} from "node:timers/promises";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {pinnedBuildPolicyV1 as buildPolicy} from "../📌️policy/🟦️.ts";
import {hostChargeViewV1,newHostCapacityIdV1,readHostCapacityPolicyV1,withHostCapacityV1,type HostGrantV1,type HostSampleV1} from "../../🟦️.ts";
import decisionFixture from "../🧫️fixtures/🔣️.json";
import corpus from "./🔣️.json";

const now=1_000_000_000,shipped=readHostCapacityPolicyV1(buildPolicy.hostCapacity);
const host=():HostSampleV1=>({version:1,atMs:Date.now(),platform:"darwin",cores:10,totalMegabytes:32768,availableMegabytes:20000,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:8000,openFilesMaximum:245760,attachedImages:null});
const roots:string[]=[];
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});

test("the shipped policy is the policy of the language-agnostic cases",()=>{
 for(const[key,value]of Object.entries(corpus.memory))expect(shipped.memory[key as keyof typeof shipped.memory]).toEqual(value as never);
});

test("every case is charged as the hand-written answer and the independent Python oracle say",()=>{
 const done=Bun.spawnSync([testPythonV1()??Bun.which("python3")??"python3","-I",fileURLToPath(new URL("./🐍️.py",import.meta.url))]);
 expect(done.stderr.toString()).toBe("");
 const oracle=done.stdout.toString().trim().split("\n").map(line=>JSON.parse(line) as number[]);
 expect(oracle).toEqual(corpus.cases.map(row=>[row.charged,row.committed,row.unrealized]));
 for(const row of corpus.cases){
  const grant={id:"claim",jobs:1,cpu:1,pid:2,startMs:1,bootAtMs:1,...row.grant,admittedAtMs:now-row.ageMilliseconds,...row.lowAgeMilliseconds===null?{}:{lowSinceMs:now-row.lowAgeMilliseconds}} as unknown as HostGrantV1;
  const view=hostChargeViewV1(shipped,host(),[grant],now);
  expect([row.name,view.reservationOf(grant),view.committedOf(grant),view.unrealizedOf(grant)]).toEqual([row.name,row.charged,row.committed,row.unrealized]);
 }
});

const fast=readHostCapacityPolicyV1({...decisionFixture.policy,wait:{...decisionFixture.policy.wait,pollMilliseconds:10,progressMilliseconds:20,heartbeatMilliseconds:20,sampleMaximumAgeMilliseconds:0,lockStaleMilliseconds:2000,staleMilliseconds:60000}});
const held=async(observe:()=>Promise<number|null>,seen:(row:()=>HostGrantV1)=>Promise<void>):Promise<void>=>{
 const directory=mkdtempSync(join(tmpdir(),"hu-")),id=newHostCapacityIdV1();roots.push(directory);
 await withHostCapacityV1({directory,policy:fast,observe,request:{id,operation:"run",priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:2000,perJobMegabytes:0,cpuPerJob:1,retainReservation:true},control:{signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:async()=>undefined,yieldContinuation:async()=>undefined},environment:{LANG:"en_US.UTF-8"},write:()=>undefined,sample:async()=>({host:host(),swappedOutMegabytes:0})},async()=>seen(()=>JSON.parse(readFileSync(join(directory,"grants",`${id}.json`),"utf8")) as HostGrantV1));
};
const until=async(met:()=>boolean):Promise<boolean>=>{for(let round=0;round<200&&!met();round++)await sleep(10);return met();};

test("a measured grant whose observation fails counts in full until it is measured again",async()=>{
 for(const failure of[async():Promise<number|null>=>null,async():Promise<number|null>=>{throw Error("unreadable");}]){
  let answer:()=>Promise<number|null>=async()=>300;
  await held(()=>answer(),async row=>{
   expect(await until(()=>row().observedMegabytes===300)).toBe(true);
   answer=failure;
   expect(await until(()=>row().footprintUnknown===true)).toBe(true);
   answer=async()=>310;
   expect(await until(()=>row().observedMegabytes===310&&row().footprintUnknown===undefined)).toBe(true);
  });
 }
});

test("a grant that was never measured is not marked unreadable",async()=>{
 await held(async()=>null,async row=>{await sleep(120);expect(row().footprintUnknown).toBeUndefined();});
});
