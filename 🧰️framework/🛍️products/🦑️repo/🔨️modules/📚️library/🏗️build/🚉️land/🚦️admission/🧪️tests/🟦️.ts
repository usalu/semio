import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync} from "node:fs";
import {dirname,join} from "node:path";
import policy from "../../🔣️.json" with {type:"json"};
import type {LandPolicyV1} from "../../🟦️.ts";
import {landAdmitV1,landAwaitAdmissionV1,landEtaMsV1,landFixedWindowV1,landReadClosureV1,landRunningReadsV1,type LandAdmissionInputV1,type LandRunningV1,type LandVerdictV1} from "../🟦️.ts";

const limits=policy as unknown as LandPolicyV1,rule=policy.cadence;
const at=(hour:number,minute:number,second=0)=>Date.UTC(2026,10,27,hour,minute,second);
const op=(id:string,closure:readonly string[],etaMs:number|null=null):LandRunningV1=>({id,command:"graph read "+id,closure:new Set(closure),etaMs});
const input=(over:Partial<LandAdmissionInputV1>):LandAdmissionInputV1=>({paths:{closure:[],fixed:[]},nowMs:at(12,3),beginMs:at(12,3),waitedMs:0,offsetMinutes:0,running:[],...over});

test("a path of no class lands at any time; a fixed path needs the window, a landing that began inside it may finish in the overrun",()=>{
 expect(landAdmitV1(input({nowMs:at(12,37)}),limits)).toEqual({open:true,reason:"free",nextMs:null,next:"",waiting:[]});
 const fixed={closure:[],fixed:["package.json"]};
 for(const [minute,open,next] of [[0,true,""],[4,true,""],[5,false,"12:15"],[14,false,"12:15"],[15,true,""],[19,true,""],[20,false,"12:30"],[37,false,"12:45"],[59,false,"13:00"]] as const){
  const verdict=landAdmitV1(input({paths:fixed,nowMs:at(12,minute),beginMs:at(12,minute)}),limits);
  expect(verdict.open,"minute "+minute).toBe(open);expect(verdict.next,"minute "+minute).toBe(next);
  if(!open)expect(verdict.nextMs).toBe(at(Number(next.slice(0,2)),Number(next.slice(3))));
 }
 expect(landAdmitV1(input({paths:fixed,nowMs:at(12,9),beginMs:at(12,3)}),limits)).toMatchObject({open:true,reason:"overrun"});
 expect(landAdmitV1(input({paths:fixed,nowMs:at(12,12),beginMs:at(12,3)}),limits)).toMatchObject({open:false,next:"12:15"});
 expect(landAdmitV1(input({paths:fixed,nowMs:at(12,16),beginMs:at(12,3)}),limits)).toMatchObject({open:true,reason:"window"});
 expect(landAdmitV1(input({paths:fixed,nowMs:at(12,20),beginMs:at(12,6)}),limits)).toMatchObject({open:false});
 expect(landAdmitV1(input({paths:fixed,nowMs:at(12,36),beginMs:at(12,30)}),limits)).toMatchObject({open:true,reason:"overrun"});
 expect(landAdmitV1(input({paths:fixed,nowMs:at(12,41),beginMs:at(12,30)}),limits)).toMatchObject({open:false,next:"12:45"});
 expect(landFixedWindowV1(at(12,3),at(12,3),0,limits)).toEqual({open:true,reason:"window",nextMs:at(12,3)});
});

test("the clock is local: the same instant is another phase for another offset",()=>{
 const fixed={closure:[],fixed:["package.json"]};
 expect(landAdmitV1(input({paths:fixed,nowMs:at(12,7),beginMs:at(12,7),offsetMinutes:330}),limits)).toMatchObject({open:false,next:"17:45"});
 expect(landAdmitV1(input({paths:fixed,nowMs:at(12,7),beginMs:at(12,7),offsetMinutes:-487}),limits)).toMatchObject({open:true,reason:"window"});
 expect(landAdmitV1(input({paths:fixed,nowMs:at(12,7),beginMs:at(12,7),offsetMinutes:-480}),limits)).toMatchObject({open:false,next:"04:15"});
});

test("a closure path waits only for a running operation that has it in its closure, names it with its expected end, and is admitted when the operation ends or the maximum wait passed",()=>{
 const paths={closure:["a.ts","b.ts"],fixed:[]},eta=at(12,40);
 const free=landAdmitV1(input({paths,running:[op("pid 9",["z.ts"])],nowMs:at(12,37)}),limits);
 expect(free).toEqual({open:true,reason:"disjoint",nextMs:null,next:"",waiting:[]});
 const held=landAdmitV1(input({paths,running:[op("pid 9",["z.ts"]),op("pid 7",["b.ts","a.ts","y.ts"],eta)],nowMs:at(12,37)}),limits);
 expect(held).toEqual({open:false,reason:"busy",nextMs:at(12,37)+rule.closure.pollSeconds*1000,next:"",waiting:[{id:"pid 7",command:"graph read pid 7",paths:2,etaMs:eta}]});
 expect(landAdmitV1(input({paths,running:[],nowMs:at(12,38),waitedMs:60000}),limits)).toMatchObject({open:true,reason:"safe-point"});
 const longest=rule.closure.maximumWaitMinutes*60000;
 expect(landAdmitV1(input({paths,running:[op("pid 7",["a.ts"])],nowMs:at(12,50),waitedMs:longest-1000}),limits)).toMatchObject({open:false,nextMs:at(12,50)+1000});
 expect(landAdmitV1(input({paths,running:[op("pid 7",["a.ts"])],nowMs:at(12,50),waitedMs:longest}),limits)).toMatchObject({open:true,reason:"maximum-wait",waiting:[{id:"pid 7"}]});
 expect(landAdmitV1(input({paths:{closure:["a.ts"],fixed:["package.json"]},running:[op("pid 7",["a.ts"])],nowMs:at(12,37)}),limits)).toMatchObject({open:false,reason:"busy",next:"12:45",nextMs:at(12,37)+30000});
});

test("when the running operations cannot be read a closure path follows the fixed window",()=>{
 const paths={closure:["a.ts"],fixed:[]};
 expect(landAdmitV1(input({paths,running:undefined,nowMs:at(12,37)}),limits)).toEqual({open:false,reason:"closed",nextMs:at(12,45),next:"12:45",waiting:[]});
 expect(landAdmitV1(input({paths,running:undefined,nowMs:at(12,2)}),limits)).toMatchObject({open:true,reason:"window"});
});

test("the expected end of an operation is its start plus the elapsed time per unit done times the units left",()=>{
 expect(landEtaMsV1(1000,50,200,2000)).toBe(5000);
 expect(landEtaMsV1(1000,0,200,2000)).toBeNull();expect(landEtaMsV1(1000,10,0,2000)).toBeNull();expect(landEtaMsV1(2000,10,20,2000)).toBeNull();
 expect(landEtaMsV1(1000,200,200,2000)).toBe(2000);
});

test("the wait loop judges again at the verdict's own time, never sleeping longer than a minute, reports each wait and returns the first closed verdict with noWait",async()=>{
 let clock=at(12,37);const slept:number[]=[],reported:string[]=[];let judged=0,begun=0;
 const verdicts:LandVerdictV1[]=[{open:false,reason:"busy",nextMs:clock+30000,next:"",waiting:[]},{open:false,reason:"closed",nextMs:clock+30000+600000,next:"12:45",waiting:[]},{open:true,reason:"safe-point",nextMs:null,next:"",waiting:[]}];
 const ports={judge:async()=>verdicts[Math.min(judged++,2)]!,now:()=>clock,sleep:async(milliseconds:number)=>{slept.push(milliseconds);clock+=milliseconds;},noWait:false,guard:()=>{},begin:()=>{begun++;},report:(row:LandVerdictV1)=>{reported.push(row.reason);}};
 const verdict=await landAwaitAdmissionV1(ports);
 expect(verdict.open).toBe(true);expect(slept).toEqual([30000,60000]);expect(reported).toEqual(["busy","closed"]);expect(begun).toBe(1);
 judged=0;slept.length=0;
 const quick=await landAwaitAdmissionV1({...ports,noWait:true});
 expect(quick.open).toBe(false);expect(slept).toEqual([]);expect(begun).toBe(1);
 let guarded=0;judged=0;
 await expect(landAwaitAdmissionV1({...ports,guard:()=>{if(++guarded>1)throw Error("cancelled");}})).rejects.toThrow("cancelled");
});

test("the reader of running operations lists the live holders of the graph door with the closure of the code a read runs and an estimated end; none is an empty list, a fault is unknown",async()=>{
 const holder=(pid:number,startedMs:number)=>({pid,command:"graph.ts read",startedMs});
 const closure=new Set(["x/a.ts"]);
 const rows=await landRunningReadsV1("/live",{door:"/door",now:()=>5000,closure:()=>closure,read:directory=>{expect(directory).toBe("/door");return [{holder:holder(7,1000),progress:{done:10,total:40}},{holder:holder(8,2000)},{}];}});
 expect(rows).toEqual([{id:"pid 7",command:"graph.ts read",closure,etaMs:5000+4000*30/10},{id:"pid 8",command:"graph.ts read",closure,etaMs:null}]);
 expect(await landRunningReadsV1("/live",{door:"/door",read:()=>[],closure:()=>closure})).toEqual([]);
 expect(await landRunningReadsV1("/live",{door:"/door",read:()=>{throw Error("gone");}})).toBeUndefined();
 expect(await landRunningReadsV1("/live",{door:"/door",read:()=>[{holder:holder(7,1)}],closure:()=>{throw Error("no closure");}})).toBeUndefined();
});

test("the closure of a graph read is the repository-relative import closure of the read entries: it holds the custody and the host, no landing code and no text catalogue",()=>{
 let root=import.meta.dir;while(!existsSync(join(root,"MODULE.bazel"))&&dirname(root)!==root)root=dirname(root);
 const closure=landReadClosureV1(root),B="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/";
 expect(closure.has(B+"🕸️graph/🛑️custody/🟦️.ts")).toBe(true);expect(closure.has(B+"🕸️graph/🕰️host/🟦️.ts")).toBe(true);
 expect([...closure].some(path=>path.startsWith(B+"🚉️land/"))).toBe(false);expect([...closure].some(path=>path.includes("/📖️texts/"))).toBe(false);
 expect([...closure].every(path=>path.startsWith("🧰️framework/"))).toBe(true);expect(closure.size).toBeGreaterThan(100);
});

const mulberry=(seed:number)=>()=>{seed|=0;seed=seed+0x6D2B79F5|0;let value=Math.imul(seed^seed>>>15,1|seed);value=value+Math.imul(value^value>>>7,61|value)^value;return((value^value>>>14)>>>0)/4294967296;};

test("the admission decision equals the independent CPython oracle on 600 seeded cases",()=>{
 const python=spawnSync("python3",["--version"],{encoding:"utf8"});
 if(python.status!==0)return;
 const random=mulberry(1127),pick=<T,>(rows:readonly T[]):T=>rows[Math.floor(random()*rows.length)]!,pool=["a.ts","b.ts","c.ts","d.ts","e.ts","f.ts"];
 const subset=():string[]=>pool.filter(()=>random()<0.35);
 const cases=Array.from({length:600},()=>{
  const nowMs=Date.UTC(2026,10,27,0,0,0)+Math.floor(random()*86400000*3),beginMs=nowMs-Math.floor(random()*40*60000),offset=pick([-480,-300,0,60,330,345,540]),waitedMs=random()<0.4?0:Math.floor(random()*20*60000);
  const closureIn=subset(),fixedIn=pool.filter(path=>!closureIn.includes(path)&&random()<0.25),running=random()<0.15?null:Array.from({length:Math.floor(random()*4)},(_,index)=>({id:"pid "+index,command:"read "+index,closure:subset(),etaMs:random()<0.5?null:nowMs+Math.floor(random()*600000)}));
  return {closure:closureIn,fixed:fixedIn,nowMs,beginMs,waitedMs,offset,running};
 });
 const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️oracle.py")],{input:JSON.stringify({rule:{every:rule.fixed.everyMinutes,window:rule.fixed.windowMinutes,overrun:rule.fixed.overrunMinutes,poll:rule.closure.pollSeconds,longest:rule.closure.maximumWaitMinutes},cases}),encoding:"utf8",maxBuffer:64*1024*1024});
  expect(run.status,run.stderr).toBe(0);
  const expected=JSON.parse(run.stdout) as readonly LandVerdictV1[];
  let opened=0,closed=0,waited=0;
  cases.forEach((row,index)=>{
   const running=row.running===null?undefined:row.running.map(item=>({id:item.id,command:item.command,closure:new Set(item.closure),etaMs:item.etaMs})),verdict=landAdmitV1({paths:{closure:row.closure,fixed:row.fixed},nowMs:row.nowMs,beginMs:row.beginMs,waitedMs:row.waitedMs,offsetMinutes:row.offset,running},limits);
   const reference=expected[index]!;
   expect(verdict,JSON.stringify(row)).toEqual(reference);
   if(verdict.open)opened++;else closed++;if(verdict.waiting.length)waited++;
  });
expect(opened).toBeGreaterThan(60);expect(closed).toBeGreaterThan(60);expect(waited).toBeGreaterThan(30);
});

test("land status reports active reads independently of graph import resolution",async()=>{
 const {runLandCliV1}=await import("../../⌨️command/🟦️.ts");
 const {default:fixture}=await import("./status-holders.json");
 const {buildGraphPathV1}=await import("../../../🕸️graph/📜️contract/🟦️.ts");
 const {CUSTODY_POLICY_V1}=await import("../../../🕸️graph/🕰️generations/🔐️custody/🟨️.mjs");
 const expected=join(dirname(buildGraphPathV1(import.meta.dir)),"generations",CUSTODY_POLICY_V1.directory);
 const read=(door:string)=>door===expected?fixture.rows:[],now=()=>fixture.now;
 let resolved=0;
 const closure=():never=>{resolved++;throw Error("unavailable source graph");};
 const lines:string[]=[];
 expect(await runLandCliV1(import.meta.dir,["--language=en","--json","status"],{},line=>lines.push(line),{reads:{read,now,closure}})).toBe(0);
 expect(JSON.parse(lines[0]!).reads).toEqual(fixture.reads);
 expect(resolved).toBe(0);
});

test("the land reader distinguishes an absent door from an unreadable board",async()=>{
 const {landReadSummariesV1}=await import("../🟦️.ts");
 expect(await landReadSummariesV1(import.meta.dir,{door:join(import.meta.dir,"absent")})).toEqual([]);
 expect(await landReadSummariesV1(import.meta.dir,{door:join(import.meta.dir,"status-holders.json")})).toBeUndefined();
});
