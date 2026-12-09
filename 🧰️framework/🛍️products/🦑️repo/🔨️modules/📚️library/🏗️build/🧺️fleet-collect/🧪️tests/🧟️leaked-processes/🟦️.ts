/** 🧟️ Contract: the signed `leaked-processes` class of `repo fleet collect` ends only trees of repository work (the subjects of the host warden) whose owner is gone, is part of the routine classes, answers the same table as an independent Python oracle, and never signals a process its real port cannot pin by pid and creation time.
 * @see ../../🧹️leaked-processes/🟦️.ts */
import{expect,test}from"bun:test";
import{spawn,spawnSync}from"node:child_process";
import{join}from"node:path";
import{FLEET_COLLECT_CLASSES_V1,FLEET_COLLECT_POLICY_V1 as P,createFleetCollectRequestV1}from"../../🟦️.ts";
import{collectLeakedProcessesV1,decideLeakedProcessV1,leakedProcessOrphanedV1,scanLeakedProcessesV1,type LeakedProcessFactsV1,type LeakedProcessPortsV1}from"../../🧹️leaked-processes/🟦️.ts";
import{realFleetCollectorsV1,realLeakedProcessPortsV1}from"../../🔌️real/🟦️.ts";
import{parseWardenProcessTableV1}from"../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🟦️.ts";
import{readProcessStartV1}from"../../../../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts";
import vectors from"../🧫️fixtures/leaked-processes.json"with{type:"json"};

const SCHEMA=join(import.meta.dir,"..","..","🧬️schema","🔣️.json"),ORACLE=join(import.meta.dir,"..","🐍️.py");
const oracle=(work:Record<string,unknown>):{processes:{action:string;reason:string}[];orphans:boolean[]}=>{
 const run=spawnSync("python3",["-I",ORACLE,SCHEMA],{input:JSON.stringify(work),encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 return JSON.parse(run.stdout);
};
const world=(table:string,options:Readonly<{self?:readonly number[];grants?:readonly number[]|null;unidentified?:readonly number[];terminate?:(pid:number)=>boolean;queue?:ReadonlyMap<number,number>|null}>={}):LeakedProcessPortsV1&{ended:number[]}=>{
 const ended:number[]=[],rows=parseWardenProcessTableV1(table);
 return{ended,now:()=>Date.UTC(2026,11,8,13,0,0),table:()=>rows,grants:()=>options.grants===undefined?[]:options.grants,queue:()=>options.queue===undefined?null:options.queue,protect:()=>[],startOf:pid=>options.unidentified?.includes(pid)?undefined:1000+pid,self:()=>new Set(options.self??[]),terminate:async target=>{ended.push(target.pid);return options.terminate?.(target.pid)??true;}};
};

test("the class is requestable, known to the worker, part of the routine classes and refused on the cache host's closed set",()=>{
 expect(FLEET_COLLECT_CLASSES_V1).toContain("leaked-processes");
 expect((P.classes as readonly string[]).includes("leaked-processes")).toBe(true);
 expect(Object.keys(realFleetCollectorsV1({root:"/w",environment:{}}))).toContain("leaked-processes");
 expect(createFleetCollectRequestV1({requester:"g1-m01",target:"g1-m04",classes:["leaked-processes"],dryRun:true,nowMs:1}).classes).toEqual(["leaked-processes"]);
});

test("the decision table equals its fixture and an independent Python oracle on 4000 random facts",()=>{
 for(const row of vectors.decisions)expect(decideLeakedProcessV1(row.facts as LeakedProcessFactsV1),row.name).toEqual(row.expect as{action:"keep"|"remove";reason:never});
 expect(oracle({processes:vectors.decisions.map(row=>row.facts)}).processes).toEqual(vectors.decisions.map(row=>row.expect));
 let seed=20261208;const next=(count:number):number=>{seed=(seed*1103515245+12345)%2147483648;return Math.floor(seed/65536)%count;};
 const edges=[0,1,899999,900000,900001,3600000],sizes=[0,1,65535,65536,65537,4194304];
 const facts:LeakedProcessFactsV1[]=Array.from({length:4000},()=>({self:next(9)===0,listed:next(6)!==0,orphaned:next(3)!==0,granted:next(7)===0?null:next(4)===0,identified:next(6)!==0,ageMs:next(2)===0?edges[next(edges.length)]!:next(7200000),kilobytes:next(2)===0?sizes[next(sizes.length)]!:next(8388608),stranded:next(4)===0}));
 const answered=oracle({processes:facts}).processes;
 facts.forEach((fact,at)=>expect(decideLeakedProcessV1(fact),JSON.stringify(fact)).toEqual(answered[at] as never));
 expect(new Set(answered.map(row=>row.reason)).size).toBe(10);
});

test("an owner is gone only when the parent is init, missing or a reaper; equal to the oracle",()=>{
 for(const row of vectors.orphans)expect(leakedProcessOrphanedV1(row.parent,row.command??undefined),row.name).toBe(row.expect);
 expect(oracle({orphans:vectors.orphans}).orphans).toEqual(vectors.orphans.map(row=>row.expect));
});

test("a scan of a process table judges the top of every tree of repository work and never a foreign process",()=>{
 const scan=scanLeakedProcessesV1(vectors.scan.root,world(vectors.scan.table,{self:vectors.scan.self,grants:vectors.scan.grants,unidentified:vectors.scan.unidentified}));
 expect(scan.known).toBe(true);
 expect((scan.rows.map(row=>({pid:row.pid,kind:row.kind,action:row.action,reason:row.reason,bytes:row.bytes,processes:row.processes})) as readonly unknown[])).toEqual(vectors.scan.expect);
 expect(scan.rows.some(row=>row.pid===2001||row.pid===2800)).toBe(false);
 expect(scanLeakedProcessesV1("/w",{...world(vectors.scan.table),table:()=>null}).known).toBe(false);
});

test("a dry run counts what a real run ends; a real run ends exactly the released trees, once, and answers the freed bytes",async()=>{
 const dry=world(vectors.scan.table,{self:vectors.scan.self,grants:vectors.scan.grants,unidentified:vectors.scan.unidentified}),lines:string[]=[];
 const planned=await collectLeakedProcessesV1(vectors.scan.root,dry,{dryRun:true,report:line=>lines.push(line)});
 expect(dry.ended).toEqual([]);
 expect(planned.bytes).toBe(vectors.scan.freedBytes);
 expect(planned.items?.map(item=>item.path.split(":")[0])).toEqual(["bun-eval 2000","bun-eval 2900"]);
 expect(lines.some(line=>line.includes("Would remove bun-eval 2000"))).toBe(true);
 const real=world(vectors.scan.table,{self:vectors.scan.self,grants:vectors.scan.grants,unidentified:vectors.scan.unidentified});
 const done=await collectLeakedProcessesV1(vectors.scan.root,real,{dryRun:false});
 expect(real.ended.sort()).toEqual([2000,2900]);
 expect(done.bytes).toBe(vectors.scan.freedBytes);
 expect(Object.fromEntries((done.kept??[]).map(row=>[row.reason,row.count]))).toEqual({"owner-alive":1,young:1,small:1,granted:1,"kind-kept":1,self:1,"identity-unknown":1});
 expect(done.keptItems?.length).toBe(7);
});

test("a tree that survives its termination stays and is reported, the bytes count only ended trees",async()=>{
 const stubborn=world(vectors.scan.table,{self:vectors.scan.self,grants:vectors.scan.grants,unidentified:vectors.scan.unidentified,terminate:pid=>pid!==2000});
 const done=await collectLeakedProcessesV1(vectors.scan.root,stubborn,{dryRun:false});
 expect(done.bytes).toBe(520*1024*1024);
 expect(done.kept?.find(row=>row.reason==="terminate-failed")).toEqual({reason:"terminate-failed",count:1,bytes:1100*1024*1024});
 const throwing:LeakedProcessPortsV1={...stubborn,terminate:async()=>{throw Error("EPERM");}};
 const failed=await collectLeakedProcessesV1(vectors.scan.root,throwing,{dryRun:false});
 expect(failed.bytes).toBe(0);expect(failed.items).toEqual([]);
});

test("one request ends at most the declared number of trees and leaves the rest for the next",async()=>{
 const door=vectors.scan.table.split("\n")[3]!.replace(/^\s*2000\s+1733/u,"%PID% 1");
 const many=Array.from({length:P.leakedProcesses.maximumTerminated+6},(_,at)=>door.replace("%PID%",String(5000+at))).join("\n")+"\n";
 const ports=world(many),done=await collectLeakedProcessesV1("/home/deck/semio",ports,{dryRun:false});
 expect(ports.ended).toHaveLength(P.leakedProcesses.maximumTerminated);
 expect(done.kept?.find(row=>row.reason==="limit")?.count).toBe(6);
});

test("an unreadable process table fails the class instead of answering zero",async()=>{
 await expect(collectLeakedProcessesV1("/w",{...world(""),table:()=>null},{dryRun:true})).rejects.toThrow("process table");
});

test("the real port ends one pinned tree with its creation time and refuses a reused pid",async()=>{
 if(process.platform==="win32")return;
 const child=spawn("sleep",["120"],{stdio:"ignore"}),pid=child.pid!;
 try{
  const start=readProcessStartV1(pid);
  expect(typeof start).toBe("number");
  const ports=realLeakedProcessPortsV1(),other=await ports.terminate({pid,startMs:(start as number)-3600000,kind:"bun-eval"});
  expect(other).toBe(true);
  expect(()=>process.kill(pid,0)).not.toThrow();
  expect(await ports.terminate({pid,startMs:start as number,kind:"bun-eval"})).toBe(true);
  await new Promise<void>(done=>{if(child.exitCode!==null||child.signalCode!==null)done();else child.once("exit",()=>done());});
  expect(child.signalCode).toBe("SIGTERM");
 }finally{child.kill("SIGKILL");}
},20000);

test("a tree that waited in the capacity door without a grant for the declared bound is ended although its owner is alive; a shorter wait, a grant or no queue keep it",async()=>{
 const NOW=Date.UTC(2026,11,8,13,0,0),bound=P.leakedProcesses.strandedWaitMilliseconds,base={self:vectors.scan.self,grants:vectors.scan.grants,unidentified:vectors.scan.unidentified};
 const judge=(queue:ReadonlyMap<number,number>|null|undefined)=>Object.fromEntries(scanLeakedProcessesV1(vectors.scan.root,world(vectors.scan.table,{...base,...queue===undefined?{}:{queue}})).rows.map(row=>[row.pid,`${row.action}:${row.reason}`]));
 expect(judge(undefined)[2200]).toBe("keep:owner-alive");
 expect(judge(new Map([[2200,NOW-bound]]))[2200]).toBe("remove:capacity-stranded");
 expect(judge(new Map([[2200,NOW-bound+1]]))[2200]).toBe("keep:owner-alive");
 expect(judge(new Map([[2400,NOW-bound*2]]))[2400]).toBe("keep:granted");
 expect(judge(new Map())[2200]).toBe("keep:owner-alive");
 const real=world(vectors.scan.table,{...base,queue:new Map([[2200,NOW-bound*3]])}),done=await collectLeakedProcessesV1(vectors.scan.root,real,{dryRun:false});
 expect(real.ended.sort()).toEqual([2000,2200,2900]);expect(done.items?.find(item=>item.path.startsWith("bun-eval 2200"))?.reason).toBe("capacity-stranded");
});
