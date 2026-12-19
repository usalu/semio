/** 📐️ Contract: an elastic request (`minimumMegabytes` below its fixed memory) that the light lane admits is granted the largest amount that fits, `min(fixed, spare)` and never below its minimum, not its minimum alone (observed 2026-12-14: a root booking 3978 MB with a least of 768 MB was admitted at 768 MB beside 2533 MB of spare memory and the warden ended it at 1068 MB as above its grant). Every grant equals the independent Python oracle.
 * @see ./🐍️.py
 * @see ./🦀️.rs
 * @see ./🧫️fixtures/🔣️.json
 * @see ../../📏️decision/🟦️.ts (`topUpHostLaneV1`) */
import {expect,test} from "bun:test";
import {mkdtempSync,realpathSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {evaluateHostCapacityV1,readHostCapacityPolicyV1,type HostRequestV1,type HostSampleV1,type HostWaiterV1} from "../../📏️decision/🟦️.ts";
import {newHostCapacityIdV1,withHostCapacityV1} from "../../🟦️.ts";
import {fullLaneHostPolicyV1} from "../📌️policy/🟦️.ts";
import shipped from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json";
import fixture from "./🧫️fixtures/🔣️.json";

const python=testPythonV1()??Bun.which("python3")??"python3",oracle=fileURLToPath(new URL("./🐍️.py",import.meta.url));
const expected=(()=>{const done=Bun.spawnSync([python,"-I",oracle]);if(done.exitCode!==0)throw Error(new TextDecoder().decode(done.stderr));return JSON.parse(new TextDecoder().decode(done.stdout)) as number[][];})();
const now=1_000_000_000,policy=readHostCapacityPolicyV1(fullLaneHostPolicyV1);

const decide=(row:(typeof fixture.cases)[number])=>{
 const host:HostSampleV1={version:1,atMs:now,platform:"darwin",cores:10,totalMegabytes:fixture.totalMegabytes,availableMegabytes:row.availableMegabytes,compressedMegabytes:fixture.compressedMegabytes,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:0,openFiles:1000,openFilesMaximum:245760,attachedImages:null};
 const queue:HostWaiterV1[]=row.waiters.map((entry,index)=>({request:{id:entry.id,operation:"command",priority:"interactive",minimumJobs:1,preferredJobs:1,fixedMegabytes:entry.megabytes,perJobMegabytes:0,cpuPerJob:1,...("minimumMegabytes" in entry?{minimumMegabytes:entry.minimumMegabytes}:{})},arrivedAtMs:now-entry.waitedSeconds*1000,pid:10+index,startMs:1}));
 return evaluateHostCapacityV1(policy,host,[],queue,now).decisions;
};

test("the shipped policy declares the lane that admits the elastic request and the charge ceiling the vectors rely on",()=>{
 expect(fullLaneHostPolicyV1.lightLane).toEqual({megabytes:2048,maximumRequestMegabytes:1024});
 expect(shipped.hostCapacity.memory.pressureCharge.maximumBasisPoints).toBe(750);
});

test("every elastic request is granted the largest amount that fits exactly as the independent Python oracle says",()=>{
 fixture.cases.forEach((row,at)=>{
  const decisions=decide(row);
  row.waiters.forEach((entry,index)=>{
   const decision=decisions.find(candidate=>candidate.id===entry.id)!,label=`${row.name}: ${entry.id}`;
   expect(decision.verdict,label).toBe("admit");
   expect(decision.jobs,label).toBe(1);
   expect(decision.reservedMegabytes,label).toBe(expected[at]![index]!);
   expect(decision.reservedMegabytes,label).toBeGreaterThanOrEqual(Math.min(entry.megabytes,(entry as {megabytes:number;minimumMegabytes?:number}).minimumMegabytes??entry.megabytes));
   expect(decision.reservedMegabytes,label).toBeLessThanOrEqual(entry.megabytes);
  });
 });
});

test("the observed root is granted 2533 MB, not 768 MB",()=>{
 expect(decide(fixture.cases[0]!)[0]!.reservedMegabytes).toBe(2533);
});

test("two elastic roots in one round: the earlier takes the spare, the later starts at least at its minimum and neither exceeds its ask",()=>{
 const decisions=decide(fixture.pair as (typeof fixture.cases)[number]),first=decisions.find(row=>row.id==="firstAAAAAAAAAAAAAAAAAAA")!,second=decisions.find(row=>row.id==="secondAAAAAAAAAAAAAAAAAA")!;
 expect(first.reservedMegabytes).toBe(2533);
 expect(second.verdict).toBe("admit");
 expect(second.reservedMegabytes).toBeGreaterThanOrEqual(768);
 expect(second.reservedMegabytes).toBeLessThanOrEqual(2533);
});

test("the gate books the sized amount in the grant, the plan and the bilingual shrunk line, not the ask",async()=>{
 const directory=mkdtempSync(join(realpathSync(tmpdir()),"semio-elastic-")),lines:string[]=[];
 try{
  const host:HostSampleV1={version:1,atMs:Date.now(),platform:"darwin",cores:10,totalMegabytes:fixture.totalMegabytes,availableMegabytes:7037,compressedMegabytes:fixture.compressedMegabytes,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:0,openFiles:1000,openFilesMaximum:245760,attachedImages:null};
  const request:HostRequestV1={id:newHostCapacityIdV1(),operation:"command",priority:"interactive",minimumJobs:1,preferredJobs:1,fixedMegabytes:3978,perJobMegabytes:0,cpuPerJob:1,minimumMegabytes:768};
  const control={signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:async()=>undefined,yieldContinuation:async()=>undefined};
  const seen=await withHostCapacityV1({directory,policy,request,control,environment:{LANG:"en_US.UTF-8"},sample:async()=>({host:{...host,atMs:Date.now()},swappedOutMegabytes:0}),observe:()=>Promise.resolve(600),write:line=>lines.push(line)},async handle=>({reserved:handle.reservedMegabytes,fixed:handle.plan.fixedMegabytes}));
  expect(seen).toEqual({reserved:2533,fixed:2533});
  expect(lines.join("\n")).toContain("2533 of 3978 MB");
 }finally{rmSync(directory,{recursive:true,force:true});}
});
