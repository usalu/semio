import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import rows from "./🔣️.json";
import { retryArtifactCompilerFullV1, retryArtifactCompilerTempfailV1 } from "../../💽️recovery/🟦️.ts";
import { ADMISSION_BOUNDS_V1 } from "../../../../🦀️cargo/🗃️unit-cache/🔁️refused-unit/🟦️.ts";

test("only a failed compiler disk write reopens the producer once", async () => {
 const db = new Database(":memory:");
 try { for (const row of rows) {
  let runs=0, recoveries=0, checks=0;
  const error=Error(row.message);
  const run=async()=>{if(++runs===1)throw error;return "built";};
  const promise=retryArtifactCompilerFullV1(run,{check:()=>{checks++;},recover:async()=>{recoveries++;}});
  if(row.retry)expect(await promise).toBe("built");else await expect(promise).rejects.toBe(error);
  const oracle=db.query("SELECT CASE WHEN ?1 THEN 2 ELSE 1 END AS runs, CASE WHEN ?1 THEN 1 ELSE 0 END AS recoveries").get(row.retry?1:0) as {runs:number;recoveries:number};
  expect({runs,recoveries}).toEqual(oracle);expect(checks).toBe(row.retry?2:0);
 }} finally {db.close();}
});
test("a second disk full is returned and cancellation prevents reopening",async()=>{
 let runs=0;const failure=Error("Cargo artifact build failed: owner\nNo space left on device");
 await expect(retryArtifactCompilerFullV1(async()=>{runs++;throw failure;},{check:()=>{},recover:async()=>{}})).rejects.toBe(failure);expect(runs).toBe(2);
 const cancelled=Error("cancelled");runs=0;await expect(retryArtifactCompilerFullV1(async()=>{runs++;throw failure;},{check:()=>{throw cancelled;},recover:async()=>{}})).rejects.toBe(cancelled);expect(runs).toBe(1);
});

test("only a compiler build that failed solely on tempfail units runs again, after the pauses of the admission schema", async () => {
 const db = new Database(":memory:");
 try { for (const row of rows) {
  let runs=0;const waits:number[]=[],said:string[]=[];
  const error=Error(row.message);
  const run=async()=>{if(++runs===1)throw error;return "built";};
  const promise=retryArtifactCompilerTempfailV1(run,{check:()=>{},report:text=>said.push(text),wait:async ms=>{waits.push(ms);}});
  if(row.tempfail)expect(await promise).toBe("built");else await expect(promise).rejects.toBe(error);
  const oracle=db.query("SELECT CASE WHEN ?1 THEN 2 ELSE 1 END AS runs, CASE WHEN ?1 THEN 1 ELSE 0 END AS reports").get(row.tempfail?1:0) as {runs:number;reports:number};
  expect({runs,reports:said.length}).toEqual(oracle);expect(waits).toEqual(row.tempfail?[ADMISSION_BOUNDS_V1.tempfailPauseMilliseconds]:[]);
  if(row.tempfail)expect(said[0]).toContain(" / ");
 }} finally {db.close();}
});
const tempfailFailure=()=>Error(rows.find(row=>row.name==="tempfail only")!.message);
test("a build that waits too long again and again is run with growing pauses until it succeeds", async () => {
 let runs=0;const waits:number[]=[];
 const built=await retryArtifactCompilerTempfailV1(async()=>{if(++runs<4)throw tempfailFailure();return runs;},{check:()=>{},report:()=>{},wait:async ms=>{waits.push(ms);}});
 expect(built).toBe(4);expect(waits).toEqual([5000,10000,20000]);
});
test("cancellation during the pause ends the retry with the cancellation, not with another run", async () => {
 let runs=0,stop=false;const cancelled=Error("cancelled");
 await expect(retryArtifactCompilerTempfailV1(async()=>{runs++;throw tempfailFailure();},{check:()=>{if(stop)throw cancelled;},report:()=>{},wait:async()=>{stop=true;}})).rejects.toBe(cancelled);
 expect(runs).toBe(1);
 const controller=new AbortController();runs=0;
 await expect(retryArtifactCompilerTempfailV1(async()=>{runs++;controller.abort();throw tempfailFailure();},{check:()=>{if(controller.signal.aborted)throw cancelled;},signal:controller.signal,report:()=>{}})).rejects.toBe(cancelled);
 expect(runs).toBe(1);
});
test("an exhausted budget returns the last tempfail error and a real error after a tempfail is not run again", async () => {
 let runs=0,clock=0;const failure=tempfailFailure();
 await expect(retryArtifactCompilerTempfailV1(async()=>{runs++;clock+=ADMISSION_BOUNDS_V1.queueMilliseconds;throw failure;},{check:()=>{},report:()=>{},wait:async()=>{},now:()=>clock})).rejects.toBe(failure);
 expect(runs).toBe(1);
 const real=Error("Cargo artifact build failed: owner\nerror[E0425]: no");runs=0;
 await expect(retryArtifactCompilerTempfailV1(async()=>{if(++runs===1)throw failure;throw real;},{check:()=>{},report:()=>{},wait:async()=>{}})).rejects.toBe(real);
 expect(runs).toBe(2);
});
