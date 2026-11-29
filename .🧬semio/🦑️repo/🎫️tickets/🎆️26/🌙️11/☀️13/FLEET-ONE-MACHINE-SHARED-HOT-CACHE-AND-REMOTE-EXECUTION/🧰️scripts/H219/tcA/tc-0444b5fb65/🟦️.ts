// manifest 0444b5fb65de69a07ccdacb0799252fe553f998aeb7a165884c04749c5dbc0d7: the digest of this file names the build, so a worker waits for the matching replica of the folder
import {expect,test} from "bun:test";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync} from "node:fs";
import {dirname,join} from "node:path";
import {landBuildOverlayV1,landCheckedScriptsV1,landTypecheckV1} from "../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🔬️gates/🟦️.ts";
import {landCacheDirectoryV1,landOverlayBaseV1,readLandPolicyV1} from "../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts";
import manifest from "./manifest.json" with {type:"json"};

const checkout=(()=>{let directory=import.meta.dir;while(!existsSync(join(directory,"MODULE.bazel"))&&dirname(directory)!==directory)directory=dirname(directory);return directory;})();

test("the staged files type-check in the overlay of the live checkout with the staged bytes",async()=>{
 const limits=readLandPolicyV1(),base=landOverlayBaseV1(checkout,process.env,limits);
 mkdirSync(base,{recursive:true});
 const overlay=mkdtempSync(join(base,"tc-")),bytes=new Map<string,Uint8Array>();
 try{
  for(const row of manifest.entries)bytes.set(row.path,readFileSync(join(import.meta.dir,"blobs",row.after)));
  const changeset={stage:{version:1 as const,id:"proof",lane:"proof",title:"",bases:Object.fromEntries(manifest.entries.map(row=>[row.path,row.base??null])),deletes:[]},entries:manifest.entries.map(row=>({path:row.path,op:"write" as const,base:row.base??null,after:row.after,area:"proof"})),bytes};
  await landBuildOverlayV1(checkout,overlay,changeset,{},limits);
  const scripts=landCheckedScriptsV1(overlay,changeset,landCacheDirectoryV1(checkout,process.env,limits),limits);
  expect(scripts.length).toBeGreaterThan(0);
  const result=await landTypecheckV1(overlay,scripts,"en");
  console.log("checked "+scripts.length+" scripts");
  expect(result.passed,result.lines.join("\n")).toBe(true);
 }finally{rmSync(overlay,{recursive:true,force:true});}
},3600000);
