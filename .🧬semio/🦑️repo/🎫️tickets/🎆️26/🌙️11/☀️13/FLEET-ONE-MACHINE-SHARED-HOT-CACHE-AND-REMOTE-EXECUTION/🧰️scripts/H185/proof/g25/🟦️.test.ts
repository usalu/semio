import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {readHostCapacityPolicyV1} from "../g10/🟦️.ts";
import {holderStartV1,hostBootAtV1,prepare,sweepHostGrantsV1} from "../g7/🟦️.ts";
import {ownProcessIdentityV1} from "../../../../../../../../../../../🧰️framework/🔨️modules/🏃️process/🔖️identity/🟦️.ts";
import {HOST_WARDEN_POLICY_V1,type HostWardenHostV1,type HostWardenPolicyV1,type HostWardenRowV1} from "../g16/🟦️.ts";
import {runHostWardenLoopV1,type HostWardenPortsV1} from "../g15/🟦️.ts";
import policyFixture from "../../../../../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🧫️fixtures/🔣️.json";

/** 🧹️ Contract: a grant whose holder no longer exists (pid and start time name another process, or no process) is reclaimed by the periodic sweep of the warden without anyone evaluating admission, within `grantSweepSeconds`; the holder of a record written for another pid is that pid AND its start time.
 * @see ../../🔁️loop/🟦️.ts the sweep port, ../../🧬️schema/🔣️.json `grantSweepSeconds` */
const scratch:string[]=[],capacity=readHostCapacityPolicyV1(policyFixture.policy);
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const directoryOf=():string=>{const directory=mkdtempSync(join(tmpdir(),"warden-sweep-"));scratch.push(directory);prepare(directory);return directory;};

test("the sweep removes the grant of a dead holder and of a reused pid (same pid, another start time) and keeps the live holder, with nobody evaluating admission",()=>{
 const directory=directoryOf(),now=Date.now(),boot=hostBootAtV1(directory,now),own=ownProcessIdentityV1(),dead=spawnSync(process.execPath,["--eval","0"]);
 expect(dead.status).toBe(0);
 const add=(id:string,pid:number,startMs:number):string=>{
  const path=join(directory,"grants",`${id}.json`);
  writeFileSync(path,JSON.stringify({id,operation:"exec",jobs:1,cpu:1,reservedMegabytes:512,admittedAtMs:now-60_000,observedMegabytes:null,pid,startMs,bootAtMs:boot}));
  const at=now/1000;utimesSync(path,at,at);return path;
 };
 const live=add("live",process.pid,own.startMs),reused=add("reused",process.pid,own.startMs-360_000),gone=add("gone",dead.pid!,own.startMs);
 expect(sweepHostGrantsV1(directory,now,capacity)).toBe(2);
 expect(existsSync(live)).toBe(true);expect(existsSync(reused)).toBe(false);expect(existsSync(gone)).toBe(false);
 expect(sweepHostGrantsV1(directory,now,capacity),"nothing left to reclaim").toBe(0);
});

test("a record written for another process carries that process's start time; a pid the table cannot name carries none",()=>{
 const child=Bun.spawn([process.execPath,"-e","setTimeout(()=>{},5000)"],{stdout:"ignore",stderr:"ignore"});
 try{
  const start=holderStartV1(child.pid);
  expect(start.startMs).toBeGreaterThan(0);expect(Math.abs(start.startMs!-Date.now())).toBeLessThan(60_000);
  expect(holderStartV1(process.pid)).toEqual({startMs:ownProcessIdentityV1().startMs});
 }finally{child.kill();}
 const dead=spawnSync(process.execPath,["--eval","0"]);expect(holderStartV1(dead.pid!)).toEqual({});
});

test("the warden loop sweeps once at start and then every grantSweepSeconds, never more often",async()=>{
 let clock=1_000_000;const swept:number[]=[],written:string[]=[],directory=directoryOf();mkdirSync(join(directory,"warden"),{recursive:true});
 const host:HostWardenHostV1={totalMegabytes:16384,availableMegabytes:9000,swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,compressedMegabytes:0,pressure:"normal",swapFreeMegabytes:4096,swapVolumeFreeMegabytes:50000};
 const table:readonly HostWardenRowV1[]=[{pid:1,parent:0,group:1,memoryKilobytes:1000,stopped:false,elapsedSeconds:9999,start:"S1",command:"/sbin/launchd"}];
 const ports:HostWardenPortsV1={directory:join(directory,"warden"),now:()=>clock,write:line=>written.push(line),mode:()=>"observe",sample:async()=>host,table:async()=>table,signal:()=>{},sleep:async()=>{clock+=10_000;}};
 const policy:HostWardenPolicyV1={...HOST_WARDEN_POLICY_V1,grantSweepSeconds:30};
 await runHostWardenLoopV1({ports,policy,tables:{roots:["^/never"],never:[],kinds:[]},maxTicks:8,code:"sweep",reclaim:now=>{swept.push(now);return swept.length===1?3:0;}});
 expect(swept).toEqual([1_000_000,1_030_000,1_060_000]);
 expect(written.some(line=>line.includes("reclaimed 3 grant(s)")),"the notice in English").toBe(true);
 expect(written.some(line=>line.includes("3 Zusage(n)")),"and in German").toBe(true);
});
