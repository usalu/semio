import {expect,test} from "bun:test";
import {chmodSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {brokenRunCheckV1,brokenWaitLineV1} from "../../../💥️broken/🏃️sweep/🟦️.ts";
import {healthTimeoutFaultV1} from "../../🏃️round/🟦️.ts";

const run=async(script:string,limit:number,wait:number|undefined)=>{
 const directory=mkdtempSync(join(tmpdir(),"wait-clock-")),file=join(directory,"child.sh");
 try{
  writeFileSync(file,"#!/bin/sh\n"+script+"\n");chmodSync(file,0o755);
  let time={queuedMilliseconds:0,runningMilliseconds:0};
  const outcome=await brokenRunCheckV1({argv:[],cwd:directory,environment:process.env,timeoutMilliseconds:limit,priority:0,...wait===undefined?{}:{waitMilliseconds:wait},report:value=>{time=value;}},file);
  return {outcome,time};
 }finally{rmSync(directory,{recursive:true,force:true});}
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
 const {outcome,time}=await run("echo '[capacity] waiting 1s for cargo' >&2\nsleep 1\necho '[capacity] admitted cargo' >&2\nsleep 0.2\necho '    Blocking waiting for file lock on build directory' >&2\nsleep 1\necho '   Compiling x' >&2\nsleep 0.1\nexit 0",1200,5000);
 expect(outcome?.code).toBe(0);
 expect(time.queuedMilliseconds).toBeGreaterThan(1800);
 expect(time.runningMilliseconds).toBeLessThan(1200);
},20000);

test("without a wait budget the whole wall time counts",async()=>{
 const {outcome}=await run("echo '[capacity] waiting 1s for cargo' >&2\nsleep 3",1200,undefined);
 expect(outcome).toBeUndefined();
},20000);

test("a child that computes past the limit is stopped even when it also waited",async()=>{
 const {outcome,time}=await run("echo '[capacity] waiting 1s' >&2\nsleep 0.5\necho '   Compiling x' >&2\nsleep 6",1000,10000);
 expect(outcome).toBeUndefined();
 expect(time.runningMilliseconds).toBeGreaterThanOrEqual(900);
 expect(time.queuedMilliseconds).toBeGreaterThanOrEqual(400);
},20000);

test("a child stuck in the queue is stopped at the wait budget",async()=>{
 const {outcome,time}=await run("echo '[capacity] waiting 1s' >&2\nsleep 6",500,1000);
 expect(outcome).toBeUndefined();
 expect(time.queuedMilliseconds).toBeGreaterThan(800);
},20000);

test("the fault names compile time and wait time",()=>{
 expect(healthTimeoutFaultV1(2400,2400_000,600_000)).toBe("the check did not finish in 2400 s of compiling (waited 600 s for capacity or locks)");
 expect(healthTimeoutFaultV1(2400,30_000,7200_000)).toContain("did not get going");
});
