import {expect, test} from "bun:test";
import {join} from "node:path";
import cases from "./🔣️.json" with {type:"json"};
import {queueBlockingIndexV1,queueMayProceedV1} from "../../🟦️.ts";

test("queue progress names the first actual barrier",()=>{
 const oracle=Bun.spawnSync(["python3","-I",join(import.meta.dirname,"🐍️model.py"),join(import.meta.dirname,"🔣️.json")]);
 expect(oracle.exitCode).toBe(0);
 const expected=JSON.parse(oracle.stdout.toString()) as Record<string,number|null>;
 for(const row of cases){
  const requester={pid:99,mode:row.mode as "shared"|"exclusive",sharedCohort:row.cohort,yielding:false,holdsShared:row.held};
  const ahead=row.ahead.map(([mode,sharedCohort,yielding,age],pid)=>({pid,mode:mode as "shared"|"exclusive",sharedCohort:sharedCohort as boolean,yielding:yielding as boolean,arrivedAtMs:1000-(age as number)}));
  const blocker=queueBlockingIndexV1(requester,ahead,1000,row.preference);
  expect(expected[row.id],row.id).toBe(row.expected);
  expect(blocker??null,row.id).toBe(expected[row.id]);
  expect(blocker===undefined,row.id).toBe(queueMayProceedV1(requester,ahead,1000,row.preference));
 }
});
