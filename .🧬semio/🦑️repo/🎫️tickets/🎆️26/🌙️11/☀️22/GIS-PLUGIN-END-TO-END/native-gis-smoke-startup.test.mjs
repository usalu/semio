import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { DatabaseSync } from "node:sqlite";
import { test } from "node:test";
import { NativeGisDependencyStoreWait, retryNativeGisComponentPreparation, retryNativeGisStartup, retryableNativeGisStartup } from "./native-gis-smoke-startup.mjs";

const {cases,componentCases}=JSON.parse(await readFile(new URL("./native-gis-smoke-startup-fixture.json",import.meta.url),"utf8"));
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

test("the smoke imports only startup owners that exist",async()=>{
 const source=await readFile(new URL("./verify-native-gis-mcp-catalog.mjs",import.meta.url),"utf8");
 const match=source.match(/import \{([^}]+)\} from \"\.\/native-gis-smoke-startup\.mjs\";/);
 assert.ok(match);const owner=await import("./native-gis-smoke-startup.mjs");
 for(const name of match[1].split(",").map(x=>x.trim()))assert.ok(Object.hasOwn(owner,name),name);
});


test("component readiness retries only the exact GIS pre-creation refusal in the same session", async () => {
  const oracle = new DatabaseSync(":memory:");
  try {
    const classify = oracle.prepare("select $message = ('PLUGIN_UNAVAILABLE: Plugin ' || char(96) || 'gis' || char(96) || ' has no component model yet; the launcher is preparing it, retry in a moment.') as retry");
    for (const row of componentCases) {
      assert.equal(Boolean(classify.get({ $message: row.message }).retry), row.retry, row.label);
      const refusal = new Error(row.message);
      const pauses = [];
      let attempts = 0;
      const policy = { now: () => 0, pause: async ms => pauses.push(ms), maximumMilliseconds: 10, intervalMilliseconds: 5 };
      const create = () => {
        if (++attempts === 1) throw refusal;
        return { status: "SUCCEEDED" };
      };
      if (row.retry) {
        assert.deepEqual(await retryNativeGisComponentPreparation(create, policy), { status: "SUCCEEDED" });
        assert.deepEqual(pauses, [5]);
      } else {
        await assert.rejects(retryNativeGisComponentPreparation(create, policy), error => error === refusal);
        assert.equal(attempts, 1);
      }
    }
  } finally {
    oracle.close();
  }
});
