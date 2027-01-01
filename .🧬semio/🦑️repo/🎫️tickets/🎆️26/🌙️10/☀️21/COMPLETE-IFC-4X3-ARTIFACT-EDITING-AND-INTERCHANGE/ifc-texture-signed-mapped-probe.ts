/** 🛂 Runs one managed cross-engine verification against the physical R370 checkout. */
import assert from "node:assert/strict";
import {resolve} from "node:path";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";
const physical="/Users/ueli/Documents/ifc.semio-tech.com",pin="8a337375adb78fc2734d38d20a9ae6bf6e262454f2f0f6905248c9354c45b62a";
assert.equal((await readPinnedStandaloneIfcSite(physical,pin)).size,10);
async function run(path:string,env=process.env){
 const command=Bun.spawn(["repo","tools","exec","--light","bun","--","test",resolve(import.meta.dirname,path)],{
  env,stdin:"inherit",stdout:"inherit",stderr:"inherit",
 });
 return command.exited;
}
const signed=await run("ifc-texture-signed-mapped-browser.test.ts",{...process.env,IFC_POC_TEST_DIR:physical,IFC_POC_TEST_MANIFEST:pin});
assert.equal((await readPinnedStandaloneIfcSite(physical,pin)).size,10);
const mixed=await run("ifc-mixed-editor-browser.test.ts");
const shared=await run("ifc-mixed-gpu-frame-browser.test.ts");
const gpu=await run("ifc-mixed-editor-browser.test.ts",{...process.env,IFC_MIXED_GPU_TEST:"1"});
console.log(JSON.stringify({physical:pin,signed,mixed,shared,gpu}));
assert.deepEqual([signed,mixed,shared,gpu],[0,0,0,0]);
