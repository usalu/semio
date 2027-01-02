/** ⏳️ Contract: the machine publishes who waits for memory, for how much, since when, what each call holds itself meanwhile and whether its caller still runs; the longest waiting first, bounded, schema-valid, without a command line, and which programs stand over each as words of a fixed list; equal to an independent Python reading.
 * @see ../🟦️.ts */
import {expect,test} from "bun:test";
import Ajv from "ajv";
import {spawnSync} from "node:child_process";
import {chmodSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import rules from "../🔣️.json" with {type:"json"};
import type {HostWaiterV1} from "../../📏️decision/🟦️.ts";
import {BUILD_HOST_CAPACITY_POLICY_V1 as policy} from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🎛️control/🟦️.ts";
import {chargedCallRowsV1,createPublishedWaitersSourceV1,joinedReadV1,programWordV1,publishedWaitersProblemsV1,publishedWaitersV1,readProgramLinesV1,waitingCallProgramsV1} from "../🟦️.ts";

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
/** 🧑‍🤝‍🧑️ Forty waiting calls under eight programs each, with the longest word and the longest texts the gate lets through. */
const crowd=(kilobytes:number)=>({...shared,waiters:Array.from({length:40},(_,call)=>waiter("w"+String(call).padStart(2,"0"),10000+call*10+7,500000-call,{label:"x".repeat(48),operation:"o".repeat(80),priority:"p".repeat(32) as never,fixedMegabytes:999999})),rows:Array.from({length:40},(_,call)=>Array.from({length:8},(_,step)=>({...row(10000+call*10+step,step===0?1:10000+call*10+step-1,"repo",1),kilobytes,arguments:"repo stage typecheck"}))).flat()});
const cases=[{...shared,waiters,rows:table},{...shared,waiters,rows:[]},{...shared,evaluation:{headroomMegabytes:812.9,decisions:[]},waiters:[],rows:table},{...shared,waiters:Array.from({length:40},(_,i)=>waiter("w"+String(i).padStart(2,"0"),1000+i,i,{label:"x".repeat(48),operation:"o".repeat(80)})),rows:Array.from({length:40},(_,i)=>row(1000+i,50,"bun",105)).concat(table)},{...shared,waiters:[waiter("z",515,9),waiter("y",505,8)],rows:[["repo","repo --repo /a b cargo -- test -p x"],["zsh","zsh"],["bun","bun /x/🚪️door/📜️script.ts"],["repo","repo ./📜️script.ts a"],["who","who"],["bun","bun -e 1"]].map(([name,line],index)=>({...row(510+index,index===0?1:509+index,name!,3*index+1),arguments:line!}))},crowd(99999*1024),crowd(2**76)];

test("a call is its waiting process with its own starters and children; a server with several calls is not part of one, and a call whose caller is gone says so",()=>{
 expect([...waitingCallProgramsV1(table,102)!.pids].sort()).toEqual([100,101,102]);expect(waitingCallProgramsV1(table,102)!.callerAlive).toBe(true);
 expect([...waitingCallProgramsV1(table,202)!.pids].sort()).toEqual([200,201,202,203]);expect(waitingCallProgramsV1(table,202)!.callerAlive).toBe(false);
 expect([...waitingCallProgramsV1(table,301)!.pids]).toEqual([301]);expect(waitingCallProgramsV1(table,301)!.callerAlive).toBe(true);
 expect(waitingCallProgramsV1(table,999)).toBeUndefined();
});

test("the record names the longest waiting first with what it wants and holds, and never a command line",()=>{
 const record=publishedWaitersV1(cases[0]!);
 expect(record).toMatchObject({count:4,wantedMegabytes:3200,grantableMegabytes:0,measure:"footprint",programs:8,heldMegabytes:355,callerGone:1});
 expect(record.longest[0]).toEqual({operation:"command",priority:"batch",wantedMegabytes:800,leastMegabytes:350,waitingSeconds:14400,reason:"memory",programs:4,heldMegabytes:123,grantMegabytes:0,callerAlive:false,chain:[{word:"bun",megabytes:90},{word:"bun",megabytes:9},{word:"repo",megabytes:4}]});
 expect(record.longest[1]).toMatchObject({label:"workspace:components",priority:"interactive",waitingSeconds:1800,reason:"swap",grantMegabytes:519});
 expect(record.longest[3]).toMatchObject({reason:"unknown",programs:null,heldMegabytes:null,grantMegabytes:null,callerAlive:null});
 expect(JSON.stringify(record)).not.toContain("secret");
});

const ROOT="/Users/maria.muster/Documents/semio/🧰️framework/",LINES:readonly (readonly [name:string,line:string,word:string])[]=[
 ["repo","/Users/maria.muster/.local/repo --repo /Users/maria.muster/semio --language=en cargo --store=shared -- check -p semio-secret --token=abc123","repo-cargo-check"],
 ["repo","repo cargo --store=shared --configuration=release -- nextest --features private","repo-cargo"],
 ["repo","repo ./📜️script.ts dev browser-describe raster --session 7f3a","repo-script"],
 ["repo","repo test-rust my_private_crate::secret::test","repo-test-rust"],
 ["repo","repo zz-private /Users/maria.muster/plan.md","repo"],["repo","","repo"],
 ["bun","/Users/maria.muster/bun "+ROOT+"x/🚪️door/📜️script.ts repo test-rust my_private_crate::secret","door-start"],
 ["bun","bun /Users/maria.muster/semio/.🧬semio/🦑️repo/⚡️cache/implementation/ab12/cd34.loader.js task","door-sealed"],
 ["bun","bun "+ROOT+"📜️script.ts dev mcp stdio os --folder /Users/maria.muster/private","mcp"],
 ["bun","bun /Users/maria.muster/diary.ts","bun"],
 ["zsh","-zsh -c export API_KEY=sk-123; repo cargo check","shell"],["claude","claude --resume 0b1c-maria","agent"],["ChatGPT","ChatGPT","agent"],
 ["maria-tool","maria-tool --password hunter2","other"],["constructor","constructor","other"],["__proto__","x","other"]];
test("a program is one word of the fixed list, and nothing of a command line full of paths, names, sessions and secrets comes out",()=>{
 const words=new Set<string>(rules.Record.properties.longest.items.properties.chain.items.properties.word.enum);
 for(const[name,line,word]of LINES){expect({line,word:programWordV1(name,line,rules.programWords)}).toEqual({line,word});expect(words.has(word)).toBe(true);}
 const rows=LINES.map(([name,line],index)=>({...row(500+index,index===0?1:499+index,name,index+1),arguments:line})),record=publishedWaitersV1({...shared,waiters:[waiter("z",500+LINES.length-1,9),waiter("y",505,8)],rows}),text=JSON.stringify(record);
 expect(record.longest[0]!.chain).toHaveLength(rules.maximumChain);expect(record.longest[1]!.chain!.map(entry=>entry.word)).toEqual(LINES.slice(0,6).map(entry=>entry[2]).reverse());
 for(const piece of LINES.flatMap(([name,line])=>[...line.split(/[\s=/:]+/u),name==="maria-tool"?name:""]).filter(piece=>piece.length>3&&![...words].some(word=>word.includes(piece))))expect(text,piece).not.toContain(piece);
 expect(publishedWaitersProblemsV1(record)).toEqual([]);
});

test("the fullest record keeps every chain within the bound, and a larger one names fewer programs over every call but loses no call",()=>{
 const size=(record:unknown)=>Buffer.byteLength(JSON.stringify(record)),full=publishedWaitersV1(crowd(99999*1024)),over=publishedWaitersV1(crowd(2**76));
 expect(Math.max(...rules.Record.properties.longest.items.properties.chain.items.properties.word.enum.map(word=>word.length))).toBe("repo-stage-typecheck".length);expect(size(full)).toBeGreaterThan(8192);
 for(const record of [full,over]){expect(size(record)).toBeLessThanOrEqual(rules.maximumBytes);expect(publishedWaitersProblemsV1(record)).toEqual([]);expect([record.count,record.longest.length]).toEqual([40,rules.maximumRows]);}
 expect(full.longest.every(call=>call.chain?.length===rules.maximumChain)).toBe(true);
 const kept=over.longest[0]!.chain!.length;expect(kept).toBeGreaterThan(0);expect(kept).toBeLessThan(rules.maximumChain);expect(over.longest.every(call=>call.chain!.length===kept)).toBe(true);
});

test("a process table that hangs is ended after the limit, and the queue is published with the kinds of the programs alone",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"hung-ps-")),program=join(directory,"ps"),mark=join(directory,"pid");
 writeFileSync(program,`#!/bin/sh\ntrap "" TERM INT\necho $$ > "${mark}"\nwhile :; do sleep 1; done\n`);chmodSync(program,0o755);
 try{
  const began=performance.now();expect(await readProgramLinesV1([1,2],{program,milliseconds:800})).toEqual(new Map());expect(performance.now()-began).toBeLessThan(4000);
  const pid=Number(await Bun.file(mark).text());await Bun.sleep(300);expect(()=>process.kill(pid,0)).toThrow();
  const source=createPublishedWaitersSourceV1({origin:"g1-m21",policy,footprint:null,now:()=>NOW,view:async()=>({host,grants:[],waiters}),rows:async()=>table,lines:pids=>readProgramLinesV1(pids,{program,milliseconds:800})});
  await source.refresh();expect(source.latest()).toMatchObject({count:4,programs:8});expect(source.latest()!.longest[0]!.chain!.map(entry=>entry.word)).toEqual(["bun","bun","repo"]);
 }finally{rmSync(directory,{recursive:true,force:true});}
},20000);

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
 const lined:number[]=[];let tables=0,views=0,asked:readonly HostWaiterV1[]=[],broken=false;
 const source=createPublishedWaitersSourceV1({origin:"g1-m21",policy,footprint:null,now:()=>NOW,view:async()=>{views++;return{host,grants:[],waiters:asked};},lines:async pids=>{lined.push(...pids);return new Map([[202,"bun /x/⚡️cache/implementation/1.js secret"],[200,"repo cargo secret"]]);},rows:async()=>{tables++;if(broken)throw Error("no ps");return table;}});
 expect(source.latest()).toBeUndefined();
 await Promise.all([source.refresh(),source.refresh()]);
 expect(views).toBe(1);expect(tables).toBe(0);expect(source.latest()).toMatchObject({count:0,longest:[]});
 asked=waiters;await source.refresh();expect(tables).toBe(1);expect(source.latest()).toMatchObject({count:4,programs:8,measure:"resident"});expect(source.latest()!.longest.every(call=>call.reason!=="unknown")).toBe(true);
 expect(source.latest()!.longest[0]!.chain!.map(entry=>entry.word)).toEqual(["door-sealed","bun","repo-cargo"]);expect(lined.sort((a,b)=>a-b)).toEqual([50,60,100,101,102,200,201,202,300,301]);
 broken=true;await source.refresh();expect(source.latest()).toMatchObject({count:4,programs:null,heldMegabytes:null,measure:null,callerGone:null});
 let runs=0;const read=joinedReadV1(async()=>++runs);expect(await Promise.all([read(),read()])).toEqual([1,1]);expect(await read()).toBe(2);
});

test("compressed and swapped memory counts where the kernel says it, only for the programs of waiting calls; one it cannot read keeps its resident memory",()=>{
 const asked:number[]=[],charged=chargedCallRowsV1(table,[{pid:102},{pid:999}],{footprint:pid=>{asked.push(pid);return pid===101?null:240*1048576;}}),of=(pid:number)=>charged.find(row=>row.pid===pid)!.kilobytes/1024;
 expect(asked.sort()).toEqual([100,101,102]);expect([of(100),of(101),of(102),of(300)]).toEqual([240,12,240,130]);
});
