import{expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{join}from"node:path";
import vectors from "../🧪️vectors.json" with {type:"json"};
import{readyLockHeldDigestV1,readyLockHoldTextV1,readyLockHoldTransitionV1,readyLockHoldV1}from"../🟦️.ts";

/** 🧷️ Contract: the hold of a dependency stage on its last passed digest while the lock and the manifests disagree is bounded and equals an independent Python implementation over the same language-agnostic vectors.
 * @see ../🧬️schema/🔣️.json */
const here=join(import.meta.dir,"..");
const oracle=()=>{const run=spawnSync("python3",["-I",join(here,"🐍️.py"),join(here,"🧬️schema","🔣️.json"),join(here,"🧪️vectors.json")],{encoding:"utf8"});expect(run.status,run.stderr).toBe(0);return JSON.parse(run.stdout);};
test("the bounded hold equals the vectors and the Python model",()=>{
 const expected=oracle();
 vectors.hold.forEach((row,index)=>{expect(readyLockHoldV1({coherent:row.coherent,now:row.now,since:row.since}),row.name).toEqual(row.want);expect(expected.hold[index],row.name).toEqual(row.want);});
});
test("the counted digest equals the vectors and the Python model",()=>{
 const expected=oracle();
 vectors.digest.forEach((row,index)=>{expect(readyLockHeldDigestV1({hold:row.hold,live:row.live,passed:row.passed}),row.name).toBe(row.want);expect(expected.digest[index],row.name).toBe(row.want);});
});
test("the transitions equal the vectors and the Python model and their words are bilingual",()=>{
 const expected=oracle();
 vectors.transition.forEach((row,index)=>{expect<string|null>(readyLockHoldTransitionV1(row.before,row.after),row.name).toBe(row.want);expect(expected.transition[index],row.name).toBe(row.want);});
 for(const kind of["held","released","expired"] as const)expect(readyLockHoldTextV1(kind,"dependencies")).toMatch(/dependencies.* \/ .*dependencies/u);
});
import{mkdtempSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{readyLockCoherentV1}from"../🟦️.ts";

test("the real probe agrees with the repo's own frozen-lock comparison on a checkout",()=>{
 const root=mkdtempSync(join(tmpdir(),"lock-hold-"));
 try{
  expect(readyLockCoherentV1(root)).toBe(true);
  const lock=(range:string|null)=>JSON.stringify({lockfileVersion:1,workspaces:{"":{name:"r",...range===null?{}:{dependencies:{x:range}}}},packages:{}});
  writeFileSync(join(root,"package.json"),JSON.stringify({name:"r",dependencies:{x:"1"}}));
  writeFileSync(join(root,"bun.lock"),lock("1"));
  expect(readyLockCoherentV1(root)).toBe(true);
  writeFileSync(join(root,"bun.lock"),lock(null));
  expect(readyLockCoherentV1(root)).toBe(false);
  writeFileSync(join(root,"package.json"),"{");
  expect(readyLockCoherentV1(root)).toBe(false);
 }finally{rmSync(root,{recursive:true,force:true});}
});
