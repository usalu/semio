/** 📶️ Contract: every long phase of the dependency producer names a counter in its progress lines, so the stall rule of the ready stage (the replay is exercised on a real stored group, the stall rule on the real line format) (a line is new when it differs after the elapsed-seconds counters are replaced) cuts a hung phase and never a slow phase that moves: the input replay and the Source endpoint publication of a Windows store take longer than the stall limit. */
import{expect,test}from"bun:test";
import{mkdirSync,mkdtempSync,rmSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{createHash}from"node:crypto";
import{loadProductFunctionsV1}from"../../../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧩️extracted-function/🟦️.ts";
import{withArtifactRelativeDirectoryV1}from"../../../../../../../../../../🔨️modules/📁️filesystem/🧾️observation/📁️descriptor/🟦️.ts";
import{javascriptInstallSchemaV1 as installSchema}from"../../🧱️schemas/🟦️.ts";
import{readyStallTrackerV1}from"../../../../../../🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🌲️process-tree/🟦️.ts";

const line=(resource:string)=>'[script] {"owner":"repository:build","command":"bun:dependency-storage","stage":"running","activity":{"resource":"'+resource+'","mode":"shared","elapsedMs":0}}';

test("the input replay of a stored descriptor group publishes a moving counter while it verifies",async()=>{
 const root=mkdtempSync(join(tmpdir(),"progress-replay-"));
 try{
  mkdirSync(join(root,"j"));
  const published:string[]=[],control={publish:async(event:{resource:string})=>{published.push(event.resource);},yieldContinuation:async()=>{}},eager={...installSchema,$defs:{...installSchema.$defs,SourceOwnerStoreProtocol:{...installSchema.$defs.SourceOwnerStoreProtocol,const:{...installSchema.$defs.SourceOwnerStoreProtocol.const,progressIntervalMilliseconds:0,turnOverheadRatio:0}}}};
  const {stageJavascriptDependencyDescriptorGroupV1,verifyJavascriptDependencyDescriptorGroupV1}=await loadProductFunctionsV1(new URL("../../🟦️.ts",import.meta.url),["javascriptDependencyStoreWorkV1","withJavascriptDependencyProducedDirectoryV1","withJavascriptDependencyInputParentsV1","javascriptDependencyAnchorKeptV1","stageJavascriptDependencyDescriptorGroupV1","verifyJavascriptDependencyDescriptorGroupV1"],{installSchema:eager,readNativeProtectedArtifactInputGroupV1:(value:unknown)=>value,withArtifactRelativeDirectoryV1,createHash,join});
  const bytes=Buffer.from("fixed Source\n"),group={version:1,purpose:"stage-immutable-artifact-input-group",batches:[{version:1,purpose:"stage-fresh-immutable-artifact-inputs",roots:["j/aaaaaaaaaaaaaaaaaaaa"],files:[{root:0,path:"w/0/package.json",bytes:bytes.length,data:bytes.toString("base64"),sha256:createHash("sha256").update(bytes).digest("hex")}]}]};
  const receipt=await stageJavascriptDependencyDescriptorGroupV1(root,group,control,()=>{});
  published.length=0;
  await verifyJavascriptDependencyDescriptorGroupV1(root,receipt,control,()=>{});
  const counters=published.filter(resource=>resource.startsWith("dependencies:store-input-replay:")).map(resource=>Number(resource.slice(resource.lastIndexOf(":")+1)));
  expect(counters.length,"the replay reports").toBeGreaterThan(1);
  expect(counters.every((count,index)=>Number.isSafeInteger(count)&&(index===0||count>=counters[index-1]!)),"the counter never goes back").toBe(true);expect(counters.at(-1)!,"the counter moved over the replay").toBeGreaterThan(counters[0]!);
  const tracker=readyStallTrackerV1();
  expect(published.map(resource=>tracker.observe([line(resource)])).filter(Boolean).length,"each moved counter is progress for the stall rule").toBe(new Set(published).size);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("a moving counter is progress for the stall rule and a repeated line is not",()=>{
 for(const phase of["dependencies:store-input-replay:","dependencies:publish-binding:"]){
  const tracker=readyStallTrackerV1();expect(tracker.observe([line(phase+"64")]),phase+" first").toBe(true);expect(tracker.observe([line(phase+"64")]),phase+" repeated").toBe(false);expect(tracker.observe([line(phase+"128")]),phase+" moved").toBe(true);
 }
 const old=readyStallTrackerV1();expect(old.observe([line("dependencies:store-input-replay")])).toBe(true);expect(old.observe([line("dependencies:store-input-replay")])).toBe(false);
});
