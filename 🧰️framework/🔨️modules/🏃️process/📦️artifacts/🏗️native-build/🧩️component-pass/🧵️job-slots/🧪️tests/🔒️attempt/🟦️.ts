import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {fileURLToPath} from "node:url";
import {testPythonV1, requireTestToolV1} from "../../../../../../🧪️testing/🧰️toolchain/🟦️.ts";
import {admissionWaitedMillisecondsV1,creditedDeadlineRemainingV1} from "../../../../../../🧭️routing/📥️invocation/🏃️process/🐕️watchdog/🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};
import {CargoAttemptScopeV1,runPassesInJobSlotsV1,ParentComponentMemoryV1} from "../../🟦️.ts";
const delay=(ms:number)=>new Promise<void>(resolve=>setTimeout(resolve,ms));
const until=async(f:()=>boolean)=>{for(let i=0;i<200&&!f();i++)await delay(5);expect(f()).toBe(true);};
test("same target scopes queue across profile schedulers without charging a waiting pass and release before post-work",async()=>{
 const scope=new CargoAttemptScopeV1(), memory=new ParentComponentMemoryV1(100), started:string[]=[], releases=new Map<string,()=>void>(), finishes=new Map<string,()=>void>();
 const runs=fixture.passes.map(pass=>runPassesInJobSlotsV1([{...pass,target:"wasm32-wasip2"}],{jobs:2,scope,check:()=>{},parentMemory:memory,local:{maximum:2,floorMegabytes:0,peak:()=>40,sample:async()=>({availableMegabytes:1000,ownedMegabytes:0,pressure:"normal"}),pollMilliseconds:5},run:async(row,_slot,release)=>{started.push(row.id);await new Promise<void>(resolve=>releases.set(row.id,resolve));release();await new Promise<void>(resolve=>finishes.set(row.id,resolve));}}));
 await until(()=>started.length===1);await delay(30);expect(started.length).toBe(1);expect(memory.remainingMegabytes).toBe(60);
 releases.get(started[0]!)!();await until(()=>started.length===2);expect(memory.remainingMegabytes).toBe(20);
 releases.get(started[1]!)!();await until(()=>finishes.size===2);for(const finish of finishes.values())finish();await Promise.all(runs);expect(memory.remainingMegabytes).toBe(100);
});
test("scope release is idempotent and failed ownership is returned",async()=>{
 const scope=new CargoAttemptScopeV1(); await expect(runPassesInJobSlotsV1([{target:"wasm32-wasip2"}],{jobs:1,scope,check:()=>{},run:async()=>{throw Error("failure");}})).rejects.toThrow("failure");
 const release=scope.tryAcquire();expect(release).toBeDefined();release!();release!();expect(scope.tryAcquire()).toBeDefined();
});

test("scope ownership agrees with the independent SQLite fixture",()=>{
 const oracle=spawnSync(requireTestToolV1("python"),["-I",fileURLToPath(new URL("./oracle.py",import.meta.url))],{input:JSON.stringify(fixture),encoding:"utf8"});expect(oracle.status,oracle.stderr).toBe(0);
 const scope=new CargoAttemptScopeV1(),held=new Map<string,()=>void>();const actual=fixture.operations.map(row=>{if(row.op==="release"){held.get(row.id)?.();return null;}const release=scope.tryAcquire();if(release)held.set(row.id,release);return release!==undefined;});expect(actual).toEqual(JSON.parse(oracle.stdout));
});
test("a cancelled waiter does not take or strand ownership",async()=>{
 const scope=new CargoAttemptScopeV1(),release=scope.tryAcquire()!,controller=new AbortController();let ran=false;
 const waiting=runPassesInJobSlotsV1([{target:"wasm32-wasip2"}],{jobs:1,scope,check:()=>{},signal:controller.signal,local:{maximum:1,floorMegabytes:0,peak:()=>1,sample:async()=>({availableMegabytes:100,ownedMegabytes:0,pressure:"normal"}),pollMilliseconds:5},run:async()=>{ran=true;}});
 await delay(20);controller.abort(Error("cancelled"));await expect(waiting).rejects.toThrow("cancelled");expect(ran).toBe(false);release();expect(scope.tryAcquire()).toBeDefined();
});

test("different target/build scopes coexist while a retry keeps its own scope",async()=>{
 const first=new CargoAttemptScopeV1(),second=new CargoAttemptScopeV1(),events:string[]=[],advance=new Map<string,()=>void>();
 const run=(id:string,scope:CargoAttemptScopeV1)=>runPassesInJobSlotsV1([{target:"wasm32-wasip2"}],{jobs:1,scope,check:()=>{},local:{maximum:1,floorMegabytes:0,peak:()=>1,sample:async()=>({availableMegabytes:100,ownedMegabytes:0,pressure:"normal"}),pollMilliseconds:5},run:async(_pass,_slot,release)=>{events.push(id+":attempt");await new Promise<void>(resolve=>advance.set(id,resolve));if(id==="a"){events.push(id+":retry");await new Promise<void>(resolve=>advance.set("retry",resolve));}release();}});
 const a=run("a",first),b=run("b",first),c=run("c",second);await until(()=>events.includes("a:attempt")&&events.includes("c:attempt"));expect(events).not.toContain("b:attempt");advance.get("a")!();await until(()=>events.includes("a:retry"));expect(events).not.toContain("b:attempt");advance.get("retry")!();await until(()=>events.includes("b:attempt"));advance.get("b")!();advance.get("c")!();await Promise.all([a,b,c]);
});

test("cancellation during asynchronous peak prediction never takes ownership",async()=>{
 const scope=new CargoAttemptScopeV1(),controller=new AbortController();let resume!:()=>void,ran=false;
 const waiting=runPassesInJobSlotsV1([{target:"wasm32-wasip2"}],{jobs:1,scope,check:()=>{},signal:controller.signal,parentMemory:new ParentComponentMemoryV1(100),local:{maximum:1,floorMegabytes:0,peak:()=>new Promise<number>(resolve=>{resume=()=>resolve(10);}),sample:async()=>({availableMegabytes:100,ownedMegabytes:0,pressure:"normal"})},run:async()=>{ran=true;}});
 await until(()=>resume!==undefined);controller.abort(Error("cancelled"));resume();await expect(waiting).rejects.toThrow("cancelled");expect(ran).toBe(false);expect(scope.tryAcquire()).toBeDefined();
});
test("a reporting exception returns scope ownership and the existing reservation",async()=>{
 const scope=new CargoAttemptScopeV1(),memory=new ParentComponentMemoryV1(100);let finish!:()=>void;
 const run=runPassesInJobSlotsV1([{id:"a",target:"wasm32-wasip2"},{id:"b",target:"wasm32-wasip2"}],{jobs:2,scope,check:()=>{},parentMemory:memory,local:{maximum:2,floorMegabytes:0,peak:()=>20,sample:async()=>({availableMegabytes:1000,ownedMegabytes:0,pressure:"normal"}),pollMilliseconds:5,report:()=>{throw Error("report");}},run:async(_pass,_slot,release)=>{release();await new Promise<void>(resolve=>{finish=resolve;});}});
 await until(()=>finish!==undefined);await delay(30);const acquired=scope.tryAcquire();expect(acquired).toBeDefined();acquired!();finish();await expect(run).rejects.toThrow("report");expect(memory.remainingMegabytes).toBe(100);
});

test("a blocked sibling does not request parent grant growth",async()=>{
 const scope=new CargoAttemptScopeV1(),held=scope.tryAcquire()!;let growth=0;
 const memory=new ParentComponentMemoryV1(1,0,{ceilingMegabytes:100,waitMilliseconds:1000,refresh:()=>undefined,declare:()=>{},acquire:async()=>{growth++;return {release:()=>{}};}});
 const run=runPassesInJobSlotsV1([{target:"wasm32-wasip2"}],{jobs:1,scope,check:()=>{},parentMemory:memory,local:{maximum:1,floorMegabytes:0,peak:()=>10,sample:async()=>({availableMegabytes:100,ownedMegabytes:0,pressure:"normal"}),pollMilliseconds:5},run:async()=>{}});
 await delay(30);expect(growth).toBe(0);held();await run;expect(growth).toBe(1);memory.releaseGrowth();
});

test("a pass queued for its held target scope longer than its budget counts the queueing as admission wait, so its deadline is intact when it is admitted, and it still runs",async()=>{
 const scope=new CargoAttemptScopeV1(),release=scope.tryAcquire()!,budget=60;let ran=false;
 const waitedAtStart=admissionWaitedMillisecondsV1(),started=performance.now();
 const queued=runPassesInJobSlotsV1([{target:"wasm32-wasip2"}],{jobs:1,scope,check:()=>{},local:{maximum:1,floorMegabytes:0,peak:()=>1,sample:async()=>({availableMegabytes:100,ownedMegabytes:0,pressure:"normal"}),pollMilliseconds:5},run:async(_pass,_slot,done)=>{ran=true;done();}});
 await delay(budget*3);expect(ran).toBe(false);expect(admissionWaitedMillisecondsV1()-waitedAtStart,"the open wait counts while it queues").toBeGreaterThanOrEqual(budget*2);
 release();await queued;
 const elapsed=performance.now()-started,waited=admissionWaitedMillisecondsV1()-waitedAtStart;
 expect(ran).toBe(true);expect(elapsed).toBeGreaterThan(budget);
 expect(creditedDeadlineRemainingV1(budget-elapsed,waited),"a fixed budget that started before the queue is whole again").toBeGreaterThan(budget-30);
});
