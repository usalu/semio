/** 🧪 Runs the retained authored spline box journey against the selected exact release. */
import assert from "node:assert/strict";
import {resolve} from "node:path";
import {plugin} from "bun";
const root=import.meta.dirname;
plugin({name:"authenticated-spline-box-proof",setup(builder){
 builder.onLoad({filter:/ifc-certified-type-app-browser[.]test[.]ts$/u},async({path})=>{
  if(path!==resolve(root,"ifc-certified-type-app-browser.test.ts"))return;
  let source=await Bun.file(path).text();
  assert.equal(new Bun.CryptoHasher("sha256").update(source).digest("hex"),"13a3765c2121211da9f37f8e25fe209cb7bed3bfbff42a2c988cb3dab47db8e7");
  const once=(from:string,to:string)=>{
   assert.equal(source.split(from).length,2,path);
   source=source.replace(from,()=>to);
  };
  once('resolve(import.meta.dirname,"🗑️generated/type-solid-auth")','resolve(process.env.IFC_POC_TEST_DIR??"")');
  once('"e6816c3311d1691c8de26e0175354ef572f3685212aab8b11ed762aa8ddac6c3"','(process.env.IFC_POC_TEST_MANIFEST??"")');
  once('   const bytes=Buffer.from(await makeMappedAuthoredBox());','   await page.locator("#editor:visible").waitFor();\n   await page.locator("#file:enabled").waitFor({state:"attached"});\n   const bytes=Buffer.from(await makeMappedAuthoredBox());');
  return {contents:source,loader:"ts",resolveDir:root};
 });
}});
