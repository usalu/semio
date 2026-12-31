/** ⏳️ Contract: the machine publishes who waits for memory, for how much, since when, what each call holds itself meanwhile and whether its caller still runs; the longest waiting first, bounded, schema-valid, without a command line; equal to an independent Python reading.
 * @see ../🟦️.ts */
import {expect,test} from "bun:test";
import Ajv from "ajv";
import {spawnSync} from "node:child_process";
import {join} from "node:path";
import rules from "../🔣️.json" with {type:"json"};
import type {HostWaiterV1} from "../../📏️decision/🟦️.ts";
import {BUILD_HOST_CAPACITY_POLICY_V1 as policy} from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🎛️control/🟦️.ts";
import {chargedCallRowsV1,createPublishedWaitersSourceV1,joinedReadV1,publishedWaitersProblemsV1,publishedWaitersV1,waitingCallProgramsV1} from "../🟦️.ts";

const NOW=1_800_000_000_000,here=join(import.meta.dir,"..");
const row=(pid:number,ppid:number,name:string,megabytes:number)=>({pid,ppid,name,kilobytes:megabytes*1024});
const waiter=(id:string,pid:number,minutes:number,over:Partial<HostWaiterV1["request"]>={}):HostWaiterV1=>({request:{id,operation:"command",priority:"batch",minimumJobs:1,preferredJobs:2,fixedMegabytes:200,perJobMegabytes:300,cpuPerJob:1,...over} as HostWaiterV1["request"],arrivedAtMs:NOW-minutes*60_000,pid,startMs:1});
const table=[row(1,0,"launchd",10),row(50,1,"ChatGPT",900),row(60,50,"zsh",3),
 row(100,60,"bun",10),row(101,100,"bun",12),row(102,101,"bun",110),
 row(200,1,"repo",4),row(201,200,"bun",9),row(202,201,"bun",90),row(203,202,"git",20),
 row(300,1,"bun",130),row(301,300,"bun",100),row(302,300,"bun",70)];
const waiters=[waiter("a",102,5),waiter("b",202,240,{label:"@semio-tech/x:build --secret 1",minimumMegabytes:350}),waiter("c",301,30,{label:"workspace:components",priority:"interactive"}),waiter("d",999,1)];
const host={version:1,atMs:NOW,platform:"darwin",cores:10,totalMegabytes:16384,availableMegabytes:3000,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:2,openFiles:null,openFilesMaximum:null,attachedImages:null,compressedMegabytes:0} as never;
const shared={origin:"g1-m21",grants:[{pid:300,reservedMegabytes:519.4},{pid:7777,reservedMegabytes:640}],evaluation:{headroomMegabytes:-190.5,decisions:[{id:"a",reason:"queue-order" as const},{id:"b",reason:"memory" as const},{id:"c",reason:"swap" as const}]},measure:"footprint" as const,nowMs:NOW};
const cases=[{...shared,waiters,rows:table},{...shared,waiters,rows:[]},{...shared,evaluation:{headroomMegabytes:812.9,decisions:[]},waiters:[],rows:table},{...shared,waiters:Array.from({length:40},(_,i)=>waiter("w"+String(i).padStart(2,"0"),1000+i,i,{label:"x".repeat(48),operation:"o".repeat(80)})),rows:Array.from({length:40},(_,i)=>row(1000+i,50,"bun",105)).concat(table)}];

test("a call is its waiting process with its own starters and children; a server with several calls is not part of one, and a call whose caller is gone says so",()=>{
 expect([...waitingCallProgramsV1(table,102)!.pids].sort()).toEqual([100,101,102]);expect(waitingCallProgramsV1(table,102)!.callerAlive).toBe(true);
 expect([...waitingCallProgramsV1(table,202)!.pids].sort()).toEqual([200,201,202,203]);expect(waitingCallProgramsV1(table,202)!.callerAlive).toBe(false);
 expect([...waitingCallProgramsV1(table,301)!.pids]).toEqual([301]);expect(waitingCallProgramsV1(table,301)!.callerAlive).toBe(true);
 expect(waitingCallProgramsV1(table,999)).toBeUndefined();
});

test("the record names the longest waiting first with what it wants and holds, and never a command line",()=>{
 const record=publishedWaitersV1(cases[0]!);
 expect(record).toMatchObject({count:4,wantedMegabytes:3200,grantableMegabytes:0,measure:"footprint",programs:8,heldMegabytes:355,callerGone:1});
 expect(record.longest[0]).toEqual({operation:"command",priority:"batch",wantedMegabytes:800,leastMegabytes:350,waitingSeconds:14400,reason:"memory",programs:4,heldMegabytes:123,grantMegabytes:0,callerAlive:false});
 expect(record.longest[1]).toMatchObject({label:"workspace:components",priority:"interactive",waitingSeconds:1800,reason:"swap",grantMegabytes:519});
 expect(record.longest[3]).toMatchObject({reason:"unknown",programs:null,heldMegabytes:null,grantMegabytes:null,callerAlive:null});
 expect(JSON.stringify(record)).not.toContain("secret");
});

test("every record equals the independent Python reading, passes the own check and Ajv, and stays within its bound; a stranger is refused",()=>{
 const run=spawnSync("python3",["-I",join(here,"🐍️.py"),join(here,"🔣️.json")],{input:JSON.stringify(cases),encoding:"utf8"}),valid=new Ajv({strict:false}).compile(rules.Record);
 expect(run.status,run.stderr).toBe(0);
 const records=cases.map(entry=>publishedWaitersV1(entry));
 expect<unknown>(JSON.parse(JSON.stringify(records))).toEqual(JSON.parse(run.stdout));
 for(const record of records){expect(publishedWaitersProblemsV1(record)).toEqual([]);expect(valid(record)).toBe(true);}
 expect(records[3]!.count).toBe(40);expect(records[3]!.longest).toHaveLength(rules.maximumRows);
 expect(publishedWaitersProblemsV1({...records[0],command:"x"}).length).toBeGreaterThan(0);
});

test("the process table is read only while somebody waits, a table that cannot be read still leaves the queue published, and overlapping reads are one",async()=>{
 let tables=0,views=0,asked:readonly HostWaiterV1[]=[],broken=false;
 const source=createPublishedWaitersSourceV1({origin:"g1-m21",policy,footprint:null,now:()=>NOW,view:async()=>{views++;return{host,grants:[],waiters:asked};},rows:async()=>{tables++;if(broken)throw Error("no ps");return table;}});
 expect(source.latest()).toBeUndefined();
 await Promise.all([source.refresh(),source.refresh()]);
 expect(views).toBe(1);expect(tables).toBe(0);expect(source.latest()).toMatchObject({count:0,longest:[]});
 asked=waiters;await source.refresh();expect(tables).toBe(1);expect(source.latest()).toMatchObject({count:4,programs:8,measure:"resident"});expect(source.latest()!.longest.every(call=>call.reason!=="unknown")).toBe(true);
 broken=true;await source.refresh();expect(source.latest()).toMatchObject({count:4,programs:null,heldMegabytes:null,measure:null,callerGone:null});
 let runs=0;const read=joinedReadV1(async()=>++runs);expect(await Promise.all([read(),read()])).toEqual([1,1]);expect(await read()).toBe(2);
});

test("compressed and swapped memory counts where the kernel says it, only for the programs of waiting calls; one it cannot read keeps its resident memory",()=>{
 const asked:number[]=[],charged=chargedCallRowsV1(table,[{pid:102},{pid:999}],{footprint:pid=>{asked.push(pid);return pid===101?null:240*1048576;}}),of=(pid:number)=>charged.find(row=>row.pid===pid)!.kilobytes/1024;
 expect(asked.sort()).toEqual([100,101,102]);expect([of(100),of(101),of(102),of(300)]).toEqual([240,12,240,130]);
});
