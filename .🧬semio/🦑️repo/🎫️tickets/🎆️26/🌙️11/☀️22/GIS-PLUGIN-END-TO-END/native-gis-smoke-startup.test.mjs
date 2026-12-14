import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { DatabaseSync } from "node:sqlite";
import { test } from "node:test";
import { NativeGisDependencyStoreWait, retryNativeGisStartup, retryableNativeGisStartup } from "./native-gis-smoke-startup.mjs";

const {cases}=JSON.parse(await readFile(new URL("./native-gis-smoke-startup-fixture.json",import.meta.url),"utf8"));
test("startup disposition agrees with a separate SQLite truth table",()=>{
 const db=new DatabaseSync(":memory:");try {
  const oracle=db.prepare("select coalesce($code=75,0) and not $initialized and $dependencyTimeout as retry");
  for(const row of cases){
   const value=oracle.get({$code:row.code,$initialized:Number(row.initialized),$dependencyTimeout:Number(row.dependencyTimeout)});
   assert.equal(Boolean(value.retry),row.retry,row.label);
   assert.equal(retryableNativeGisStartup(row),row.retry,row.label);
  }
 }finally{db.close();}
});

test("bounded startup waits preserve the original error and never repeat unrelated failures",async()=>{
 const transient=new NativeGisDependencyStoreWait(Error("store")),fatal=Error("contract failure");
 let now=0,calls=0;
 const waits=[],reports=[];
 const policy={now:()=>now,pause:async ms=>{waits.push(ms);now+=ms;},report:ms=>reports.push(ms),maximumMilliseconds:25,intervalMilliseconds:10};
 const success=await retryNativeGisStartup(async()=>{if(++calls<3)throw transient;return "verified";},policy);
 assert.equal(success,"verified");
 assert.deepEqual(waits,[10,10]);
 assert.deepEqual(reports,waits);
 await assert.rejects(retryNativeGisStartup(async()=>{throw fatal;},policy),e=>e===fatal);
 assert.deepEqual(waits,[10,10]);
 await assert.rejects(retryNativeGisStartup(async()=>{throw transient;},policy),e=>e===transient);
 assert.deepEqual(waits,[10,10,10,10,5]);
});
