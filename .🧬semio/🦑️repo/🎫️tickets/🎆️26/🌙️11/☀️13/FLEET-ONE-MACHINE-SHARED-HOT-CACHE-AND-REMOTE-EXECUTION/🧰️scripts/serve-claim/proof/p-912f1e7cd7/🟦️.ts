// manifest 912f1e7cd7fa6f645b76f711af930ab13f4a2b9a5f7e8bda69a219c41a5ae31d
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync} from "node:fs";
import {dirname,join} from "node:path";
import {landBuildOverlayV1,landCheckedScriptsV1,landTypecheckV1} from "../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🔬️gates/🟦️.ts";
import {landCacheDirectoryV1,landOverlayBaseV1,readLandPolicyV1} from "../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts";
import manifest from "./manifest.json" with {type:"json"};

const checkout=(()=>{let directory=import.meta.dir;while(!existsSync(join(directory,"MODULE.bazel"))&&dirname(directory)!==directory)directory=dirname(directory);return directory;})();

test("staged files type-check and staged tests pass inside the overlay of the live checkout",async()=>{
 const limits=readLandPolicyV1(),base=landOverlayBaseV1(checkout,process.env,limits);
 mkdirSync(base,{recursive:true});
 const overlay=mkdtempSync(join(base,"sc-")),bytes=new Map<string,Uint8Array>();
 try{
  for(const row of manifest.entries)bytes.set(row.path,readFileSync(join(import.meta.dir,"blobs",row.after)));
  const changeset={stage:{version:1 as const,id:"proof",lane:"proof",title:"",bases:Object.fromEntries(manifest.entries.map(row=>[row.path,row.base??null])),deletes:[]},entries:manifest.entries.map(row=>({path:row.path,op:"write" as const,base:row.base??null,after:row.after,area:"proof"})),bytes};
  await landBuildOverlayV1(checkout,overlay,changeset,{},limits);
  const scripts=landCheckedScriptsV1(overlay,changeset,landCacheDirectoryV1(checkout,process.env,limits),limits);
  const typed=manifest.typecheck?await landTypecheckV1(overlay,scripts,"en"):{passed:true,lines:["skipped"]};
  console.log("[proof] typecheck "+(typed.passed?"passed":"failed")+" over "+scripts.length+" scripts\n"+typed.lines.slice(0,80).join("\n"));
  const runs=manifest.typecheck?[]:manifest.tests.map(file=>{const run=spawnSync(process.execPath,["test","--timeout","300000",join(overlay,file)],{cwd:overlay,encoding:"utf8",env:{...process.env,SEMIO_TEST_LEVEL:manifest.level},maxBuffer:1<<26});console.log("[proof] "+file+" exit "+run.status+"\n"+(run.stdout+run.stderr).slice(-12000));return run.status;});
  expect(typed.passed,typed.lines.join("\n")).toBe(true);
  expect(runs).toEqual(manifest.typecheck?[]:manifest.tests.map(()=>0));
 }finally{rmSync(overlay,{recursive:true,force:true});}
},3600000);
