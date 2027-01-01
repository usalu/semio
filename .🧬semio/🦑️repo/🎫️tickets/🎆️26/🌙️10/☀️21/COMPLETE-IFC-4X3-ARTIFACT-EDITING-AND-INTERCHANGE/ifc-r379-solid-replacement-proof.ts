/** 🔄 Replays native AdvancedBrep inspection through the visible replacement confirmation. */
import assert from "node:assert/strict";
import {resolve} from "node:path";
import {plugin} from "bun";
import {integratedCandidate,integratedPin} from "./ifc-integrated-release-evidence.ts";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";

const source=resolve(import.meta.dirname,"ifc-authored-solid-app-browser.test.ts");
assert.equal(resolve(process.env.IFC_POC_TEST_DIR??""),integratedCandidate);
assert.equal(process.env.IFC_POC_TEST_MANIFEST,integratedPin);
await readPinnedStandaloneIfcSite(integratedCandidate,integratedPin);
let body=await Bun.file(source).text();
assert.equal(new Bun.CryptoHasher("sha256").update(body).digest("hex"),"fff109629c7a3912a5f2b4435c53ef9570bdca54b46c88b5a8e6bc50de273ed5");
const once=(before:string,after:string)=>{
 assert.equal(body.split(before).length,2,before);
 body=body.replace(before,()=>after);
};
once('resolve(import.meta.dirname,"🗑️generated/closed-solid-auth")',JSON.stringify(integratedCandidate));
once("eff324b479be0fb453932b96e09b3373acff727f50626062550e7f4cbf8ad41b",integratedPin);
once('   await open(page,"authored-curved-cube.ifc",cube);',`   await page.locator("#file").setInputFiles({name:"authored-curved-cube.ifc",buffer:cube,mimeType:"application/x-ifc"});
   const confirm=page.locator("#replace-model-confirm");
   const filename=page.locator("#document-filename").filter({hasText:"authored-curved-cube.ifc"});
   await confirm.or(filename).first().waitFor({state:"visible"});
   if(await confirm.isVisible())await confirm.click();
   await filename.waitFor({state:"visible"});`);
plugin({name:"r379-closed-solid-replacement-proof",setup(builder){
 builder.onLoad({filter:/ifc-authored-solid-app-browser[.]test[.]ts$/u},({path})=>
  path===source?{contents:body,loader:"ts",resolveDir:import.meta.dirname}:undefined);
}});
