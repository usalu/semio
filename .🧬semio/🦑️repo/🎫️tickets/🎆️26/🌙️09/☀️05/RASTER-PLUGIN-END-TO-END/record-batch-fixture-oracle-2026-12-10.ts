import {Database} from "bun:sqlite";
import {strict as assert} from "node:assert";
const file="🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/🫴️receiving/🧪️tests/🧫️fixtures/record-batch.json";
const f=await Bun.file(file).json();const db=new Database(":memory:");
try{const row=db.query("select length(printf('%.*c', ?, 'x')) as bytes, min(?, ?, ? / 2, ? / 3, 64) as funded").get(f.textBytes,f.textBytes,f.textBytes,f.copyBudget,f.workBudget) as {bytes:number;funded:number};assert.equal(row.bytes,f.textBytes);assert(row.funded>=f.minimumBatchBytes);console.log("RECORD_BATCH_FIXTURE_ORACLE",JSON.stringify(row));}finally{db.close();}
