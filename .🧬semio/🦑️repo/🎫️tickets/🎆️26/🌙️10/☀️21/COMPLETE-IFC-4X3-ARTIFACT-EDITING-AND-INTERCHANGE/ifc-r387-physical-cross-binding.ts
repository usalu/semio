/** 🌐 Runs the staged IFC editing and indexed-texture journey in WebKit and Firefox. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {basename,resolve} from "node:path";
import {plugin} from "bun";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";
import {r387Pin} from "./ifc-r387-browser-sweep.ts";

const site=resolve("../ifc.semio-tech.com"),root=import.meta.dirname,engine=process.env.IFC_STAGED_ENGINE;
assert.ok(engine==="webkit"||engine==="firefox");
assert.equal(resolve(process.env.IFC_POC_TEST_DIR??""),site);
assert.equal(process.env.IFC_POC_TEST_MANIFEST,r387Pin);
await readPinnedStandaloneIfcSite(site,r387Pin);
const files=new Map([
 ["ifc-batched-solid-preview-browser.test.ts","a2adef9d5b3e0d29266229bdf2476cb872c95113b9d8d5cda0e2c074d0cb1eec"],
 ["ifc-texture-pn-browser.test.ts","e7b63f6178eaaf87d7cd9c9c97af56137eb0b08d81db6cc5152ea0edba56ab2e"],
]);
plugin({name:"r387-physical-cross-browser",setup(builder){
 builder.onLoad({filter:/ifc-(?:batched-solid-preview|texture-pn)-browser[.]test[.]ts$/u},async({path})=>{
  const name=basename(path),expected=files.get(name);
  if(!expected||path!==resolve(root,name))return;
  let source=await Bun.file(path).text();
  assert.equal(createHash("sha256").update(source).digest("hex"),expected,path);
  const once=(from:string,to:string)=>{
   assert.equal(source.split(from).length,2,path);
   source=source.replace(from,()=>to);
  };
  once("import {chromium","import {"+engine+" as chromium");
  if(name==="ifc-batched-solid-preview-browser.test.ts")once('resolve(import.meta.dirname,"🗑️generated/batch-solid-auth")',JSON.stringify(site));
  return {contents:source,loader:"ts",resolveDir:root};
 });
}});
