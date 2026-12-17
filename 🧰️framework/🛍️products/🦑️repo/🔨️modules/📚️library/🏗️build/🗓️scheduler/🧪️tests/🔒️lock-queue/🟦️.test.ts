import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {spawnSync} from "node:child_process";
import {existsSync,mkdtempSync,readdirSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {physicalLockBackendV1} from "../../../../../../../../🔨️modules/🏃️process/🔒️leases/📁️physical/🟦️.ts";
import {SCHEDULER_POLICY_V1} from "../../🟦️.ts";
import {SchedulerLockHolderSilentV1,decideLockV1,lockLinesV1,lockOwnerAliveV1,ownTokenV1,planLockQueueV1,type SchedulerLockWaitV1} from "../../🚦️queue/🟦️.ts";
import {createFileSchedulerStoreV1} from "../../💾️store/🟦️.ts";
import schedulerSchema from "../../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const protocol=schedulerSchema.definitions.StoreProtocol.const;
const pause=(milliseconds:number)=>new Promise<void>(resolve=>setTimeout(resolve,milliseconds));
const until=async(condition:()=>boolean)=>{for(let attempt=0;attempt<2000&&!condition();attempt++)await pause(5);expect(condition()).toBe(true);};
const event=(at:number)=>({result:true,events:[{type:"pruned" as const,at}]});

test("the neutral fixture is valid and the decisions match it and an SQL oracle",()=>{
 expect(new Ajv({strict:true}).validate(schema,fixture)).toBe(true);
 using db=new Database(":memory:");
 const silent=db.query("SELECT ?1-?2>?3 AS silent");
 for(const row of fixture.owner)expect(lockOwnerAliveV1(row.recordToken,row.probe??undefined),row.name).toBe(row.alive);
 for(const row of fixture.queue){
  const plan=planLockQueueV1(row.entries,row.self);
  db.run("DROP TABLE IF EXISTS waiters");db.run("CREATE TABLE waiters(name TEXT,alive INTEGER)");
  for(const entry of row.entries)db.run("INSERT INTO waiters VALUES(?,?)",[entry.name,entry.alive?1:0]);
  const ordered=(db.query("SELECT name FROM waiters WHERE alive=1 OR name=?1 ORDER BY name").all(row.self) as {name:string}[]).map(entry=>entry.name);
  expect(plan,row.name).toEqual(row.expected);expect(ordered.indexOf(row.self)+1,row.name).toBe(row.expected.position);
 }
 for(const row of fixture.lock){
  const decision=decideLockV1({now:row.now,silenceMs:fixture.silenceMs,locked:row.locked,position:row.position,holder:row.holder&&{token:"fixture",...row.holder}});
  expect<unknown>({action:decision.action,key:decision.key,values:decision.values},row.name).toEqual({action:row.expected.action,key:row.expected.key,values:row.expected.values});
  if(row.expected.key!==null)expect(lockLinesV1(row.expected.key,row.expected.values),row.name).toEqual({en:row.expected.en,de:row.expected.de});
  if(row.holder?.alive&&!row.locked)expect(Boolean((silent.get(row.now,row.holder.heartbeat,fixture.silenceMs) as {silent:number}).silent),row.name).toBe(row.expected.action==="silent");
 }
 expect(fixture.silenceMs).toBe(Math.floor(SCHEDULER_POLICY_V1.heartbeatTimeoutMs/protocol.holderSilenceDivisor));
});

function scene(policy:Partial<typeof SCHEDULER_POLICY_V1>={},ports:Parameters<typeof createFileSchedulerStoreV1>[2]={}){
 const root=mkdtempSync(join(tmpdir(),"sched-queue-")),holder=physicalLockBackendV1(),record=(row:object)=>writeFileSync(join(root,protocol.holder),JSON.stringify(row));
 const store=createFileSchedulerStoreV1(root,{...SCHEDULER_POLICY_V1,...policy},{host:()=>({budgetMegabytes:2000}),...ports});
 const hold=()=>{writeFileSync(join(root,protocol.lock),"",{flag:"a"});holder.retain(join(root,protocol.lock));expect(holder.tryLock("exclusive")).toBe(true);};
 const queued=()=>existsSync(join(root,protocol.queue))?readdirSync(join(root,protocol.queue)).filter(file=>file.endsWith(".json")):[];
 return{root,store,hold,record,holder,queued,done:()=>{holder.close();rmSync(root,{recursive:true,force:true});}};
}

test("a live progressing holder never times out the waiter and the wait is reported in both languages",async()=>{
 const waits:SchedulerLockWaitV1[]=[],t=scene({},{onWait:wait=>waits.push(wait)});
 try{
  t.hold();const now=Date.now();t.record({pid:process.pid,token:ownTokenV1(),operation:"heartbeat",command:"repo run prototype",since:now,heartbeat:now});
  const attempt=t.store.transact(()=>event(now),undefined,"submit");
  await until(()=>waits.length>0);await pause(150);
  t.record({pid:process.pid,token:ownTokenV1(),operation:"heartbeat",command:"repo run prototype",since:now,heartbeat:Date.now()});
  expect(waits[0]!.key).toBe("lockWaiting");expect(waits[0]!.line.en).toContain(`pid ${process.pid} (heartbeat, running repo run prototype)`);expect(waits[0]!.line.de).toContain(`Prozess ${process.pid} (heartbeat, führt repo run prototype aus)`);
  t.holder.close();expect(await attempt).toBe(true);
  expect(existsSync(join(t.root,protocol.holder))).toBe(false);expect(t.queued()).toEqual([]);
 }finally{t.done();}
});

test("a queued writer with no holder record reports the unknown holder honestly",async()=>{
 const waits:SchedulerLockWaitV1[]=[],t=scene({},{onWait:wait=>waits.push(wait)});
 try{
  t.hold();const attempt=t.store.transact(()=>event(Date.now()),undefined,"submit");
  await until(()=>waits.length>0);expect(waits[0]!.key).toBe("lockWaitingNoHolder");expect(waits[0]!.line.en).toContain("no holder record available");expect(waits[0]!.line.de).toContain("kein Haltereintrag verfügbar");
  t.holder.close();expect(await attempt).toBe(true);
 }finally{t.done();}
});

test("a record left by a dead holder is reclaimed and reported",async()=>{
 const waits:SchedulerLockWaitV1[]=[],t=scene({},{onWait:wait=>waits.push(wait)}),dead=spawnSync(process.execPath,["--version"]).pid!;
 try{
  t.record({pid:dead,token:"gone",operation:"complete",command:"repo run prototype",since:1,heartbeat:1});
  expect(await t.store.transact(()=>event(1))).toBe(true);
  expect(waits.map(wait=>wait.key)).toEqual(["lockReclaimed"]);expect(waits[0]!.line.en).toContain(`pid ${dead} (complete, running repo run prototype)`);
  expect(existsSync(join(t.root,protocol.holder))).toBe(false);
 }finally{t.done();}
});

test("a reused pid with another start token is dead and its waiter entry is dropped",async()=>{
 const t=scene();
 try{
  t.hold();const entry=join(t.root,protocol.queue);await t.store.snapshot();
  const attempt=t.store.transact(()=>event(1));await until(()=>t.queued().length===1);
  writeFileSync(join(entry,"0000000000000-0000000001-000000.json"),JSON.stringify({pid:process.pid,token:"reused"}));
  await until(()=>t.queued().length===1&&!t.queued()[0]!.startsWith("0000000000000"));
  t.holder.close();expect(await attempt).toBe(true);
 }finally{t.done();}
});

test("three waiters take the lock in arrival order",async()=>{
 const t=scene(),order:number[]=[];
 try{
  t.hold();const attempts:Promise<unknown>[]=[];
  for(const index of [1,2,3]){attempts.push(t.store.transact(()=>{order.push(index);return event(index);}));await until(()=>t.queued().length===index);await pause(3);}
  t.holder.close();await Promise.all(attempts);expect(order).toEqual([1,2,3]);
 }finally{t.done();}
});

test("a live holder silent past the bound is reported with its pid and never stopped",async()=>{
 const t=scene({heartbeatTimeoutMs:200});
 try{
  t.hold();const now=Date.now();t.record({pid:process.pid,token:ownTokenV1(),operation:"submit",command:"repo run prototype",since:now-1000,heartbeat:now-1000});
  const failure=await t.store.transact(()=>event(1)).then(()=>undefined,error=>error);
  expect(failure).toBeInstanceOf(SchedulerLockHolderSilentV1);expect((failure as SchedulerLockHolderSilentV1).pid).toBe(process.pid);
  expect((failure as Error).message).toContain("silent for");expect((failure as Error).message).toContain("\n");expect(t.queued()).toEqual([]);
  expect(existsSync(join(t.root,protocol.holder))).toBe(true);
 }finally{t.done();}
});

test("cancelling while queued removes the waiter entry and commits nothing",async()=>{
 const stop=new AbortController(),t=scene({},{signal:stop.signal});
 try{
  t.hold();const attempt=t.store.transact(()=>event(1)).then(()=>undefined,error=>error);
  await until(()=>t.queued().length===1);stop.abort(new Error("stopped"));
  expect(((await attempt) as Error).message).toBe("stopped");expect(t.queued()).toEqual([]);expect(existsSync(join(t.root,protocol.journal))).toBe(false);
 }finally{t.done();}
});

test("a wait shorter than the progress grace is silent and a longer one names the holder command",async()=>{
 const waits:SchedulerLockWaitV1[]=[],t=scene({},{onWait:wait=>waits.push(wait)});
 try{
  t.hold();const now=Date.now();t.record({pid:process.pid,token:ownTokenV1(),operation:"heartbeat",command:"repo run prototype",since:now,heartbeat:now});
  const attempt=t.store.transact(()=>event(now),undefined,"submit");
  await until(()=>t.queued().length===1);await pause(150);
  expect(waits).toEqual([]);
  await until(()=>waits.length>0);
  expect(waits[0]!.line.en).toContain("(heartbeat, running repo run prototype)");expect(waits[0]!.line.de).toContain("(heartbeat, führt repo run prototype aus)");
  t.holder.close();expect(await attempt).toBe(true);
 }finally{t.done();}
});
