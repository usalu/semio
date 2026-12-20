import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import lines from "./wait-lines.json" with {type:"json"};
import {existsSync,mkdtempSync,readFileSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {brokenRunCheckV1,brokenWaitLineV1} from "../../../💥️broken/🏃️sweep/🟦️.ts";
import {healthTimeoutFaultV1} from "../../🏃️round/🟦️.ts";

const clockChild = `
const { setTimeout: delay } = require("node:timers/promises");
(async () => {
  for (const [milliseconds, message] of JSON.parse(process.env.SEMIO_HEALTH_CLOCK_STEPS)) {
    await delay(milliseconds);
    if (message !== undefined) process.stderr.write(message + "\\n");
  }
  process.stdout.write("completed");
})();
`;

const run = async (steps: readonly (readonly [number, string?])[], limit: number, wait: number | undefined) => {
  let time = { queuedMilliseconds: 0, runningMilliseconds: 0 };
  const outcome = await brokenRunCheckV1({
    argv: ["-e", clockChild],
    cwd: process.cwd(),
    environment: { ...process.env, SEMIO_HEALTH_CLOCK_STEPS: JSON.stringify(steps) },
    timeoutMilliseconds: limit,
    priority: 0,
    ...(wait === undefined ? {} : { waitMilliseconds: wait }),
    report: value => { time = value; },
  }, process.execPath);
  return { outcome, time };
};

/** 🧪️ Language-agnostic oracle: a child that waits in the capacity queue and for a cargo lock longer than the limit still finishes, one that computes longer than the limit is stopped. */
test("wait lines start and end the queue clock",()=>{
 expect(brokenWaitLineV1("[capacity] waiting 12s for cargo")).toBe(true);
 expect(brokenWaitLineV1("    Blocking waiting for file lock on build directory")).toBe(true);
 expect(brokenWaitLineV1("[capacity] admitted cargo: 4 job(s)")).toBe(false);
 expect(brokenWaitLineV1("   Compiling serde v1")).toBe(false);
 expect(brokenWaitLineV1("warning: unused")).toBeUndefined();
});

test("time spent queued does not count against the compile limit",async()=>{
 const {outcome,time}=await run([
    [0, "[tools] cargo waits for machine capacity."],
    [1000, "[capacity] admitted cargo"],
    [200, "    Blocking waiting for file lock on build directory"],
    [1000, "   Compiling x"],
    [100],
  ], 1200, 5000);
 expect(outcome?.code).toBe(0);
 expect(outcome?.stdout).toBe("completed");
 expect(outcome?.stderr).toContain("   Compiling x\n");
 expect(time.queuedMilliseconds).toBeGreaterThan(1800);
 expect(time.runningMilliseconds).toBeLessThan(1200);
},20000);

test("without a wait budget the whole wall time counts",async()=>{
 const {outcome}=await run([[0, "[capacity] waiting 1s for cargo"], [3000]], 1200, undefined);
 expect(outcome).toBeUndefined();
},20000);

test("a child that computes past the limit is stopped even when it also waited",async()=>{
 const {outcome,time}=await run([[0, "[capacity] waiting 1s"], [500, "   Compiling x"], [6000]], 1000, 10000);
 expect(outcome).toBeUndefined();
 expect(time.runningMilliseconds).toBeGreaterThanOrEqual(900);
 expect(time.queuedMilliseconds).toBeGreaterThanOrEqual(400);
},20000);

test("a child stuck in the queue is stopped at the wait budget",async()=>{
 const {outcome,time}=await run([[0, "[capacity] waiting 1s"], [6000]], 500, 1000);
 expect(outcome).toBeUndefined();
 expect(time.queuedMilliseconds).toBeGreaterThan(800);
},20000);

test("the fault names compile time and wait time",()=>{
 expect(healthTimeoutFaultV1(2400,2400_000,600_000)).toBe("the check did not finish in 2400 s of compiling (waited 600 s for capacity or locks)");
 expect(healthTimeoutFaultV1(2400,30_000,7200_000)).toContain("did not get going");
});

test("tool progress distinguishes capacity waits from running in both catalog languages",()=>{
 const db=new Database(":memory:");try{for(const row of lines.cases){const result=db.query("select case when ?1 glob \"[[]tools] * waits for machine capacity.\" or ?1 glob \"[[]tools] * wartet auf Rechnerkapazität.\" then 1 when ?1 glob \"[[]tools] * running (* s).\" or ?1 glob \"[[]tools] * läuft (* s).\" then 0 else null end as queued").get(row.line) as {queued:number|null};expect(result.queued===null?null:Boolean(result.queued)).toBe(row.queued);expect(brokenWaitLineV1(row.line)??null).toBe(row.queued);}}finally{db.close();}
});

test("cancelling an owned health check settles its entire child tree before returning",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"health-tree-")),file=join(directory,"child.pid"),stop=new AbortController();
 const script="const {spawn}=require(\"node:child_process\");const fs=require(\"node:fs\");const c=spawn(process.execPath,[\"-e\",\"setInterval(()=>{},1000)\"],{stdio: \"ignore\"});fs.writeFileSync(process.env.HEALTH_TREE_PID,String(c.pid));setInterval(()=>{},1000);";
 try{const task=brokenRunCheckV1({argv:["-e",script],cwd:directory,environment:{...process.env,HEALTH_TREE_PID:file},signal:stop.signal,timeoutMilliseconds:10000,priority:0},process.execPath);
  const deadline=Date.now()+5000;while(!existsSync(file)&&Date.now()<deadline)await new Promise(done=>setTimeout(done,25));expect(existsSync(file)).toBe(true);const pid=Number(readFileSync(file,"utf8"));stop.abort();expect(await task).toBeUndefined();let alive=true;try{process.kill(pid,0);}catch{alive=false;}expect(alive).toBe(false);
 }finally{stop.abort();rmSync(directory,{recursive:true,force:true});}
},15000);
