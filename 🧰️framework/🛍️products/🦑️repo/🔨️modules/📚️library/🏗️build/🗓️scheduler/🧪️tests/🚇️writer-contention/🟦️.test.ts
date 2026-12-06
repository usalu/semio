import {expect,test} from "bun:test";
import {spawn,spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import {createFileSchedulerStoreV1} from "../../💾️store/🟦️.ts";
import {SCHEDULER_POLICY_V1} from "../../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 🚇️ Writer contention: N real client processes share one scheduler store. Every ticket is granted exactly once, never more than `maxConcurrent` at the same time (judged by SQLite over the journaled intervals), the exclusive writer lock is held for a bounded time, and idle polls of waiting tickets never take it.
 * @see ./🔣️.json the language-neutral scenarios and bounds
 * @see ./👷️client.ts the client process */
const client=join(import.meta.dir,"👷️client.ts");
type Measure={operation:string;path:"lock-free"|"locked";waitedMs:number;heldMs:number};
const rows=<T>(directory:string,name:string):T[]=>readdirSync(directory).filter(file=>file.startsWith(`${name}.`)).flatMap(file=>readFileSync(join(directory,file),"utf8").split("\n").filter(Boolean).map(line=>JSON.parse(line) as T));
const percentile=(values:number[],share:number):number=>[...values].sort((a,b)=>a-b)[Math.min(values.length-1,Math.ceil(values.length*share)-1)]!;

test("the scenario fixture matches its schema",()=>{expect(new Ajv({strict:true}).validate(schema,fixture)).toBe(true);});

for(const scenario of fixture.scenarios)test(`${scenario.id}: grants are exact and the writer lock is held briefly`,async()=>{
 const directory=mkdtempSync(join(tmpdir(),"scheduler-contention-")),startAt=Date.now()+scenario.startDelayMs;
 try{
  const codes=await Promise.all(Array.from({length:scenario.clients},(_,index)=>new Promise<number>(resolve=>{
   const child=spawn(process.execPath,[client,directory,`agent${String(index).padStart(2,"0")}`,String(startAt),String(scenario.maxConcurrent),String(scenario.maxPerAgent),String(scenario.pollMs),String(scenario.workMs)],{stdio:["ignore","ignore","inherit"]});
   child.on("close",code=>resolve(code??1));
  })));
  expect(codes).toEqual(Array(scenario.clients).fill(0));
  const results=rows<{ticket:string;exit?:string;shared?:boolean;error?:string}>(directory,"results"),executed=rows<{ticket:string;begin:number;end:number}>(directory,"executed"),measures=rows<Measure>(directory,"measure");
  expect(results.filter(row=>row.error!==undefined)).toEqual([]);
  expect(results.map(row=>row.exit)).toEqual(Array(scenario.clients).fill("ok"));
  expect(new Set(executed.map(row=>row.ticket)).size).toBe(scenario.clients);
  expect(executed.length).toBe(scenario.clients);
  using oracle=new Database(":memory:");
  oracle.run("CREATE TABLE run(ticket TEXT, begin INTEGER, finish INTEGER)");
  for(const row of executed)oracle.run("INSERT INTO run VALUES (?,?,?)",[row.ticket,row.begin,row.end]);
  const peak=oracle.query("SELECT MAX(n) AS peak FROM (SELECT (SELECT COUNT(*) FROM run b WHERE b.begin<=a.begin AND b.finish>a.begin) AS n FROM run a)").get() as {peak:number};
  expect(peak.peak).toBeLessThanOrEqual(scenario.maxConcurrent);
  expect(peak.peak).toBeGreaterThan(1);
  const holds=measures.filter(row=>row.path==="locked").map(row=>row.heldMs),polls=measures.filter(row=>row.operation==="heartbeat"),free=polls.filter(row=>row.path==="lock-free");
  expect(holds.length).toBeGreaterThan(scenario.clients);
  expect(percentile(holds,0.95)).toBeLessThanOrEqual(scenario.bounds.holdP95Ms);
  expect(Math.max(...holds)).toBeLessThanOrEqual(scenario.bounds.holdMaxMs);
  expect(free.length/Math.max(1,polls.length)).toBeGreaterThanOrEqual(scenario.bounds.lockFreeShareMin);
  expect((polls.length-free.length)/scenario.clients).toBeLessThanOrEqual(scenario.bounds.lockedHeartbeatsPerClientMax);
 }finally{rmSync(directory,{recursive:true,force:true});}
},120_000);

for(const row of fixture.reaping)test(`reaping: ${row.name}`,async()=>{
 const directory=mkdtempSync(join(tmpdir(),"scheduler-reaping-"));
 try{
  mkdirSync(join(directory,"queue"));
  const pid=row.owner==="dead"?spawnSync(process.execPath,["--eval",""]).pid!:process.ppid;
  writeFileSync(join(directory,"queue",`0000000000001-${String(pid).padStart(10,"0")}-000000.json`),JSON.stringify({pid,token:row.owner==="dead"?"gone":"Thu Jan  1 00:00:00 1970",operation:"submit",command:"fixture"}));
  const store=createFileSchedulerStoreV1(directory,SCHEDULER_POLICY_V1,{host:()=>({budgetMegabytes:100000})});
  const done=await Promise.race([store.transact((_state,at)=>({events:[{type:"pruned",at}],result:"committed"})),new Promise<string>(resolve=>setTimeout(()=>resolve("stalled"),10_000))]);
  expect(done).toBe("committed");
  expect(readdirSync(join(directory,"queue"))).toEqual([]);
  expect(existsSync(join(directory,"holder.json"))).toBe(false);
 }finally{rmSync(directory,{recursive:true,force:true});}
},30_000);
