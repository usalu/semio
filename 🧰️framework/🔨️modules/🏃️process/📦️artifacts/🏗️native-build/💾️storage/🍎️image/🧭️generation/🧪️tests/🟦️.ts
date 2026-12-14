/** 🧭️ Tests for the generation-indexed mounts of a partition image: the plan of every case against an independent oracle and the recorded answer, and the laws that make a retirement need no quiescent moment. */
import{expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{existsSync,mkdirSync,mkdtempSync,readFileSync,realpathSync,rmSync,writeFileSync}from"node:fs";
import{join}from"node:path";
import{acquireResourceLease}from"../../../../../../🔒️leases/🟦️.ts";
import{testScratchRootV1}from"../../../../../../🧪️testing/🏖️sandbox/🟦️.ts";
import {requireTestToolV1}from"../../../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import{validateJsonSchemaSubset}from"../../../../../../../🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from"../🧬️schema/🔣️.json"with{type:"json"};
import corpus from"./🔣️.json"with{type:"json"};
import{NATIVE_IMAGE_GENERATION_V1,nativeImageGenerationSuffixV1,nativeImageGenerationPlanV1,nativeImageGenerationResolveV1,nativeImageAsideNamesV1,nativeImageGenerationRetireVerdictV1,retireNativeImageGenerationDirectoryV1,nativeImageAsideNameV1,surveyNativeImageAsidesV1,reapNativeImageAsidesV1,removeNativeImageAsideV1,withNativeImageGenerationV1,nativeImageGenerationDirectoryV1,nativeImageGenerationCurrentDirectoryV1,nativeImageGenerationLedgerPathV1,appendNativeImageGenerationEventV1,readNativeImageGenerationEventsV1,type NativeImageGenerationEventV1}from"../🟦️.ts";
const GiB=1073741824;
const oracle=(()=>{
 const python=requireTestToolV1("python");
 const result=spawnSync(python,["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"..","🧬️schema","🔣️.json"),join(import.meta.dir,"🔣️.json")],{encoding:"utf8"});
 if(result.status!==0)throw result.error??Error(result.stderr);return JSON.parse(result.stdout) as{plans:unknown[];asides:string[][];retirements:string[]};
})();
const planOf=(row:typeof corpus.cases[number])=>nativeImageGenerationPlanV1({events:row.events as NativeImageGenerationEventV1[],holders:row.holders as Readonly<Record<string,number>>,capBytes:row.capBytes,wantBytes:row.wantBytes});
test("the corpus is schema-valid",()=>{expect(validateJsonSchemaSubset(schema.definitions.Corpus,corpus,schema)).toEqual([]);expect(validateJsonSchemaSubset(schema.definitions.Rule.const===undefined?{}:{type:"object"},NATIVE_IMAGE_GENERATION_V1,schema)).toEqual([]);});
test("the plan of every case equals the independent oracle and the recorded answer",()=>{
 const ours=corpus.cases.map(planOf);
 expect(JSON.parse(JSON.stringify(ours))).toEqual(oracle.plans);expect(JSON.parse(JSON.stringify(ours))).toEqual(corpus.cases.map(row=>row.plan));
});
test("law: generation 0 is the declared directory itself and every other generation a sibling directory",()=>{
 expect(nativeImageGenerationSuffixV1(0)).toBe("");expect(nativeImageGenerationSuffixV1(3)).toBe(".g3");
 expect(nativeImageGenerationDirectoryV1("/c/b/r",0)).toBe("/c/b/r");expect(nativeImageGenerationDirectoryV1("/c/b/r",3)).toBe("/c/b/r.g3");
});
test("integration: the ledger file resolves the current generation, a missing ledger is generation 0 and an appended line moves new openers at once",()=>{
 const base=realpathSync(mkdtempSync(join(testScratchRootV1("generation"),"ledger-"))),directory=join(base,"r");
 try{
  expect(nativeImageGenerationCurrentDirectoryV1(directory)).toBe(directory);
  appendNativeImageGenerationEventV1(directory,{type:"opened",generation:0,capacityBytes:40*GiB});expect(nativeImageGenerationCurrentDirectoryV1(directory)).toBe(directory);
  appendNativeImageGenerationEventV1(directory,{type:"opened",generation:1,capacityBytes:26*GiB});expect(nativeImageGenerationCurrentDirectoryV1(directory)).toBe(directory+".g1");
  expect(readNativeImageGenerationEventsV1(directory).length).toBe(2);
  writeFileSync(nativeImageGenerationLedgerPathV1(directory),readFileSync(nativeImageGenerationLedgerPathV1(directory),"utf8")+"{torn");
  expect(nativeImageGenerationCurrentDirectoryV1(directory)).toBe(directory+".g1");
 }finally{rmSync(base,{recursive:true,force:true});}
});
test("law: a replacement runs the whole life of the 40 GiB home image without any quiescent moment: open, keep draining while held, retire at the last release",()=>{
 const cap=32*GiB,events:NativeImageGenerationEventV1[]=[{type:"opened",generation:0,capacityBytes:40*GiB}],holders:Record<string,number>={"0":6};
 const step=()=>nativeImageGenerationPlanV1({events,holders,capBytes:cap,wantBytes:26*GiB});
 let plan=step();expect(plan.action).toMatchObject({kind:"open",generation:1});
 events.push({type:"opened",generation:1,capacityBytes:(plan.action as {capacityBytes:number}).capacityBytes});holders["1"]=0;
 expect(nativeImageGenerationResolveV1(events),"new openers resolve the new generation at once").toBe(1);
 for(let held=6;held>0;held--){holders["0"]=held;holders["1"]=held;plan=step();expect(plan.action.kind,"held by "+held).toBe("none");expect(plan.draining).toEqual([0]);}
 holders["0"]=0;plan=step();expect(plan.action).toEqual({kind:"retire",generation:0});
 events.push({type:"retired",generation:0});plan=step();expect(plan.action.kind).toBe("none");expect(plan.draining).toEqual([]);expect(plan.current).toBe(1);
});
test("law: a pinned generation resolves for the awaited body only and nests",async()=>{
 const base=realpathSync(mkdtempSync(join(testScratchRootV1("generation"),"pin-"))),directory=join(base,"r");
 try{
  appendNativeImageGenerationEventV1(directory,{type:"opened",generation:0,capacityBytes:40*GiB});appendNativeImageGenerationEventV1(directory,{type:"opened",generation:1,capacityBytes:26*GiB});
  await withNativeImageGenerationV1(directory,0,async()=>{await new Promise(done=>setTimeout(done,5));expect(nativeImageGenerationCurrentDirectoryV1(directory)).toBe(directory);});
  expect(nativeImageGenerationCurrentDirectoryV1(directory)).toBe(directory+".g1");
 }finally{rmSync(base,{recursive:true,force:true});}
});
test("law: at most one generation drains and a retirement always outranks an opening",()=>{
 const cap=32*GiB;
 for(const holders of[{"0":0,"1":9},{"0":4,"1":9},{"0":0,"1":0}]){
  const plan=nativeImageGenerationPlanV1({events:[{type:"opened",generation:0,capacityBytes:40*GiB},{type:"opened",generation:1,capacityBytes:36*GiB}],holders,capBytes:cap,wantBytes:20*GiB});
  expect(plan.draining.length).toBeLessThanOrEqual(NATIVE_IMAGE_GENERATION_V1.maximumDraining);
  expect(plan.action.kind).toBe(holders["0"]===0?"retire":"none");
 }
});
test("law: a new generation is never larger than the cap and never smaller than one alignment unit",()=>{
 for(const capBytes of[GiB,5*GiB+7,32*GiB,64*GiB])for(const wantBytes of[0,1,GiB,31*GiB,200*GiB]){
  const action=nativeImageGenerationPlanV1({events:[],holders:{},capBytes,wantBytes}).action;
  expect(action.kind).toBe("open");const size=(action as {capacityBytes:number}).capacityBytes;
  expect(size).toBeLessThanOrEqual(capBytes);expect(size).toBeGreaterThanOrEqual(GiB);expect(size%GiB).toBe(0);
 }
});
test("integration: every generation has its own lease resource, so a holder of the old one never delays the new one and the old one is retirable the moment its holder is gone",async()=>{
 const base=realpathSync(mkdtempSync(join(testScratchRootV1("generation"),"lease-"))),directory=join(base,"r"),signal=new AbortController().signal;
 try{
  const old=nativeImageGenerationDirectoryV1(directory,0),next=nativeImageGenerationDirectoryV1(directory,1),resource=(path:string)=>"native-fixed-image:"+path;
  const holder=await acquireResourceLease({directory:base,resource:resource(old),mode:"shared",signal,timeoutMs:0});
  const fresh=await acquireResourceLease({directory:base,resource:resource(next),mode:"shared",signal,timeoutMs:0});
  await expect(acquireResourceLease({directory:base,resource:resource(old),mode:"exclusive",signal,timeoutMs:0})).rejects.toThrow();
  holder.release();
  (await acquireResourceLease({directory:base,resource:resource(old),mode:"exclusive",signal,timeoutMs:0})).release();
  fresh.release();
 }finally{rmSync(base,{recursive:true,force:true});}
});
test("the leftovers of every case equal the independent oracle and the recorded answer",()=>{
 const ours=corpus.asides.map(row=>[...nativeImageAsideNamesV1(row.leaf,row.names,row.events as NativeImageGenerationEventV1[])]);
 expect(ours).toEqual(oracle.asides);expect(ours).toEqual(corpus.asides.map(row=>row.aside));
});
test("integration: leftover image directories are surveyed with their bytes, an unheld one is reaped at the next pass, a held or mounted one is not",async()=>{
 const base=realpathSync(mkdtempSync(join(testScratchRootV1("generation"),"aside-"))),signal=new AbortController().signal;
 try{
  const t=join(base,"t"),stale=nativeImageAsideNameV1(t,"relocated","stale-20261205"),journal=nativeImageAsideNameV1(join(base,"n"),"retired","absolute-journal-20261205"),old=nativeImageGenerationDirectoryV1(join(base,"r"),0)+".g0";
  mkdirSync(t);for(const directory of[stale,journal,old]){mkdirSync(directory);writeFileSync(join(directory,"fixed.dmg"),"x".repeat(100000));}
  appendNativeImageGenerationEventV1(join(base,"r"),{type:"opened",generation:0,capacityBytes:GiB});appendNativeImageGenerationEventV1(join(base,"r"),{type:"opened",generation:1,capacityBytes:GiB});appendNativeImageGenerationEventV1(join(base,"r"),{type:"retired",generation:0});
  const bases=[t,join(base,"n"),join(base,"r")],survey=surveyNativeImageAsidesV1(bases);
  expect(survey.map(row=>row.directory).sort()).toEqual([journal,old,stale].sort());expect(survey.every(row=>row.allocatedBytes>=100000&&!row.mounted)).toBe(true);
  const holder=await acquireResourceLease({directory:base,resource:"native-fixed-image:"+stale,mode:"shared",signal,timeoutMs:0});
  const first=await reapNativeImageAsidesV1(survey,{hold:async directory=>{try{const lease=await acquireResourceLease({directory:base,resource:"native-fixed-image:"+directory,mode:"exclusive",signal,timeoutMs:0});return()=>lease.release();}catch{return undefined;}},remove:removeNativeImageAsideV1});
  expect(Object.fromEntries(first.map(row=>[row.directory,row.result]))).toEqual({[stale]:"held",[journal]:"reaped",[old]:"reaped"});
  expect(existsSync(stale)).toBe(true);expect(existsSync(journal)).toBe(false);expect(existsSync(old)).toBe(false);
  holder.release();
  const second=await reapNativeImageAsidesV1(surveyNativeImageAsidesV1(bases),{hold:async directory=>{const lease=await acquireResourceLease({directory:base,resource:"native-fixed-image:"+directory,mode:"exclusive",signal,timeoutMs:0});return()=>lease.release();},remove:removeNativeImageAsideV1});
  expect(second.map(row=>row.result)).toEqual(["reaped"]);expect(surveyNativeImageAsidesV1(bases)).toEqual([]);
  expect(await reapNativeImageAsidesV1([{directory:stale,allocatedBytes:1,mounted:true}],{hold:async()=>()=>{},remove:()=>{throw Error("never")}})).toEqual([{directory:stale,allocatedBytes:1,result:"mounted"}]);
 }finally{rmSync(base,{recursive:true,force:true});}
});

test("the retirement verdict of every case equals the independent oracle and the recorded answer",()=>{
 const ours=corpus.retirements.map(row=>nativeImageGenerationRetireVerdictV1(row.input));
 expect(ours as unknown).toEqual(oracle.retirements);expect(ours as unknown).toEqual(corpus.retirements.map(row=>row.retire));
});
test("integration: a drained generation is retired only when nothing holds it, the directory is removed, a held one is left untouched and is not reported as retired",async()=>{
 const base=realpathSync(mkdtempSync(join(testScratchRootV1("generation"),"retire-")));
 try{
  const make=(name:string)=>{const directory=join(base,name);mkdirSync(join(directory,"m"),{recursive:true});writeFileSync(join(directory,"fixed.dmg"),"x");return directory;};
  const held=make("held"),free=make("free");
  const detached:string[]=[];
  const ports=(directory:string,facts:{lanes:number;openFiles:boolean})=>({facts:()=>({exists:existsSync(directory),mounted:!detached.includes(directory),compilers:false,leased:false,...facts}),detach:async()=>{detached.push(directory);return true;},remove:()=>rmSync(directory,{recursive:true,force:true})});
  expect(await retireNativeImageGenerationDirectoryV1(ports(held,{lanes:1,openFiles:false}))).toBe("held");
  expect(await retireNativeImageGenerationDirectoryV1(ports(held,{lanes:0,openFiles:true}))).toBe("held");
  expect(existsSync(held)).toBe(true);expect(detached).toEqual([]);
  expect(await retireNativeImageGenerationDirectoryV1(ports(free,{lanes:0,openFiles:false}))).toBe("retired");
  expect(detached).toEqual([free]);expect(existsSync(free)).toBe(false);
  expect(await retireNativeImageGenerationDirectoryV1(ports(free,{lanes:0,openFiles:false}))).toBe("retired");
  expect(await retireNativeImageGenerationDirectoryV1({...ports(held,{lanes:0,openFiles:false}),detach:async()=>false})).toBe("held");
  expect(existsSync(held)).toBe(true);
 }finally{rmSync(base,{recursive:true,force:true});}
});
