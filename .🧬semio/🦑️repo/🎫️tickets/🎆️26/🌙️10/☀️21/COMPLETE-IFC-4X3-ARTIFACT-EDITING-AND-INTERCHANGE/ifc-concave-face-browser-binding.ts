/** 🧪 Runs the same silhouette and export proof with two explicitly concave caps. */
import assert from "node:assert/strict";
import {resolve} from "node:path";
import {plugin} from "bun";
const root=import.meta.dirname;
plugin({name:"authenticated-concave-face-journey",setup(builder){
 builder.onLoad({filter:/ifc-reentrant-shell-preview-browser[.]test[.]ts$/u},async({path})=>{
  if(path!==resolve(root,"ifc-reentrant-shell-preview-browser.test.ts"))return;
  let source=await Bun.file(path).text();
  assert.equal(new Bun.CryptoHasher("sha256").update(source).digest("hex"),"1a58875c0bf9ab298d15ce33669742f2e013e4f78d8b7ba4564204dfdce7df7b");
  const once=(from:string,to:string)=>{
   assert.equal(source.split(from).length,2,path);
   source=source.replace(from,()=>to);
  };
  once('import {makeReentrantShellFixture} from "./ifc-reentrant-shell-fixture.ts";','import {makeConcaveFaceShellFixture as makeReentrantShellFixture} from "./ifc-concave-face-shell-fixture.ts";');
  once('a native reentrant IFC shell retains its notch in placed and type views','explicit concave IFC faces retain the notch in placed and type views');
  once('"reentrant-shell.ifc"','"concave-face-shell.ifc"');
  return {contents:source,loader:"ts",resolveDir:root};
 });
}});
