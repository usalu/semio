import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {refuseCachingV1} from "../../../📖️texts/🟦️.ts";
import {withRetainedCargoLaneRetryV1} from "../🟦️.ts";
import fixture from "./retained-lane-retry.json" with {type:"json"};

test.each(fixture)("retained lane retry %#",async row=>{
 const db=new Database(":memory:");
 const oracle=db.query("SELECT CASE WHEN ?1 = 'custody' AND NOT ?2 AND NOT ?3 THEN 2 ELSE 1 END AS attempts").get(row.failure,Number(row.entered),Number(row.cancelled)) as {attempts:number};
 db.close();
 expect(oracle.attempts).toBe(row.attempts);
 const original=refuseCachingV1("failed","cargo.previous-lane-custody-is-unresolved"),fresh=Error("fresh lane failure");
 const first=row.failure==="custody"?original:row.failure==="impostor"?new Error(original.message):new Error("unrelated");
 const controller=new AbortController(),control={signal:controller.signal,remainingMilliseconds:()=>null,publish:()=>{},yieldContinuation:async()=>{}};
 const attempts:boolean[]=[];
 let failure:unknown;
 const result=await withRetainedCargoLaneRetryV1(control,async(freshLane,enter)=>{
  attempts.push(freshLane);
  if(freshLane){if(row.freshFails)throw fresh;enter();return "fresh";}
  if(row.entered)enter();
  if(row.cancelled)controller.abort();
  if(row.failure!=="none")throw first;
  return "warm";
 }).catch(error=>{failure=error;return "failure";});
 expect(attempts).toEqual(row.attempts===2?[false,true]:[false]);
 expect(result).toBe(row.result);
 if(row.result==="failure")expect(failure).toBe(row.attempts===2?fresh:first);
});
