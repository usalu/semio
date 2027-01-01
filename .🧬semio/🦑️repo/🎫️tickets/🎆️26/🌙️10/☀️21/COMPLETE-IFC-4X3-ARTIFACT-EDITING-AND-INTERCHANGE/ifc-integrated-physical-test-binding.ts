/** 🧪 Binds the certified IFC type preview to the physical Pages checkout. */
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {plugin} from "bun";
import {integratedPin} from "./ifc-integrated-release-evidence.ts";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";

const directory=resolve("../ifc.semio-tech.com");
assert.equal(resolve(process.env.IFC_POC_TEST_DIR??""),directory);
assert.equal(process.env.IFC_POC_TEST_MANIFEST,integratedPin);
await readPinnedStandaloneIfcSite(directory,integratedPin);
const root=import.meta.dirname;
const testFile=resolve(root,"ifc-certified-type-app-browser.test.ts");
plugin({name:"physical-ifc-type-preview",setup(build){
 build.onLoad({filter:/[/\\]ifc-certified-type-app-browser[.]test[.]ts$/u},({path})=>{
  if(path!==testFile)return;
  const original=readFileSync(path,"utf8");
  assert.equal(new Bun.CryptoHasher("sha256").update(original).digest("hex"),"13a3765c2121211da9f37f8e25fe209cb7bed3bfbff42a2c988cb3dab47db8e7");
  const source=original.replace('resolve(import.meta.dirname,"🗑️generated/type-solid-auth")',JSON.stringify(directory))
   .replace("e6816c3311d1691c8de26e0175354ef572f3685212aab8b11ed762aa8ddac6c3",integratedPin);
  assert.notEqual(source,original);
  return {contents:source,loader:"ts",resolveDir:root};
 });
}});
