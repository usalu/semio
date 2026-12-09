import {TEST_WARDEN_POLICY_V1} from "../🎛️policy/🟦️.ts";
import {TEST_WARDEN_INPUT_V1} from "../🎛️policy/🟦️.ts";
/** 🏷️ Contract: a pause that proved ineffective is remembered by the role of the subject (kind and owner), so the respawn of a slice worker under another pid meets the backoff, and a swap that is not ours (managed share below the law's 25 %) pauses nothing, exactly as it ends nothing. The vector is the journal of run 15: 786 signals, five respawned roots, 1822 MB of ours in 14705 MB of swap and compressed memory.
 * @see ../../🔁️loop/🟦️.ts `withHistory`, ../../🪓️memory-safety/🟦️.ts `decideHostMemorySafetyV1` */
import {expect,test} from "bun:test";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {wardenPauseRoleKeyV1,wardenPauseBackoffV1,type HostWardenHostV1,type HostWardenRowV1,type HostWardenSubjectV1,type HostWardenTablesV1} from "../../🟦️.ts";
import {runHostWardenLoopV1} from "../../🔁️loop/🟦️.ts";
import {decideHostMemorySafetyV1} from "../../🪓️memory-safety/🟦️.ts";
import {compressedOwnedV1} from "../../🌊️pressure/🟦️.ts";
import vector from "./🔣️.json";

const policy=TEST_WARDEN_POLICY_V1,host=vector.host as unknown as HostWardenHostV1;
const respawn=(pid:number,nonresident:number):HostWardenSubjectV1=>({...vector.worker,id:`${pid}.hash${pid}`,pid,nonresidentMegabytes:nonresident}) as unknown as HostWardenSubjectV1;

test("every respawned root of the journal has the one role key, another owner or kind has its own",()=>{
 const keys=new Set(vector.roots.map(pid=>wardenPauseRoleKeyV1(respawn(pid,vector.ownedMegabytes.journal))));
 expect([...keys]).toEqual(["slice-worker|repo run activate-bim-react-prototype"]);
 expect(wardenPauseRoleKeyV1({...respawn(1,0),owner:"other"})).not.toBe([...keys][0]);
 expect(wardenPauseRoleKeyV1({...respawn(1,0),kind:"local-unit"})).not.toBe([...keys][0]);
 expect(wardenPauseRoleKeyV1({kind:"k"})).toBe("k|");
});

test("with 1822 MB of 14705 MB ours (12 %, below the managed share) the journal's host pauses nothing and ends nothing, five respawns alike",()=>{
 const subjects=vector.roots.map(pid=>respawn(pid,vector.ownedMegabytes.journal));
 for(const subject of subjects){
  const safety=decideHostMemorySafetyV1(policy,host,[subject],{swapSustained:true,pending:new Map()});
  expect(safety.suspend,String(subject.pid)).toEqual([]);
  expect(safety.terminate,String(subject.pid)).toEqual([]);
 }
});

test("the same host with 4000 MB of ours (27 %, above the managed share) still acts on the critical worker",()=>{
 const safety=decideHostMemorySafetyV1(policy,host,[respawn(65100,vector.ownedMegabytes.ours)],{swapSustained:true,pending:new Map()});
 expect(safety.suspend.length+safety.terminate.length).toBeGreaterThan(0);
});

const tables:HostWardenTablesV1={roots:["^/fake/root"],never:[],kinds:[{name:"slice-worker",rank:60,pattern:"^/fake/slice",actions:["suspend","cancel"],signal:"SIGKILL",scope:"tree",capCritical:true}]};
const row=(pid:number,stopped:boolean):HostWardenRowV1=>({pid,parent:2,group:pid,memoryKilobytes:vector.ownedMegabytes.journal*1024,stopped,elapsedSeconds:600,start:`start-${pid}`,command:"/fake/slice worker"});

/** 🔁️ The loop with a scripted host: the worker of the journal's role is paused, the pause does not halve the swap-out rate, the loop resumes it and backs the role off; the pool then respawns the role under new pids and each respawn is left alone for the backoff, and paused again once the backoff has run out.
 * @see ../../🔁️loop/🟦️.ts `withHistory` */
const scripted=async(backoffPerMegabytePerSecond:number):Promise<readonly string[]>=>{
 const base=mkdtempSync(join(tmpdir(),"warden-role-")),signals:string[]=[],stopped=new Set<number>(),pids=vector.roots.slice(0,4);
 let clock=1_800_000_000_000,current=pids[0]!,tick=0,spawned=0;
 try{
  await runHostWardenLoopV1({...TEST_WARDEN_INPUT_V1,maxTicks:40,code:"role-backoff",workspaces:[],tables,platform:"linux",
   policy:{...TEST_WARDEN_POLICY_V1,calmMilliseconds:1,tightMilliseconds:1,victimMinimumMegabytes:0,victimDeficitBasisPoints:0,resumeCalmSeconds:0,pauseBackoffMillisecondsPerMegabytePerSecond:backoffPerMegabytePerSecond},
   ports:{directory:join(base,"warden"),now:()=>clock,write:()=>undefined,mode:()=>"enforce",sample:async()=>vector.host as unknown as HostWardenHostV1,
    table:async()=>[{pid:2,parent:1,group:2,memoryKilobytes:1024,stopped:false,elapsedSeconds:900,start:"root",command:"/fake/root run"},row(current,stopped.has(current))],
    signal:(pid,name)=>{signals.push(`${tick}:${name}:${pid}`);if(name==="SIGSTOP")stopped.add(pid);else stopped.delete(pid);},
    sleep:async milliseconds=>{
     tick++;clock+=milliseconds;
     if(tick===30)clock+=vector.host.swapOutMegabytesPerSecond*backoffPerMegabytePerSecond+1;
     if((tick%10===0)&&spawned<pids.length-1){stopped.delete(current);current=pids[++spawned]!;}
    }}});
 }finally{rmSync(base,{recursive:true,force:true});}
 return signals;
};
const stopped=(signals:readonly string[])=>signals.filter(entry=>entry.split(":")[1]==="SIGSTOP").map(entry=>Number(entry.split(":")[2]));

test("the loop refuses the pause of the second and third respawn of a role during its backoff, and pauses the fourth once the backoff has run out",async()=>{
 const signals=await scripted(1000);
 expect(stopped(signals),signals.join(" ")).toEqual([vector.roots[0],vector.roots[3]]);
 expect(signals.some(entry=>entry.split(":")[1]==="SIGCONT"&&entry.endsWith(":"+vector.roots[0])),"the ineffective pause was ended").toBe(true);
});

test("without a backoff every respawn is paused again (the control: the refusal above comes from the role backoff)",async()=>{
 const signals=await scripted(0);
 expect(stopped(signals),signals.join(" ")).toEqual(expect.arrayContaining([vector.roots[1],vector.roots[2]]));
});

test("a role that keeps failing is backed off twice as long each time and never beyond the maximum, from the journal's churn of 300 MB/s",()=>{
 const base=Math.ceil(vector.host.swapOutMegabytesPerSecond*policy.pauseBackoffMillisecondsPerMegabytePerSecond);
 expect([1,2,3,4].map(strike=>wardenPauseBackoffV1(policy,base,strike))).toEqual([base,base*2,base*4,base*8]);
 expect(wardenPauseBackoffV1(policy,base,40)).toBe(policy.pauseBackoffMaximumMilliseconds);
 expect(wardenPauseBackoffV1(policy,base,0)).toBe(base);
});

test("the ownership of the compression compares the same quantity on both sides: ours compressed or swapped out against all compressed plus swapped (run 16, 15:20)",()=>{
 const at=(owned:number|null)=>({...host,compressedMegabytes:5785,swapUsedMegabytes:8534,...owned===null?{}:{compressedOwnedMegabytes:owned}}) as HostWardenHostV1;
 expect(compressedOwnedV1(policy,at(1981))).toBe(false);
 expect(compressedOwnedV1(policy,at(3580))).toBe(true);
 expect(compressedOwnedV1(policy,at(3579))).toBe(false);
 expect(compressedOwnedV1(policy,at(4300))).toBe(true);
 expect(compressedOwnedV1(policy,at(null))).toBe(true);
});
