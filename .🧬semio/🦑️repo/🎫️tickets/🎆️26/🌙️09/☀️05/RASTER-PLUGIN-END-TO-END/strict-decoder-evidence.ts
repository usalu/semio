import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {join,resolve} from "node:path";
const generated=join(import.meta.dir,"🗑️generated"),outer="20261213T184857202Z-31469-b4xuzv",inner="20261213T185235388Z-35224-t2btju";
const test="png_decoding::tests::png_animation_policy_preserves_generic_and_rejects_raster_after_crc";
const expectedReceipt="215a29725d311aff06f77d0e389ac0c6ffcbcce42981dfaa8e9ec377c7c05fd4";
export async function assertActualStrictDecoderEvidence(){
 for(const id of [outer,inner]){const run=JSON.parse(await readFile(join(".cache/f/runs",id,"run.json"),"utf8"));assert.equal(run.exitCode,0,"actual decoder run failed: "+id)}
 const log=await readFile(join(".cache/f/runs",outer,"output.log"),"utf8");
 assert(log.includes("test "+test+" ... ok"),"exact decoder passing test absent");
 assert(/test result: ok[.] 1 passed; 0 failed;/.test(log),"decoder test count absent");
 const capture=JSON.parse(await readFile(join(generated,"apng-png-test-capture.json"),"utf8"));assert.equal(capture.exit.status,0);assert(capture.command.includes(test));assert.equal(capture.receipt.sha256,expectedReceipt);
 const receiptBytes=await readFile(resolve(capture.receipt.path));assert.equal(new Bun.CryptoHasher("sha256").update(receiptBytes).digest("hex"),expectedReceipt);
 const receipt=JSON.parse(receiptBytes.toString("utf8"));const normalize=(value:string)=>value.replaceAll("\\\\","/");
 const rows=receipt.inputs.filter((r:any[])=>r[1]==="file").map((r:any[])=>({path:normalize(receipt.strings[r[0]]),sha:r[2]}));
 for(const [suffix,sha] of [["🧰️framework/🔨️modules/🔲️pixels/📷️png/📥️decode/🦀️.rs","b74bc4137fef2c21d11e681b28437ce1671282ec9ff9262555ad1d839487c2bf"],["🧰️framework/🔨️modules/🔲️pixels/📷️png/📥️decode/🧪️tests/🦀️.rs","b7e7efa2e1754f8279bf5fb660c7541da3d5b073c8e171940ddf738ed8c3fd01"]]){const found=rows.filter((row:any)=>row.path.endsWith("/"+normalize(suffix)));assert.equal(found.length,1,"decoder receipt source count");assert.equal(found[0].sha,sha,"decoder receipt source mismatch")}
 return {outer,inner,test,receiptSha256:expectedReceipt};
}
if(import.meta.main)console.log("[ACTUAL STRICT DECODER]",JSON.stringify(await assertActualStrictDecoderEvidence()));
