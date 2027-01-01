/** 🔒 Rebinds two frozen R369 tests to the exact normal R370 package. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {plugin} from "bun";
const root=import.meta.dirname,normal=resolve(root,"🗑️generated/r370-a"),pin="8a337375adb78fc2734d38d20a9ae6bf6e262454f2f0f6905248c9354c45b62a";
assert.equal(resolve(process.env.IFC_POC_TEST_DIR??""),normal);assert.equal(process.env.IFC_POC_TEST_MANIFEST,pin);
const guards=new Map([
 [resolve(root,"ifc-r368-normal-open-browser.test.ts"),"91b6c1e32bf05ad76e6b3e01bcd089dfd56300e0622e0e20215452ba40df0876"],
 [resolve(root,"ifc-r369-diagnostics-browser.test.ts"),"65c3b7c6b5b204b3e74bdef8a623e464160072ecb4e7e739a4abede1ef518123"],
]);
plugin({name:"r370-frozen-test-binding",setup(build){
 for(const [path,digest] of guards)build.onLoad({filter:new RegExp("^"+path.replace(/[.*+?^${}()|[\]\\]/g,"\\$&")+"$")},()=>{
  let source=readFileSync(path,"utf8");assert.equal(createHash("sha256").update(source).digest("hex"),digest,path);
  for(const [before,after] of [["🗑️generated/r369-a","🗑️generated/r370-a"],["8b3ae78d4953dd5db45c30b3dbb63dde03b94cb3a89ca131b907ed0b4b7890d8",pin]]){
   assert.equal(source.split(before).length,2,before);source=source.replace(before,()=>after);
  }
  return {contents:source,loader:"ts",resolveDir:dirname(path)};
 });
}});
