/** 🪑️ Contract: admission derives its room from one source, the kernel's available memory (less the floor and what our own grants reserved and do not yet hold); the warden's foreign footprint (compressed, swapped and file-backed pages included) is a guard signal and is never subtracted a second time, so a host that shows 3 to 6 GB available never reads as minus 8 GB spare. Unmanaged memory, headroom, binding limit and every verdict equal an independent Python oracle, and the gate admits a request that fits the available memory while the warden reports 12 GB foreign.
 * @see ./🐍️.py
 * @see ./🧫️fixtures/🔣️.json
 * @see ../../📏️decision/🟦️.ts (`withUnmanagedHostV1`) */
import {afterAll,expect,test} from "bun:test";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {evaluateHostCapacityV1,newHostCapacityIdV1,readHostCapacityPolicyV1,withHostCapacityV1,withUnmanagedHostV1,type HostGrantV1,type HostSampleV1,type HostWaiterV1} from "../../🟦️.ts";
import type {HostWardenStateV1} from "../../🛡️warden/🟦️.ts";
import {pinnedBuildPolicyV1 as buildPolicy,pinnedPolicyFileV1} from "../📌️policy/🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json";

type Row={unmanaged:number;headroom:number;binding:"budget"|"available";admits:boolean[]};
const python=testPythonV1()??Bun.which("python3")??"python3",oracle=fileURLToPath(new URL("./🐍️.py",import.meta.url));
const expected=(()=>{const done=Bun.spawnSync([python,"-I",oracle],{env:{...process.env,POLICY:pinnedPolicyFileV1()}});if(done.exitCode!==0)throw Error(new TextDecoder().decode(done.stderr));return JSON.parse(new TextDecoder().decode(done.stdout)) as Row[];})();
const policy=readHostCapacityPolicyV1((buildPolicy as unknown as {hostCapacity:unknown}).hostCapacity),now=1000000000;
const hostOf=(total:number,available:number):HostSampleV1=>({version:1,atMs:now,platform:"darwin",cores:fixture.host.cores,totalMegabytes:total,availableMegabytes:available,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:fixture.host.load,openFiles:1000,openFilesMaximum:245760,attachedImages:null});
const ledgerOf=(rows:number[][]):HostGrantV1[]=>rows.map(([reserved,observed],at)=>({id:`grant${at}xxxxxxxx`,operation:"command",jobs:1,cpu:1,reservedMegabytes:reserved!,admittedAtMs:now-fixture.grantAgeSeconds*1000,observedMegabytes:observed!,priority:"batch",pid:1,startMs:1,bootAtMs:0}));
const waiterOf=(megabytes:number,at:number):HostWaiterV1=>({request:{id:`request${at}xxxxxx`,operation:"command",priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:megabytes,perJobMegabytes:0,cpuPerJob:1},arrivedAtMs:now-1000,pid:1,startMs:1});

test("unmanaged memory, headroom, binding limit and every verdict equal the independent Python oracle, whatever the warden measured as foreign",()=>{
 fixture.cases.forEach((row,index)=>{
  const ledger=ledgerOf(row.grants),host=withUnmanagedHostV1(hostOf(row.totalMegabytes,row.availableMegabytes),ledger),want=expected[index]!;
  const room=evaluateHostCapacityV1(policy,host,ledger,[],now);
  expect(room.unmanagedMegabytes,row.name).toBe(want.unmanaged);
  expect(room.headroomMegabytes,row.name).toBe(want.headroom);
  expect(room.binding,row.name).toBe(want.binding);
  row.requests.forEach((megabytes,at)=>{
   const verdict=evaluateHostCapacityV1(policy,host,ledger,[waiterOf(megabytes,at)],now).decisions[0]!.verdict;
   expect(verdict==="admit",`${row.name}: ${megabytes} MB`).toBe(want.admits[at]!);
  });
 });
});

test("the live stall: with 6930 MB available the headroom is positive and a request that fits runs, where subtracting 12671 MB of foreign footprint made it minus 7454 MB",()=>{
 const live=fixture.cases[0]!,want=expected[0]!;
 expect(want.headroom).toBeGreaterThan(0);
 expect(fixture.cases[1]!.foreignMegabytes).toBe(0);
 expect(expected[1]).toEqual(want);
 expect(live.foreignMegabytes).toBeGreaterThan(live.totalMegabytes-live.availableMegabytes);
});

const roots:string[]=[];
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});

test("the gate admits a 2000 MB request on a host with 6930 MB available although the warden reports 12671 MB foreign",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"hc-foreign-"));roots.push(directory);
 const host=hostOf(16384,6930),warden=():HostWardenStateV1=>({version:1,atMs:Date.now(),pid:1,startMs:1,mode:"enforce",code:"c",level:"calm",hold:false,trigger:null,host:{totalMegabytes:16384,availableMegabytes:6930,swapUsedMegabytes:12062,swapOutMegabytesPerSecond:0,compressedMegabytes:3851,pressure:"normal",swapFreeMegabytes:1249},foreign:{megabytes:12671,processes:496,heavy:1},grants:{count:0,megabytes:0}} as unknown as HostWardenStateV1);
 const ran:string[]=[];
 await withHostCapacityV1({directory,policy:{...policy,wait:{...policy.wait,pollMilliseconds:10,progressMilliseconds:20,heartbeatMilliseconds:20,sampleMaximumAgeMilliseconds:0,lockStaleMilliseconds:2000}},request:{id:newHostCapacityIdV1(),operation:"command",priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:2000,perJobMegabytes:0,cpuPerJob:1},control:{signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:async()=>undefined,yieldContinuation:async()=>undefined},environment:{LANG:"en_US.UTF-8"},write:()=>undefined,sample:async()=>({host:{...host,atMs:Date.now()},swappedOutMegabytes:0}),warden,immediate:true} as never,async()=>{ran.push("admitted");});
 expect(ran).toEqual(["admitted"]);
},30000);
