/** 🔒 Rebinds frozen predecessor tests and R370 source imports to the exact R372 qualification. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {plugin} from "bun";
import {captureR372Predecessor,readR372Ordinary} from "./ifc-r372-source-cut.ts";

const root=import.meta.dirname,normal=resolve(root,"🗑️generated/r372-a"),auth=resolve(root,"🗑️generated/r372-auth");
const pin="42e3fa04479139d1c953e33a0ec97c8ff0b775cff752356b9c4d090a635f80d6";
const selected=resolve(process.env.IFC_POC_TEST_DIR??"");assert.ok(selected===normal||selected===auth);assert.equal(process.env.IFC_POC_TEST_MANIFEST,pin);
const base=captureR372Predecessor(readR372Ordinary);assert.ok(base,"Qualification requires the installed exact R370 source cut");
const hash=(text:string)=>createHash("sha256").update(text).digest("hex");
const priorModule=resolve(root,"ifc-standalone-r370-portable.ts");
const guards=new Map([
 [resolve(root,"ifc-r368-normal-open-browser.test.ts"),"91b6c1e32bf05ad76e6b3e01bcd089dfd56300e0622e0e20215452ba40df0876"],
 [resolve(root,"ifc-r369-diagnostics-browser.test.ts"),"65c3b7c6b5b204b3e74bdef8a623e464160072ecb4e7e739a4abede1ef518123"],
]);
plugin({name:"r372-frozen-test-binding",setup(build){
 build.onLoad({filter:/ifc-standalone-r370-portable[.]ts$/u},({path})=>{
  if(path!==priorModule)return;
  assert.equal(hash(readFileSync(path,"utf8")),"1cf295c3d6d3fe05d02168668a7976b469b70dc16cb79336f27e75c1905c7b43");
  return {contents:`export const candidateUpdates=new Map(${JSON.stringify([...base])});`,loader:"ts",resolveDir:root};
 });
 for(const [path,expected] of guards)build.onLoad({filter:new RegExp("^"+path.replace(/[.*+?^${}()|[\]\\]/g,"\\$&")+"$")},()=>{
  assert.equal(selected,normal);let source=readFileSync(path,"utf8");assert.equal(hash(source),expected);
  for(const [before,after] of [["🗑️generated/r369-a","🗑️generated/r372-a"],["8b3ae78d4953dd5db45c30b3dbb63dde03b94cb3a89ca131b907ed0b4b7890d8",pin]]){
   assert.equal(source.split(before).length,2,before);source=source.replace(before,()=>after);
  }
  return {contents:source,loader:"ts",resolveDir:dirname(path)};
 });
}});
