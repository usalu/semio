/** 🧰 Prepares and publishes the R358 regression corpus against an exact R352 base. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile,mkdir,rename,writeFile} from "node:fs/promises";
import {dirname,resolve} from "node:path";
import {browserSuiteFingerprint} from "./ifc-browser-suite-evidence.ts";
import {columnQtoRegressionUpdates} from "./ifc-column-qto-regression-overlay.ts";
import {r336QtoRegressionUpdates} from "./ifc-r336-qto-regression-overlay.ts";

const directory=import.meta.dirname,output=resolve(directory,"🗑️generated/r358-registry");
const registry=resolve(directory,"ifc-browser-suite.json");
const hash=(text:string)=>createHash("sha256").update(text).digest("hex");
const current=await readFile(registry,"utf8"),suite=JSON.parse(current);
assert.equal(suite.files.length,393);
assert.equal(await browserSuiteFingerprint(),"8452dbef739dc842d70fa3757f0e28bf24fd03aa7c928770bcb17222187954d4");
const virtual=r336QtoRegressionUpdates(columnQtoRegressionUpdates());
assert.equal(virtual.size,10);
const features=[
  "ifc4-rail-foot-independent.test.ts","ifc4-rail-depth-stale-property-browser.test.ts",
  "ifc4-column-qto-independent.test.ts","ifc4-column-qto-browser.test.ts",
  "ifc4-column-qto-mixed-text-browser.test.ts","ifc4-column-qto-successive-worker.test.ts",
  "ifc-measure-keyboard-browser.test.ts","ifc4-inch-measurement-browser.test.ts",
];
for(const name of features){
  assert.ok(!suite.files.includes(name),name);
  assert.ok((await readFile(resolve(directory,name))).length>0,name);
}
const pending=[...virtual].map(([path,after])=>{
  assert.equal(dirname(path),directory);
  return {path,after};
});
pending.push({path:registry,after:JSON.stringify({...suite,files:[...suite.files,...features]},null,2)+"\n"});
assert.equal(new Set(pending.map(e=>e.path)).size,pending.length);
await mkdir(output,{recursive:true});
const rows=await Promise.all(pending.map(async (e,i)=>{
  const before=await readFile(e.path,"utf8"),file=resolve(output,String(i)+"-current"),next=resolve(output,String(i)+"-next");
  assert.notEqual(before,e.after,e.path);
  return {...e,before,file,next};
}));
if(process.argv.includes("--apply")){
  for(const row of rows){
    await writeFile(row.file,row.before,{flag:"wx"});
    await writeFile(row.next,row.after,{flag:"wx"});
  }
  for(const row of rows)assert.equal(await readFile(row.path,"utf8"),row.before,row.path);
  const installed:typeof rows=[];
  try{
    for(const row of rows){
      assert.equal(await readFile(row.path,"utf8"),row.before,row.path);
      await rename(row.next,row.path);
      installed.push(row);
    }
    for(const row of rows)assert.equal(await readFile(row.path,"utf8"),row.after,row.path);
  }catch(error){
    for(const row of installed.reverse())if(await readFile(row.path,"utf8")===row.after)await rename(row.file,row.path);
    throw error;
  }
}
console.log(JSON.stringify({applied:process.argv.includes("--apply"),files:suite.files.length+features.length,sourceChanges:virtual.size,registry:hash(rows.at(-1)!.after)}));
