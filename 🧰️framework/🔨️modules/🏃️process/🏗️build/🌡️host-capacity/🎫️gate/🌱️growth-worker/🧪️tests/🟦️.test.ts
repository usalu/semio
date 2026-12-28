import {expect, test} from "bun:test";
import {Database} from "bun:sqlite";
import contractExit from "./contract-exit.json";
import {EventEmitter, once} from "node:events";
import {PassThrough} from "node:stream";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync,readFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import type {ChildProcessWithoutNullStreams} from "node:child_process";
import ledger from "../../🧬️schema/ledger.json" with {type:"json"};
import growthProtocol from "../🧬️schema/🔣️.json" with {type:"json"};
import cases from "./cases.json" with {type:"json"};
import {growthParentBorrowableV1,holdPhysicalGrowthV1} from "../🟦️.ts";
import borrowable from "../../📜️receipt/🤝️borrow/🧪️tests/borrowable-parent.json" with {type:"json"};
import transitions from "../../🧪️tests/transitions.json" with {type:"json"};

class Worker extends EventEmitter {
  readonly stdin = new PassThrough();
  readonly stdout = new PassThrough();
  readonly stderr = new PassThrough();
  readonly pid = 1234;
  exitCode: number | null = null;
  signalCode: string | null = null;
  killed = false;
  constructor() {
    super();
    this.stdin.once("finish", () => this.finish(0));
  }
  finish(code:number) {
    if (this.exitCode !== null) return;
    this.exitCode = code;
    this.stdout.end();
    this.stderr.end();
    this.emit("exit", code, null);
    this.emit("close", code, null);
  }
  kill() {
    this.killed = true;
    this.finish(1);
    return true;
  }
}


const setup = (ask: {megabytes:number;floor:number}, waitMilliseconds = 5000) => {
  const worker = new Worker(), stop = new AbortController(), diagnostic: string[] = [];
  const original = {SEMIO_TOOL_REPO: "/registered/repo", SEMIO_HOST_CAPACITY_GRANT: "parent-grant", SEMIO_HOST_CAPACITY_PLAN: "exact parent plan"};
  const done = holdPhysicalGrowthV1({
    environment: original, directory: "private-marked-ledger", id: "growth-test1",
    megabytes: ask.megabytes, floorMegabytes: ask.floor, waitMilliseconds, signal: stop.signal,
    write: text => diagnostic.push(text),
  }, (executable, args, environment) => {
    expect(executable).toBe(original.SEMIO_TOOL_REPO);
    expect(args).toEqual([ledger.const.holdGrowthWorker, "growth-test1", String(ask.megabytes), String(ask.floor)]);
    expect(environment).toEqual({...original,SEMIO_HOST_CAPACITY_DIRECTORY:"private-marked-ledger"});
    return worker as unknown as ChildProcessWithoutNullStreams;
  },async()=>true);
  return {worker, stop, diagnostic, done};
};

for (const row of cases) test(row.name, async () => {
  const {worker, diagnostic, done} = setup(row);
  worker.stderr.write("Waiting / Warten\n");
  while (diagnostic.length === 0) await new Promise(resolve => setImmediate(resolve));
  for (const part of row.chunks) worker.stdout.write(part);
  if (row.exits) worker.finish(1);
  if (typeof row.outcome === "number") {
    const held = await done;
    if (!held.granted) throw Error("Growth worker refused an exact receipt");
    expect(held.megabytes).toBe(row.outcome);
    expect(worker.stdin.writableEnded).toBe(false);
    expect(diagnostic).toContain("Waiting / Warten");
    const ended = once(worker, "close");
    held.release();
    held.release();
    await ended;
    expect(worker.killed).toBe(false);
  } else {
    await expect(done).rejects.toThrow();
    if (!row.exits) expect(worker.stdin.writableEnded).toBe(true);
  }
});

test("cancel while queued closes stdin and waits through withdrawal", async () => {
  const {worker, stop, done} = setup({megabytes:800,floor:512});
  stop.abort();
  expect(await done).toEqual({granted:false,reason:"cancelled"});
  expect(worker.stdin.writableEnded).toBe(true);
  expect(worker.exitCode).toBe(0);
  expect(worker.killed).toBe(false);
});

test("deadline while queued closes stdin and waits through withdrawal", async () => {
  const {worker, done} = setup({megabytes:800,floor:512}, 10);
  expect(await done).toEqual({granted:false,reason:"timeout"});
  expect(worker.stdin.writableEnded).toBe(true);
  expect(worker.exitCode).toBe(0);
});

test("graceful stop notifies the owner and retains the booking until explicit release", async () => {
  const {worker, stop, done} = setup({megabytes:800,floor:512});
  worker.stdout.write('{"id":"growth-test1","megabytes":512}\n');
  const held=await done;
  if(!held.granted)throw Error("Expected held growth");
  stop.abort();
  expect(worker.stdin.writableEnded).toBe(false);
  const revoked=once(held.revoked,"abort");
  worker.stdout.write('{"id":"growth-test1","stop":"preempted"}\n');
  await revoked;
  expect(held.revoked.reason.cause).toBe("preempted");
  expect(worker.stdin.writableEnded).toBe(false);
  const closed=once(worker,"close");
  held.release();
  await closed;
});

test("an invalid frame after receipt revokes the reservation and ends the live worker, so no holder outlives its owner",async()=>{
  const {worker, done} = setup({megabytes:800,floor:512});
  worker.stdout.write('{"id":"growth-test1","megabytes":512}\n');
  const held=await done;
  if(!held.granted)throw Error("Expected held growth");
  const revoked=once(held.revoked,"abort"),closed=once(worker,"close");
  worker.stdout.write('{"id":"other-id1","stop":"preempted"}\n');
  await revoked;
  await closed;
  expect(worker.stdin.writableEnded).toBe(true);
  expect(worker.exitCode).toBe(0);
});

test("unexpected process exit after receipt revokes the reservation", async () => {
  const {worker, done} = setup({megabytes:800,floor:512});
  worker.stdout.write('{"id":"growth-test1","megabytes":512}\n');
  const held=await done;
  if(!held.granted)throw Error("Expected held growth");
  const revoked=once(held.revoked,"abort");
  worker.finish(1);
  await revoked;
  expect(held.revoked.reason.message).toMatch(/exited/u);
  expect(worker.stdin.writableEnded).toBe(false);
});

test("a fabricated ready frame cannot commit without its own matching physical grant row",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"growth-proof-")),grants=join(directory,"grants");
 mkdirSync(grants);
 try{
  const path=join(grants,"growth-test1.json");
  const standard={id:"growth-test1",operation:"cargo-growth",label:"unit-growth",reservedMegabytes:512,pid:1234,
                  jobs:1,cpu:1,startMs:1,bootAtMs:1,admittedAtMs:2,observedMegabytes:null};
  for(const [index,row] of [undefined, {...standard,pid:1235}, {...standard,reservedMegabytes:513},
                           {...standard,operation:"run"}, {...standard,label:"unit-growth:elsewhere"}, standard].entries()){
   const worker=new Worker();
   if(row!==undefined)writeFileSync(path,JSON.stringify(row));
   const held=holdPhysicalGrowthV1({
    environment:{SEMIO_TOOL_REPO:"/registered/repo"},directory,id:"growth-test1",
    megabytes:800,floorMegabytes:512,waitMilliseconds:1000,signal:new AbortController().signal,write:()=>undefined,
   },()=>worker as unknown as ChildProcessWithoutNullStreams);
   worker.stdout.write('{"id":"growth-test1","megabytes":512}\n');
   if(index<5){
    await expect(held).rejects.toThrow("invalid-native-capacity-growth-response");
    expect(worker.stdin.writableEnded).toBe(true);
   }else{
    const reply=await held;
    if(!reply.granted)throw Error("Expected physical growth");
    expect(reply.megabytes).toBe(512);
    const closed=once(worker,"close");
    reply.release();
    await closed;
   }
  }
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("an independent process cannot attest a zero booking from a scoped row",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"growth-zero-")),grants=join(directory,"grants");
 mkdirSync(grants);
 try{
  const plan={version:1,id:"parent-grant",jobs:1,cpu:1,memoryMegabytes:768,fixedMegabytes:0,floorMegabytes:0};
  writeFileSync(join(grants,"parent-grant.json"),JSON.stringify({id:"parent-grant",operation:"command",priority:"interactive",
   retainReservation:true,rebuildScope:"parent-grant",rebuildScopeMode:"fixed-retained",reservedMegabytes:768,
   pid:process.pid,startMs:Date.now(),jobs:1,cpu:1,bootAtMs:1,admittedAtMs:2,observedMegabytes:null,plan}));
  const worker=new Worker();
  const result=holdPhysicalGrowthV1({environment:{SEMIO_TOOL_REPO:"/registered/repo",SEMIO_HOST_CAPACITY_GRANT:"parent-grant",
   SEMIO_HOST_CAPACITY_PLAN:JSON.stringify(plan)},directory,id:"growth-test1",megabytes:0,floorMegabytes:0,
   waitMilliseconds:1000,signal:new AbortController().signal,write:()=>undefined},()=>worker as unknown as ChildProcessWithoutNullStreams);
  worker.stdout.write('{"id":"growth-test1","megabytes":0}\n');
  await expect(result).rejects.toThrow("invalid-native-capacity-growth-response");
  expect(worker.stdin.writableEnded).toBe(true);
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("borrowability of a parent grant is the verdict of the ledger crate", () => {
  for (const row of borrowable.cases) {
    const grant:Record<string,unknown> = {...borrowable.base};
    for (const [field, value] of Object.entries(row.patch)) { if (value === null) delete grant[field]; else grant[field] = value; }
    expect(growthParentBorrowableV1(grant), row.name).toBe(row.borrowable);
  }
});

for (const scoped of [true, false]) test(`a parent grant ${scoped ? "with a resizable rebuild scope" : "that is plain and retained"} ${scoped ? "is not borrowed: the booking is independent" : "stays the parent of the booking"}`, async () => {
  const directory = mkdtempSync(join(tmpdir(), "growth-parent-")), parent = transitions.grant.id;
  try {
    mkdirSync(join(directory, ledger.const.grantsDirectory), {recursive: true});
    writeFileSync(join(directory, ledger.const.grantsDirectory, parent + ".json"), JSON.stringify({...transitions.grant, retainReservation: true, ...scoped ? {rebuildScope: "scope-5678"} : {}}));
    const worker = new Worker(), original = {SEMIO_TOOL_REPO: "/registered/repo", SEMIO_HOST_CAPACITY_GRANT: parent, SEMIO_HOST_CAPACITY_PLAN: "exact parent plan"};
    let seen: Record<string, string | undefined> = {};
    const labels: (string | undefined)[] = [];
    const done = holdPhysicalGrowthV1({environment: original, directory, id: "growth-test1", megabytes: 800, floorMegabytes: 512, waitMilliseconds: 5000, signal: new AbortController().signal, write: () => {}},
      (_executable, _args, environment) => { seen = environment; return worker as unknown as ChildProcessWithoutNullStreams; },
      async input => { labels.push(input.environment.SEMIO_HOST_CAPACITY_GRANT); return true; });
    worker.stdout.write('{"id":"growth-test1","megabytes":512}\n');
    const held = await done;
    if (!held.granted) throw Error("Expected held growth");
    expect(seen.SEMIO_HOST_CAPACITY_GRANT).toBe(scoped ? undefined : parent);
    expect(seen.SEMIO_HOST_CAPACITY_PLAN).toBe(scoped ? undefined : "exact parent plan");
    expect(labels).toEqual([scoped ? undefined : parent]);
    const closed = once(worker, "close");
    held.release();
    await closed;
  } finally { rmSync(directory, {recursive: true, force: true}); }
});


test("only the schema-authored contract mismatch exit is a typed refusal",async()=>{
 const db=new Database(":memory:");
 for(const row of contractExit.cases){const code=row.exit,reason=row.reason,oracle=db.query("select case when ? = ? then ? else null end as reason").get(code,growthProtocol.const.contractMismatchExit,"contract-mismatch") as {reason:string|null};expect(reason).toBe(oracle.reason);
  const {worker,done,diagnostic}=setup({megabytes:800,floor:512});worker.stderr.write("ready\n");while(!diagnostic.length)await new Promise(resolve=>setImmediate(resolve));worker.finish(code);
  if(reason)expect(await done as unknown).toEqual({granted:false,reason});else await expect(done).rejects.toThrow("exited");
 }db.close();
});

test("the native mismatch exit precedes physical ledger checks and booking",()=>{
 const source=readFileSync(new URL("../../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/⌨️command/🏃️run/🦀️.rs",import.meta.url),"utf8");
 const start=source.indexOf("fn run_capacity_worker("),end=source.indexOf("pub(super) fn dispatch(",start),worker=source.slice(start,end),check=worker.indexOf("if host.is_none()&&!graph&&checkout::definitive_mismatch(root)"),ret=worker.indexOf("return Ok(semio_framework_capacity_ledger::growth_protocol::contract_mismatch_exit())",check),ledger=worker.indexOf("LedgerTransaction::recognizes"),admit=worker.indexOf("admission::growth::serve");
 expect(start).toBeGreaterThan(-1);expect(check).toBeGreaterThan(-1);expect(ret).toBeGreaterThan(check);expect(ledger).toBeGreaterThan(ret);expect(admit).toBeGreaterThan(ledger);expect(worker).toContain(".map(|code|if code==semio_framework_capacity_ledger::growth_protocol::contract_mismatch_exit(){2}else{code})");
});
