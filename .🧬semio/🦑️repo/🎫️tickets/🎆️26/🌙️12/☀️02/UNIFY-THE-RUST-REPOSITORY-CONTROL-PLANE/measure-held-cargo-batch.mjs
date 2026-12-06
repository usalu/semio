#!/usr/bin/env bun
/** ⏱️ Pairs the held Cargo selector with and without its admitted Rust file observer on the same captured rows. */
import assert from "node:assert/strict";
import {closeSync,mkdirSync,mkdtempSync,openSync,rmSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {pathToFileURL} from "node:url";

const [build,repo,scratch]=process.argv.slice(2);
const at=(path)=>pathToFileURL(join(build,path)).href;
const {snapshotCaptureV1}=await import(at("📸️snapshot/🟦️.ts"));
const {withSnapshotSourceFileReaderV1}=await import(at("📸️snapshot/🧮️digest/📁️files/🟦️.ts"));
const {readTestFilePolicyV1,TEST_FILE_TOOL_FILES_V1}=await import(at("🔬️test-file/🟦️.ts"));
const {selectedNativeSourceWorkerV1}=await import(at("🌐️remote-execution/🚀️offload/🛰️remote-operation/🧾️native-source/🎯️selection/🧵️.ts"));
const suites=await Bun.file(join(build,"🗂️suites/🔣️.json")).json();
const fixture=await Bun.file(join(build,"🌐️remote-execution/🚀️offload/🛰️remote-operation/🧾️native-source/🎯️selection/🧫️.json")).json();
const {crate,test,contents,helper,helperContents}=fixture.native;
const authorization={...process.env,SEMIO_TOOL_SOURCE_SNAPSHOT:repo,SEMIO_ADMITTED_SOURCE_FILE_OBSERVATION_V2:"1"};
const run=async (additional)=>{
 const dir=mkdtempSync(join(scratch,"cargo-batch-")),root=join(dir,"root"),base=join(dir,"base");
 const rules=readTestFilePolicyV1(),table=rules.tables[0],file=crate+"/"+test;
 const input={
  "Cargo.toml":`[workspace]\nresolver = "2"\nmembers = [${JSON.stringify(crate)}]\n`,
  [crate+"/Cargo.toml"]:'[package]\nname="native-probe"\nversion="0.1.0"\nedition="2021"\n',
  [crate+"/src/lib.rs"]:"pub fn witness() {}\n",[file]:contents,[crate+"/"+helper]:helperContents,
 };
 try{
  const authored={...input,[TEST_FILE_TOOL_FILES_V1.policy]:JSON.stringify({...rules,tables:[table]}),[table.table]:JSON.stringify({version:1,suites:[suites.suites[0]],codeSuites:[],helpers:[]})};
  for(let n=0;n<additional;n++)authored[`${crate}/src/segment-${Math.floor(n/16)}/content-${n}.rs`]=`// ${n} ${"exact byte custody ".repeat(220)}\n`;
  for(const [name,value] of Object.entries(authored)){
   const path=join(root,name);mkdirSync(dirname(path),{recursive:true});writeFileSync(path,value);
  }
  const receipt=await snapshotCaptureV1({root,lane:"fixture"},{base,heavyMembers:[],link:async()=>{},sleep:async()=>{}});
  const descriptor=openSync(join(base,"fixture.manifest.json"),"r");
  try{
   const selection={root:receipt.snapshotRoot,cwd:receipt.snapshotRoot,file,manifest:descriptor,receipt};
   let observed=0;
   const expected=await selectedNativeSourceWorkerV1(selection);
   return await withSnapshotSourceFileReaderV1(authorization,"snapshot:held-cargo-source",async read=>{
    const samples={retained:[],native:[]};
    const probe=async (phase)=>{
     const before=performance.now();
     const actual=await selectedNativeSourceWorkerV1(selection,undefined,undefined,phase==="retained"?undefined:async(...args)=>{
      const files=await read(...args);assert.equal(files.filter(Boolean).length,expected.files);observed++;return files;
     });
     samples[phase].push(performance.now()-before);assert.deepEqual(actual,expected);
    };
    for(let i=0;i<5;i++)for(const phase of i%2?["native","retained"]:["retained","native"])await probe(phase);
    assert.equal(observed,5);
    const median=(values)=>values.toSorted((a,b)=>a-b)[2];
    return {selected:expected.files,digest:expected.digest,samples,medians:{retained:median(samples.retained),native:median(samples.native)}};
   });
  }finally{closeSync(descriptor);}
 }finally{rmSync(dir,{recursive:true,force:true});}
};
for(const additional of [0,512])console.log(JSON.stringify(await run(additional)));
