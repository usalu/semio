/** ⏳️ Contract: the history retry agrees on every shared vector with the schema and with an independent SQLite calculation.
 * @see ../🧬️schema/🔣️.json `HistoryRetryCase` */
import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🧫️fixtures/🔣️.json" with {type:"json"};
import {HISTORY_RETRY_POLICY_V1,historyDueV1,historyFailedV1,historyReportedV1,type HistoryRetryV1} from "../🟦️.ts";

for(const row of fixture.cases)test(row.name,()=>{
 const validate=new Ajv({strict:false}).compile({...schema,$ref:"#/definitions/HistoryRetryCase"}),db=new Database(":memory:"),{firstMilliseconds:first,factor,maximumMilliseconds:maximum,reportAttempts}=HISTORY_RETRY_POLICY_V1;
 try{
  expect(validate(row)).toBe(true);
  let held:HistoryRetryV1|undefined;
  for(const step of row.steps){
   const oracle=db.query("WITH RECURSIVE pause(n,ms) AS (SELECT 1,?4 UNION ALL SELECT n+1,min(?6,ms*?5) FROM pause WHERE n<=coalesce(?1,0)) SELECT (?2 IS NULL OR ?3>=?2 OR ?2-?3>?6) due,?3+(SELECT ms FROM pause WHERE n=coalesce(?1,0)+1) next").get(held?.attempts??null,held?.nextMs??null,step.atMs,first,factor,maximum) as {due:number;next:number};
   const due=historyDueV1(held,step.atMs);
   expect(due).toBe(step.due);expect(Boolean(oracle.due)).toBe(step.due);
   if(due)held=step.answered?undefined:historyFailedV1(held,step.atMs);
   if(due&&!step.answered)expect(oracle.next).toBe(held!.nextMs);
   expect(held??null).toEqual(step.row);
   expect(held!==undefined&&historyReportedV1(held)).toBe(step.reported);
   expect(held!==undefined&&held.attempts>=reportAttempts).toBe(step.reported);
  }
 }finally{db.close();}
});
