import{expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{mkdtempSync,rmSync,mkdirSync,writeFileSync,utimesSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import vectors from "../🧪️vectors.json" with {type:"json"};
import{readyFluxAgeV1,readyFluxFaultsV1,readySettleV1,readySourceInFluxV1}from"../🟦️.ts";

/** 🌬️ Contract: a stage that fails on a compile or resolve error in a file of the checkout that changed within the recent window is `source-in-flux`, and a stage cuts the live tree only after the tree was quiet; both equal an independent Python implementation over the same language-agnostic vectors.
 * @see ../🧬️schema/🔣️.json */
const here=join(import.meta.dir,"..");
const oracle=()=>{const run=spawnSync("python3",["-I",join(here,"🐍️.py"),join(here,"🧬️schema","🔣️.json"),join(here,"🧪️vectors.json")],{encoding:"utf8"});expect(run.status,run.stderr).toBe(0);return JSON.parse(run.stdout);};
test("the classification of compile and resolve errors equals the vectors and the Python model",()=>{
 const expected=oracle();
 vectors.classify.forEach((row,index)=>{
  const ages=row.ages as Record<string,number>,treeAgeMs=(row as {treeAgeMs?:number}).treeAgeMs??null,actual=readySourceInFluxV1(row.lines,row.root,{ageOf:relative=>ages[relative]??null,treeAgeMs});
  expect(actual,row.name).toEqual(row.want);
  expect(expected.classify[index],row.name).toEqual(row.want);
 });
});
test("the faults a failed stage names (module without file, member without manifest, generated input) equal the vectors and the Python model",()=>{
 const expected=oracle();
 vectors.faults.forEach((row,index)=>{
  expect(readyFluxFaultsV1(row.lines,row.root),row.name).toEqual(row.want);
  expect(expected.faults[index],row.name).toEqual(row.want);
 });
});
test("the real faults of the install log of a worker that met a half-applied tree count as source in flux while the replica applies and stay named failures once it was quiet",()=>{
 const root="/w",member="crates/in-use/Cargo.toml",lines=["error: failed to load manifest for workspace member `/home/u/.l/3f08/c/e2904ebb35a6/crates/in-use`","Caused by:","  failed to read `/home/u/.l/3f08/c/e2904ebb35a6/crates/in-use/Cargo.toml`"];
 expect(readySourceInFluxV1(lines,root,{ageOf:()=>null,treeAgeMs:5000})).toEqual({file:member,code:"workspace-member",ageMs:5000});
 expect(readySourceInFluxV1(lines,root,{ageOf:()=>null,treeAgeMs:F.recentMilliseconds+1})).toBeNull();
 expect(readySourceInFluxV1(lines,root,{ageOf:relative=>relative===member?30000:null})).toEqual({file:member,code:"workspace-member",ageMs:30000});
});
test("the quiet-cut wait equals the vectors and the Python model",()=>{
 const expected=oracle();
 vectors.settle.forEach((row,index)=>{
  const actual=readySettleV1({changedMs:row.changedMs,now:row.now,waitingSinceMs:row.waitingSinceMs});
  expect(actual,row.name).toBe(row.want);
  expect(expected.settle[index],row.name).toBe(row.want);
 });
});
test("the real file age reads the modification time of a file below the root and nothing for a missing one",()=>{
 const root=mkdtempSync(join(tmpdir(),"flux-"));
 try{
  mkdirSync(join(root,"a"));writeFileSync(join(root,"a","b.rs"),"x");utimesSync(join(root,"a","b.rs"),new Date(1000000-4000),new Date(1000000-4000));
  const age=readyFluxAgeV1(root,1000000);
  expect(age("a/b.rs")).toBeGreaterThanOrEqual(3999);expect(age("a/b.rs")).toBeLessThanOrEqual(4001);
  expect(age("a/none.rs")).toBeNull();
  const lines=["error[E0308]: mismatched types",`  --> ${join(root,"a","b.rs")}:1:1`];
  expect(readySourceInFluxV1(lines,root,{ageOf:readyFluxAgeV1(root,1000000+700000)})).toBeNull();
  expect(readySourceInFluxV1(lines,root,{ageOf:readyFluxAgeV1(root,Date.now())})).toBeNull();
  expect(readySourceInFluxV1(lines,root,{ageOf:readyFluxAgeV1(root,1000000+100000)})?.file).toBe("a/b.rs");
 }finally{rmSync(root,{recursive:true,force:true});}
});
import{READY_POLICY_V1 as P,readyDecideV1,readySourceRetryV1,readyTreeRetriesV1}from"../../🟦️.ts";
import{READY_FLUX_POLICY_V1 as F}from"../🟦️.ts";

test("a source-in-flux failure starts again a debounce after the next tree change and a pending quiet window holds the next stage back",()=>{
 expect(readyTreeRetriesV1("source-in-flux")).toBe(true);
 const failure={code:"source-in-flux" as const,atMs:1000,tree:"a",nextAttemptMs:1000+600000};
 expect(readySourceRetryV1(failure,{stamp:"b",changedMs:2000})).toBe(2000+P.sourceTransientDebounceMilliseconds);
 expect(readySourceRetryV1(failure,{stamp:"a",changedMs:2000})).toBe(failure.nextAttemptMs);
 const digest="d".repeat(64),stages=[{name:"workspace",digest:"1".repeat(64)}],base={server:false,digest,stages,done:{},marker:false,repo:false,human:false,lease:"free" as const,inflight:null,memoryOk:true,failure:null,now:50000};
 const held=readyDecideV1({...base,settleMilliseconds:4000});
 expect([held.action,held.code,held.waitMilliseconds]).toEqual(["wait",null,4000]);
 expect(readyDecideV1({...base,settleMilliseconds:0}).action).toBe("run");
 expect(readyDecideV1({...base,inflight:"workspace",settleMilliseconds:4000}).action).toBe("run");
 expect(F.settleMaximumMilliseconds).toBeGreaterThan(F.settleMilliseconds);
});
