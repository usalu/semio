import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import rows from "./🔣️.json";
import { retryArtifactCompilerFullV1 } from "../../💽️recovery/🟦️.ts";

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
