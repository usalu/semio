/** 🧪️ Runs the acceptance hold against the authored bounded-blob reader in both browser engines. */
import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { readFile } from "node:fs/promises";
import { join,resolve } from "node:path";
import { installMobileImportGateV1 } from "./mobile-import-gate-jan01.mjs";
const tests=resolve("✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser"),require=createRequire(join(tests,"🟦️.mjs"));
const {repoCacheDirectory}=require(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📍️path/🟦️.ts"));
process.env.PLAYWRIGHT_BROWSERS_PATH??=repoCacheDirectory(process.cwd(),"tools","ms-playwright");
const {chromium,webkit}=require("playwright");
const source=await readFile(new URL("./🗑️generated/mobile-bounded-blob.js",import.meta.url),"utf8");
for(const [name,engine] of [["chromium",chromium],["webkit",webkit]]){
 const browser=await engine.launch({headless:true});
 try{
  const context=await browser.newContext({viewport:{width:390,height:844},...(name==="chromium"?{isMobile:true,hasTouch:true}:{hasTouch:true})});
  await context.addInitScript(installMobileImportGateV1);const page=await context.newPage();await page.goto("about:blank");
  const answer=await page.evaluate(async code=>{
   const reader=await import("data:text/javascript;base64,"+code);
   const input=new Uint8Array(1_048_580);input.set([9,8,7,6],1_048_576);
   const file=new File([input],"fixture.png",{type:"image/png"});globalThis.__mobileImportGate.target=file.size;
   const first=new Uint8Array(await reader.readBlobSliceV1(file.slice(0,4),new AbortController().signal));
   const cancel=new AbortController();let outcome="pending";
   const cancelled=reader.readBlobSliceV1(file.slice(1_048_576),cancel.signal).then(()=>{outcome="resolved";},()=>{outcome="cancelled";});
   await Promise.resolve();const heldBefore=globalThis.__mobileImportGate.held;cancel.abort();await cancelled;
   const second=reader.readBlobSliceV1(file.slice(1_048_576),new AbortController().signal);
   let settled=false;second.then(()=>{settled=true;});await Promise.resolve();const beforeRelease=settled;
   globalThis.__mobileImportGate.release();const bytes=[...new Uint8Array(await second)];
   return {first:[...first],outcome,heldBefore,beforeRelease,bytes,held:globalThis.__mobileImportGate.held,released:globalThis.__mobileImportGate.released};
  },Buffer.from(source).toString("base64"));
  assert.deepEqual(answer,{first:[0,0,0,0],outcome:"cancelled",heldBefore:1,beforeRelease:false,bytes:[9,8,7,6],held:2,released:true});
  console.log(JSON.stringify({engine:name,version:browser.version(),result:"passed",...answer}));await context.close();
 }finally{await browser.close();}
}
