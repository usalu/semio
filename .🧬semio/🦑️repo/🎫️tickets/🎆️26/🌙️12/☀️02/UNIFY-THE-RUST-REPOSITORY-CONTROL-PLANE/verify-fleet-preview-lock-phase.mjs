import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {mkdtempSync,mkdirSync,rmSync,writeFileSync} from "node:fs";
import {dirname,join,resolve} from "node:path";
import {fileURLToPath,pathToFileURL} from "node:url";
const ticket=fileURLToPath(new URL(".",import.meta.url));
const root=mkdtempSync(join(ticket,"🗑️generated","cas-lock-"));
const source=path=>pathToFileURL(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build",path)).href;
const {collectCasV1}=await import(source("🗄️cas/🧹️collector/🟦️.ts"));
const {CAS_POLICY_V1}=await import(source("🗄️cas/🧬️schema/🟦️.ts"));
const {createCasStoreV1}=await import(source("🗄️cas/🗃️store/🟦️.ts"));
const {cacheHostFleetCollectorsV1}=await import(source("🧺️fleet-collect/🔌️real/🟦️.ts"));
const {FLEET_COLLECT_POLICY_V1:policy}=await import(source("🧺️fleet-collect/🟦️.ts"));
const {promise:entered,resolve:begin}=Promise.withResolvers(),{promise:quit,resolve:release}=Promise.withResolvers();
const store=createCasStoreV1({root}),bytes=Buffer.from("protected fixture");
const digest=createHash("sha256").update(bytes).digest("hex"),object=store.objectPath(digest);
mkdirSync(dirname(object),{recursive:true});writeFileSync(object,bytes);
const held=collectCasV1({root,dryRun:true,policy:{...CAS_POLICY_V1,checkEvery:1,progressMs:0},role:"proof-owner",
  progress:async()=>{begin();await quit;}});
try{
 await Promise.race([entered,held.then(()=>{throw Error("the holder ended before the barrier");})]);
 const start=performance.now();
 let lock;
 try{
  await cacheHostFleetCollectorsV1(root)[policy.unreferencedPreviewClass]({dryRun:true,signal:AbortSignal.timeout(20000),report:()=>{},advance:()=>{}});
  throw Error("the scoped preview ran behind an owned lock");
 }catch(error){lock=error.casLock;}
 const elapsedMs=Math.round(performance.now()-start);
 assert.equal(lock?.state,"observed");
 assert.equal(lock.pid,process.pid);
 assert.equal(lock.role,"proof-owner");
 assert.ok(policy.unreferencedPreviewLockMilliseconds-100<=elapsedMs&&elapsedMs<15000);
 assert.deepEqual(await store.has([digest]),[true]);
 console.log(JSON.stringify({version:1,elapsedMs,configuredLockMs:policy.unreferencedPreviewLockMilliseconds,lock,objectRetained:true}));
}finally{release();await held;rmSync(root,{recursive:true,force:true});}
