import { expect,test } from "bun:test";
import { Database } from "bun:sqlite";
import cases from "./native-name-render-donor-cases.json";

test("abstract publication and one-use activation traces",()=>{
 for(const row of cases){
  let phase="empty",epoch=0,stale=false,result="refused";
  for(const event of row.events){
   switch(event){
    case "admit": phase="pending";break;
    case "ack-current": if(phase==="pending")phase="accepted";break;
    case "selection-change":epoch++;break;
    case "revision-tail":stale=true;break;
    case "cancel":case "replace":phase="retired";break;
    case "claim": result=phase==="accepted"&&epoch===0&&!stale?"transferred":"refused";if(result==="transferred")phase="transferred";break;
    case "claim-foreign":result="refused";break;
    case "claim-unfunded":result="pending";break;
   }
  }
  expect(result,row.id).toBe(row.result);
 }
});

test("sqlite independently evaluates trace preconditions",()=>{
 const db=new Database(":memory:");
 const query=db.query(`WITH e AS (SELECT CAST(key AS INTEGER) i,value v FROM json_each(?1)), last_claim AS (SELECT max(i) i FROM e WHERE v IN ('claim','claim-foreign','claim-unfunded')) SELECT CASE WHEN (SELECT v FROM e,last_claim WHERE e.i=last_claim.i)='claim' AND EXISTS(SELECT 1 FROM e WHERE v='ack-current' AND i<(SELECT i FROM last_claim)) AND NOT EXISTS(SELECT 1 FROM e WHERE v IN ('selection-change','revision-tail','cancel','replace') AND i<(SELECT i FROM last_claim)) AND NOT EXISTS(SELECT 1 FROM e WHERE v='claim' AND i<(SELECT i FROM last_claim)) THEN 'transferred' ELSE 'refused' END result`);
 for(const row of cases)expect((query.get(JSON.stringify(row.events)) as {result:string}).result,row.id).toBe(row.result);
 db.close();
});
