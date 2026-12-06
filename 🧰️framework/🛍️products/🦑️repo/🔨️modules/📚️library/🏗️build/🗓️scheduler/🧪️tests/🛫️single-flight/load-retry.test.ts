import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {runThroughBreaksV1} from "../../../🧭️invocation/🗓️schedule/🟦️.ts";
import cases from "./load-retry.json" with {type:"json"};

test("only the owner of a recoverable failure requests a new graph",async()=>{
 using db=new Database(":memory:");
 const oracle=db.query<{reads:number},[string]>("SELECT CASE WHEN ?1='scheduler' THEN 1 ELSE 0 END AS reads");
 for(const row of cases){
  let reads=0;
  const error=Object.assign(new Error(row.message),{name:row.name});
  const result=runThroughBreaksV1({policy:{breakRetries:2,breakDelayMs:0},first:"same",fingerprintOf:plan=>plan,
   replan:async()=>{reads++;return "same";},run:async()=>{throw error;},language:"en",write:()=>{}});
  await expect(result).rejects.toBe(error);
  expect(oracle.get(row.owner)).toEqual({reads});
 }
});
