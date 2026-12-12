import {createHash} from "node:crypto";
import {readFileSync,realpathSync,statfsSync} from "node:fs";
import {resolve} from "node:path";
import {setTimeout as sleep} from "node:timers/promises";
import {pathToFileURL} from "node:url";

const workspace=realpathSync(process.cwd());
const expected=process.argv[2];
if(workspace!=="/Users/ueli/Documents/semio"||process.argv.length!==3||!/^[0-9a-f]{64}$/.test(expected))throw new Error("The Original repository and a verified collector hash are required.");
const directory="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed";
const moduleFor=(file)=>pathToFileURL(resolve(workspace,directory,file)).href;
const collector="📤️promotion/🟦️.ts";
const checkOwner=()=>{if(createHash("sha256").update(readFileSync(new URL(moduleFor(collector)))).digest("hex")!==expected)throw new Error("Collector changed before execution.");};
checkOwner();
const {sealedEntryOfV1,readSealedPointerV1,sealedPolicyV1}=await import(moduleFor("🟦️.ts"));
const {collectSealedStoreV1,withPromotionLockV1}=await import(moduleFor(collector));
checkOwner();
const entry=sealedEntryOfV1(workspace,directory+"/🚪️entry/🟦️.ts",sealedPolicyV1);
const free=()=>{const row=statfsSync(workspace);return row.bavail*row.bsize;};
const signal=AbortSignal.timeout(6000);
const result=await withPromotionLockV1(entry,{
 policy:sealedPolicyV1,signal,sleep:(ms,stop)=>sleep(ms,undefined,{signal:stop}),now:Date.now,
 step:()=>{},served:()=>false,waiting:()=>{},
},async()=>{
 signal.throwIfAborted();checkOwner();
 const pointer=readSealedPointerV1(entry);
 if(!pointer)throw new Error("A valid locked entry pointer is required.");
 const beforeHostBytes=free();
 return {beforeHostBytes,...collectSealedStoreV1(workspace,entry,pointer,Date.now(),sealedPolicyV1),afterHostBytes:free()};
});
console.log(JSON.stringify({kind:"bim-sealed-cache-owner-collection",result:result??null}));
