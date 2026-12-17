import {Database} from "bun:sqlite";
import {strict as assert} from "node:assert";
import cases from "./record-batch-budget-2026-12-10.json" with {type:"json"};
const db=new Database(":memory:");
try {
 const sql=db.query("select case when ? then 0 else min(64, ?, ?, ? / 2, ? / 3) end as value");
 for(const row of cases){
  const proposed=row.cancelled?0:Math.min(64,row.remaining,row.slots,Math.floor(row.copy/2),Math.floor(row.work/3));
  const oracle=(sql.get(Number(row.cancelled),row.remaining,row.slots,row.copy,row.work) as {value:number}).value;
  assert.equal(oracle,row.expected,row.id);assert.equal(proposed,oracle,row.id);
  assert(proposed*2<=row.copy&&proposed*3<=row.work,row.id);
 }
 console.log("RECORD_BATCH_BUDGET_ORACLE",cases.length);
}finally{db.close();}
