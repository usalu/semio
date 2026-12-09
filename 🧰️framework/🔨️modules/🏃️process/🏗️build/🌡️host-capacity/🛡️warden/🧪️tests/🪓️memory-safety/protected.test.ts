import {TEST_WARDEN_POLICY_V1} from "../🎛️policy/🟦️.ts";
/** 🛡️ The memory safety law never reaches the MCP server of the agent session or the warden itself: a build below an MCP server is `underService` (a victim from 256 MB), a subject whose own scope holds an MCP server is `service` without `underService` (sheltered at any size), and the signals of a termination exclude the warden and its ancestors.
 * @see ./🟦️.test.ts */
import {expect,test} from "bun:test";
import {grantedWardenSubjectsV1,markWardenSubjectsV1,planWardenSignalsV1,type HostWardenRowV1,type HostWardenSubjectV1} from "../../🟦️.ts";
import {applyHostMemorySafetyV1,decideHostMemorySafetyV1} from "../../🪓️memory-safety/🟦️.ts";

const row=(pid:number,parent:number,command:string):HostWardenRowV1=>({pid,parent,group:pid,memoryKilobytes:1024,stopped:false,elapsedSeconds:100,start:`s${pid}`,command});
const subject=(pid:number,megabytes:number,suspended:boolean):HostWardenSubjectV1=>({id:`p${pid}`,pid,kind:"slice-worker",rank:60,elapsedSeconds:100,megabytes,suspended,suspendedSeconds:suspended?600:0,canSuspend:true,canCancel:true,scope:"tree"});
const rows=[row(1,0,"/sbin/launchd"),row(10,1,"bun semio-os-mcp stdio"),row(20,10,"bun slice-worker build"),row(30,20,"rustc build"),row(40,10,"repo mcp reaper"),row(50,1,"bun slice-worker holds-an-mcp"),row(60,50,"bun repo mcp"),row(70,10,"bun warden")];
const policy=TEST_WARDEN_POLICY_V1,host={totalMegabytes:16384,availableMegabytes:80,swapUsedMegabytes:9500,swapOutMegabytesPerSecond:240,compressedMegabytes:13000,pressure:"critical" as const,swapFreeMegabytes:700,swapVolumeFreeMegabytes:30000};

test("the MCP server, a build whose scope holds one and a small helper below it are never victims; a large build below it is",()=>{
 const marked=markWardenSubjectsV1(rows,[subject(10,900,true),subject(20,4000,true),subject(40,90,true),subject(50,3000,true)],{roots:[],never:[],kinds:[],services:["(?:^|\\s)stdio(?:\\s|$)","(?:^|\\s)mcp(?:\\s|$)"]});
 const byPid=new Map(marked.map(entry=>[entry.pid,entry] as const));
 expect(byPid.get(10)!.underService).toBeUndefined();
 expect(byPid.get(50)!.service).toBe(true);
 expect(byPid.get(50)!.underService).toBeUndefined();
 expect(byPid.get(20)!.underService).toBe(true);
 const verdict=decideHostMemorySafetyV1(policy,host,marked,{swapSustained:true});
 expect(verdict.terminate.map(victim=>victim.id)).toEqual(["p20"]);
 expect(applyHostMemorySafetyV1({level:"danger",calmTicks:0,swapMilliseconds:0,hold:true,trigger:null,actions:[]} as never,verdict,marked).terminated.has("p10")).toBe(false);
});

test("the signals of a termination exclude the warden and its ancestors, so even a subject above the warden never signals it",()=>{
 const exclude=new Set([70,10,1]);
 for(const pid of[10,20,1])expect(planWardenSignalsV1(rows,{pid,scope:"tree"},{roots:[],never:[],kinds:[]} as never,exclude)).not.toContain(70);
 expect(planWardenSignalsV1(rows,{pid:20,scope:"tree"},{roots:[],never:[],kinds:[]} as never,exclude)).toEqual([20,30]);
});

test("infrastructure is never a victim: a danger tick with only infrastructure above the line suspends nothing and ends nothing, and a grant held by the replica daemon, the warden or a graph service makes no subject",()=>{
 const infrastructure=(pid:number,megabytes:number,suspended:boolean):HostWardenSubjectV1=>({...subject(pid,megabytes,suspended),infrastructure:true,lastResort:true,canSuspend:false,canCancel:false});
 for(const trigger of[true,false]){
  const verdict=decideHostMemorySafetyV1(policy,host,[infrastructure(10,2061,false),infrastructure(20,900,true)],{swapSustained:trigger});
  expect(verdict.terminate,"nothing is ended").toEqual([]);expect(verdict.suspend,"nothing is suspended").toEqual([]);
 }
 const mixed=decideHostMemorySafetyV1(policy,host,[infrastructure(10,2061,false),subject(20,900,false)],{swapSustained:true});
 expect(mixed.terminate.map(victim=>victim.id)).toEqual(["p20"]);
 const table=[row(1,0,"/sbin/launchd"),row(31544,1,"sh /Users/dev/Library/Application Support/semio/fleet/entry/boot.sh run"),row(27858,31544,"bun /w/framework/shared-worktree/🔁️replica/🛟️supervisor/🟦️.ts --boot-child run"),row(30,1,"bun /w/repo service host run"),row(40,1,"bun /w/framework/host-capacity/🛡️warden/⌨️main/🟦️.ts"),row(50,1,"bun /w/repo run build")];
 const grants=[27858,30,40,50].map(pid=>({id:`g${pid}`,pid,reservedMegabytes:3584}));
 expect(grantedWardenSubjectsV1(table,[],grants,Date.now()).map(entry=>entry.pid)).toEqual([50]);
});
