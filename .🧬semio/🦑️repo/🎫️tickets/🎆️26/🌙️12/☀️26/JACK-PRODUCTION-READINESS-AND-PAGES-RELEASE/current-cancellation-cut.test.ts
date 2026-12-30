import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {join} from "node:path";
import {test} from "bun:test";
import {Database} from "bun:sqlite";
import {cancellationStage,requireCancellationTranscriptV1} from "./current-cancellation-cut";

test("the checked lock and both native cancellation laws qualify in order",async()=>{
 const sha=async(path:string)=>createHash("sha256").update(new Uint8Array(await Bun.file(join(import.meta.dirname,"🗑️generated",path)).arrayBuffer())).digest("hex");
 const liveEvidence={runId:"20261229T191619663Z-55163-jwk1mj",receiptSha256:"a".repeat(64)},liveLockCut={"Cargo.lock":"b".repeat(64)};
 const lock={stage:cancellationStage,liveEvidence};
 const verdict={
  stage:cancellationStage,
  nativeSourceCut:{manifest:await sha(cancellationStage+"/stage.json"),receipt:await sha("cancellation-"+cancellationStage+"-receipt.json")},
  liveLockCut,
  tests:["scoped_lease_cancellation_reaches_exact_worker_without_poisoning_sibling","plugin_builder_contract_tests_5::mounted_cancellation_laws::mounted_cancelled_lease_delivers_its_physical_receipt_and_restores_caller"],
 };
 const cases=[
  [lock,verdict],
  [verdict,lock],
  [lock,verdict,verdict],
  [lock,{...verdict,tests:verdict.tests.slice(0,1)}],
  [{...lock,stage:"nr3"},verdict],
  [lock,{...verdict,liveLockCut:{"Cargo.lock":"c".repeat(64)}}],
 ];
 const database=new Database(":memory:");
 try{
  for(const rows of cases){
   const encoded=JSON.stringify(rows),lockRow=JSON.stringify(lock),testRow=JSON.stringify(verdict);
   const result=database.query("SELECT json_extract(?1,'$[0]')=?2 AND json_extract(?1,'$[1]')=?3 AND json_array_length(?1)=2 AS accepted").get(encoded,lockRow,testRow) as {accepted:number};
   const log=rows.map(row=>JSON.stringify(row)).join("\n"),check=()=>requireCancellationTranscriptV1(log,liveEvidence,liveLockCut);
   if(result.accepted)assert.doesNotThrow(check);
   else assert.throws(check);
  }
 }finally{database.close()}
});
