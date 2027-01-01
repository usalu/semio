/** 🧪 Binds property-set history to the physical Pages release inventory. */
import assert from "node:assert/strict";
import {resolve} from "node:path";
import {plugin} from "bun";
const root=import.meta.dirname;
plugin({name:"physical-ifc-property-set-history",setup(builder){
 builder.onLoad({filter:/ifc-property-set-rename-browser[.]test[.]ts$/u},async({path})=>{
  if(path!==resolve(root,"ifc-property-set-rename-browser.test.ts"))return;
  let source=await Bun.file(path).text();
  assert.equal(new Bun.CryptoHasher("sha256").update(source).digest("hex"),"03a22cd1ed3aef52fb5e56ac0bc997cf4351ac1a9248a51f077cdfc97c5f6349");
  const once=(from:string,to:string)=>{
   assert.equal(source.split(from).length,2,path);
   source=source.replace(from,()=>to);
  };
  once('import { inspectStandaloneIfcPages } from "./ifc-standalone-inventory.ts";','import { readPinnedStandaloneIfcSite } from "./ifc-pinned-standalone-site.ts";');
  once('expect((await inspectStandaloneIfcPages(directory)).sha256).toBe(pin);','expect((await readPinnedStandaloneIfcSite(directory,pin)).size).toBe(10);');
  return {contents:source,loader:"ts",resolveDir:root};
 });
}});
