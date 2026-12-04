import { Database } from "bun:sqlite";
import { mkdirSync, mkdtempSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { strict as assert } from "node:assert";
import { pathToFileURL } from "node:url";
const load = (file: string) => import(pathToFileURL(join(process.cwd(),file)).href);
const domain = '🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️inputs/💾️storage';
const {openBuildGraphOptionalLedgerV1}=await load(domain+"/📒️ledger/🟨️.mjs");
const {createScriptProcessEnvelope,withScriptProcessEnvelope}=await import("@semio-tech/process/routing");
const {createBuildBootstrapCapabilitiesV1}=await load("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️caller/📤️child/🟦️.ts");
const {scriptCompilerAdmissionControlV1}=await load("🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts");
const schema=await Bun.file(join(domain,"🧬️schema/🔣️.json")).json();
const capabilities=await createBuildBootstrapCapabilitiesV1(process.cwd(),["show","projects"],process.env);
await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"graph-ledger-proof",maximumElapsedMilliseconds:30000},capabilities,Date.now()),async original=>{
 const control=scriptCompilerAdmissionControlV1(original,"graph:ledger-opening-proof",30000);
 const root=realpathSync(mkdtempSync(join(import.meta.dir,"🗑️generated","ledger-open-")));
 const size=32*1024*1024;
 const image={root,maximumPhysicalBytes:size,filesystemBytes:size,recheck:async()=>{},port:{observe:async()=>({root,maximumPhysicalBytes:size})}};
 try{
  mkdirSync(join(root,"inference/np"),{recursive:true});
  writeFileSync(join(root,"inference/np","a".repeat(24)+".json"),"test");
  const ledger=await openBuildGraphOptionalLedgerV1({image,control,leaseDirectory:root,maximumBytes:16,minimumAvailableBytes:8});
  try {
   const peer=new Database(join(root,schema.definitions.OptionalLedger.definitions.Protocol.const.filename));
   try{
    peer.exec("begin exclusive");
    assert.throws(()=>ledger.observe(),(error: any)=>error.code==="SQLITE_BUSY");
    assert.equal(ledger.opening.usedBytes,4);
    assert.equal(ledger.opening.dirty,false);
    assert.ok(Object.isFrozen(ledger.opening));
   }finally{peer.close();}
   assert.deepEqual(ledger.observe(),ledger.opening);
   console.log("Opening observation survived a real exclusive SQLite lock.");
  }finally{ledger.close();}
 }finally{rmSync(root,{recursive:true,force:true});}
});
