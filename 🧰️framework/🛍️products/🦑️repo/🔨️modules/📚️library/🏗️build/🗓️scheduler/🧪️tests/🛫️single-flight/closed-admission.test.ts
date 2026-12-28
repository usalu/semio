import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {CallerAnswerV1,createIssuedResourceControlV1,createScriptProcessEnvelope,withIssuedResourceOperationV1,withScriptProcessEnvelope} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {runThroughBreaksV1} from "../../../🧭️invocation/🗓️schedule/🟦️.ts";
import cases from "./closed-admission.json" with {type:"json"};

test("closed Original stops before graph replanning and preserves the first failure",async()=>{
 using db=new Database(":memory:");
 const oracle=db.query<{reads:number},[number]>("SELECT CASE WHEN ?1=1 THEN 0 ELSE 1 END AS reads");
 for(const row of cases){
  let reads=0,runs=0;const failure=row.closed?new Error("first owned failure"):new CallerAnswerV1("recoverable");
  const result=withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"fixture:closed-retry",maximumElapsedMilliseconds:0},{},Date.now()),async original=>{
   const control=createIssuedResourceControlV1(original,"fixture:work",0);
   return runThroughBreaksV1({policy:{breakRetries:1,breakDelayMs:0},first:"same",fingerprintOf:plan=>plan,
    checkRetryAdmission:()=>{createIssuedResourceControlV1(original,"fixture:retry",0);},
    replan:async()=>{reads++;return "changed";},run:async()=>{if(++runs===1)await withIssuedResourceOperationV1(control,async()=>{throw failure;});return {exit:"ok",shared:false};},language:"en",write:()=>{}});
  });
  if(row.closed)await expect(result).rejects.toBe(failure);else expect((await result).exit).toBe("ok");
  expect(runs).toBe(row.closed?1:2);
  expect(oracle.get(Number(row.closed))).toEqual({reads});
  expect(reads).toBe(row.reads);
 }
});
