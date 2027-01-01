/** 🧪 Runs the retained planar preview journey on actual macOS WebKit. */
import assert from "node:assert/strict";
import {resolve} from "node:path";
import {plugin} from "bun";
const root=import.meta.dirname;
plugin({name:"ifc-planar-webkit",setup(builder){
 builder.onLoad({filter:/ifc-planar-browser-proof[.]ts$/u},async({path})=>{
  if(path!==resolve(root,"ifc-planar-browser-proof.ts"))return;
  const source=await Bun.file(path).text(),entry="import {chromium,type Page}";
  assert.equal(new Bun.CryptoHasher("sha256").update(source).digest("hex"),"d82791771169e212f8c867ab6f7e426b7cb7b99ce5953358977248c4072099aa");
  assert.equal(source.split(entry).length,2);
  return {contents:source.replace(entry,"import {webkit as chromium,type Page}"),loader:"ts",resolveDir:root};
 });
}});
