/** 🖥️ Binds the shared-map browser proof to the physical R387 Pages checkout. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {resolve} from "node:path";
import {plugin} from "bun";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";
import {r387Pin} from "./ifc-r387-browser-sweep.ts";

const directory=resolve("../ifc.semio-tech.com"),root=import.meta.dirname;
assert.equal(resolve(process.env.IFC_POC_TEST_DIR??""),directory);
assert.equal(process.env.IFC_POC_TEST_MANIFEST,r387Pin);
await readPinnedStandaloneIfcSite(directory,r387Pin);
const file=resolve(root,"ifc-batched-solid-preview-browser.test.ts");
plugin({name:"r387-physical-ifc-proof",setup(builder){
 builder.onLoad({filter:/ifc-batched-solid-preview-browser[.]test[.]ts$/u},async({path})=>{
  if(path!==file)return;
  const bytes=await Bun.file(file).text();
  const expected="a2adef9d5b3e0d29266229bdf2476cb872c95113b9d8d5cda0e2c074d0cb1eec";
  assert.equal(createHash("sha256").update(bytes).digest("hex"),expected);
  const source='resolve(import.meta.dirname,"🗑️generated/batch-solid-auth")';
  assert.equal(bytes.split(source).length,2);
  return {contents:bytes.replace(source,()=>JSON.stringify(directory)),loader:"ts",resolveDir:root};
 });
}});
