import Ajv from "ajv";
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {lstatSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,renameSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {landCloneTreeV1,landUpdateTreeV1} from "../../🟦️.ts";
import {readLandPolicyV1} from "../../../🟦️.ts";
import {readStageSyncManifestV1} from "../../../🎭️stage-run/🔁️change-sync/🟦️.ts";
import {LAND_REFRESH_POLICY_V1,landRefreshedBuildV1,landSetRootsAsideV1,landExcludedPathsV1,landGateWritesV1,landMarkGatesV1,landPrepareRefreshV1,landRecordGateWritesV1,type LandRefreshPortsV1} from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🔣️refresh-scenarios.json" with {type:"json"};

type Row=readonly["a"|"m"|"r"|"n",0|1,string];
type Op=Readonly<{op:string;path?:string;content?:string;from?:string;to?:string}>;
type Gate=Readonly<{path:string;content:string|null}>;
type Verdict=Readonly<{name:string;rows:readonly Row[];live:Record<string,string>;overlay:Record<string,string>;resumed:Record<string,string>;agree:boolean}>;

const oracle=join(import.meta.dir,"🐍️refresh-model.py"),digester=join(import.meta.dir,"../../../🧪️tests/♻️overlay-update/🐍️tree-digest.py"),scenarios=join(import.meta.dir,"🔣️refresh-scenarios.json");
const digest=(folder:string):string=>spawnSync("python3",["-I",digester,folder],{encoding:"utf8",maxBuffer:1<<26}).stdout.trim();
const put=(root:string,path:string,text:string,time:number):void=>{mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),text);utimesSync(join(root,path),time,time);};
const files=(root:string):Record<string,string>=>Object.fromEntries(readdirSync(root,{recursive:true}).map(path=>String(path).split("\\").join("/")).filter(path=>lstatSync(join(root,path)).isFile()).map(path=>[path,readFileSync(join(root,path),"utf8")]));
const apply=(root:string,ops:readonly Op[]):void=>{
 for(const [index,op] of ops.entries()){
  if(op.op==="write")put(root,op.path!,op.content!,2000+index);
  else if(op.op==="delete")rmSync(join(root,op.path!));
  else if(op.op==="rmdir")rmSync(join(root,op.path!),{recursive:true});
  else{mkdirSync(dirname(join(root,op.to!)),{recursive:true});renameSync(join(root,op.from!),join(root,op.to!));}
 }
};
const countdown=(reads:number):AbortSignal=>{let seen=0;return {get aborted(){return ++seen>reads;}} as unknown as AbortSignal;};
const journal=(log:readonly Row[],names:readonly string[])=>({
 cursor:async()=>({epoch:"0123456789abcdef",seq:log.length}),
 since:async(from:{epoch:string;seq:number})=>({exact:true,cursor:{epoch:"0123456789abcdef",seq:log.length},rows:log.slice(from.seq)}),
 excluder:()=>(path:string)=>path.split("/").some(part=>names.includes(part)),
}) as never;
const ports=(log:readonly Row[],names:readonly string[],notices:string[]):LandRefreshPortsV1=>({journal:journal(log,names),now:()=>5000,render:code=>code,text:(key,values)=>key+JSON.stringify(values??{}),notice:line=>{notices.push(line);}});

test("the refresh policy satisfies its closed schema",()=>{
 expect(new Ajv({strict:false}).validate({...schema.definitions.Policy,definitions:schema.definitions},LAND_REFRESH_POLICY_V1)).toBe(true);
 expect(LAND_REFRESH_POLICY_V1.progressEveryFolders).toBeGreaterThan(0);
});

test("a manifest whose gates were never listed is not trusted, and a listing that fails or is too large leaves none",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"land-open-"));
 try{
  const live=join(directory,"live"),overlay=join(directory,"overlay"),log:Row[]=[],notices:string[]=[],manifest=overlay+".sync.json";
  put(live,"lib/a.ts","a\n",1000);
  const first=await landPrepareRefreshV1({root:live,overlay,staged:[],warm:false},ports(log,[],notices));
  await landCloneTreeV1(join(live,"lib"),join(overlay,"lib"));
  first.synced("lib");first.finish(0);
  expect(readStageSyncManifestV1(manifest)?.open).toBe(true);
  notices.length=0;
  await landPrepareRefreshV1({root:live,overlay,staged:[],warm:true},ports(log,[],notices));
  expect(notices.at(-1)).toContain("progress.refresh.full");
  expect(readStageSyncManifestV1(manifest)).toBeUndefined();
  const again=await landPrepareRefreshV1({root:live,overlay,staged:[],warm:false},ports(log,[],notices));
  again.synced("lib");again.finish(0);
  expect(landRecordGateWritesV1(overlay,0,ports(log,[],notices))).toBe(2);
  expect(landGateWritesV1(overlay,["lib"],Date.now()+60000,()=>new Error("cancelled"))).toEqual([]);
  expect(()=>landGateWritesV1(overlay,["lib"],0,()=>new Error("cancelled"),{aborted:true} as AbortSignal)).toThrow("cancelled");
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("the folders and files the journal never reports are found by listing folders, never entering an excluded folder",()=>{
 const directory=mkdtempSync(join(tmpdir(),"land-excluded-"));
 try{
  put(directory,"lib/a.ts","a",1000);put(directory,"lib/node_modules/m.js","m",1000);put(directory,"lib/b/node_modules/n/o.js","o",1000);put(directory,"lib/b/c.ts","c",1000);
  expect(landExcludedPathsV1(directory,"lib",path=>path.split("/").some(part=>part==="node_modules"),()=>new Error("cancelled"))).toEqual(["lib/b/node_modules","lib/node_modules"]);
  expect(()=>landExcludedPathsV1(directory,"lib",()=>false,()=>new Error("cancelled"),{aborted:true} as AbortSignal)).toThrow("cancelled");
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("a journal-driven refresh of a warm overlay equals a full walk of the live tree: rename, delete, unreported folders, reverted staged files and an interruption (fixture and python oracle)",async()=>{
 const verdicts=JSON.parse(spawnSync("python3",["-I",oracle,scenarios],{encoding:"utf8",maxBuffer:1<<26}).stdout) as readonly Verdict[];
 expect(verdicts.map(verdict=>verdict.name)).toEqual(fixture.scenarios.map(scenario=>scenario.name));
 for(const [index,scenario] of fixture.scenarios.entries()){
  const verdict=verdicts[index]!,directory=mkdtempSync(join(tmpdir(),"land-refresh-"));
  expect(verdict.agree,scenario.name).toBe(true);
  try{
   const live=join(directory,"live"),overlay=join(directory,"overlay"),full=join(directory,"full"),log:Row[]=[],notices:string[]=[],manifest=overlay+".sync.json",names=scenario.excludedNames;
   for(const [path,text] of Object.entries(scenario.base))put(live,path,text,1000);
   const first=await landPrepareRefreshV1({root:live,overlay,staged:scenario.staged,warm:false},ports(log,names,notices));
   await landCloneTreeV1(join(live,"lib"),join(overlay,"lib"));
   first.synced("lib");first.finish(0);
   for(const path of scenario.staged)put(overlay,path,"STAGED\n",3000);
   await Bun.sleep(30);
   const since=Date.now();
   await Bun.sleep(30);
   for(const write of scenario.gate as readonly Gate[]){if(write.content===null)rmSync(join(overlay,write.path));else put(overlay,write.path,write.content,5000);}
   const recorded=landRecordGateWritesV1(overlay,since,ports(log,names,notices)),dirty=readStageSyncManifestV1(manifest);
   expect(dirty?.open,scenario.name).toBeUndefined();
   if(scenario.gate.length>0){
    expect(recorded,scenario.name).toBeGreaterThan(0);
    for(const write of scenario.gate as readonly Gate[])expect(dirty?.dirty,scenario.name).toContain(write.content===null?dirname(write.path):write.path);
    expect(dirty?.dirty,scenario.name).not.toContain("lib/keep.ts");
   }else expect(dirty?.dirty,scenario.name).toEqual([]);
   apply(live,scenario.ops as readonly Op[]);log.push(...verdict.rows);
   expect(files(live),scenario.name).toEqual(verdict.live);
   let refresh=await landPrepareRefreshV1({root:live,overlay,staged:[],warm:true},ports(log,names,notices));
   if(scenario.interruptAfter!==null){
    await expect(refresh.update(join(live,"lib"),join(overlay,"lib"),countdown(scenario.interruptAfter)),scenario.name).rejects.toBeDefined();
    expect(readStageSyncManifestV1(manifest)?.seq,scenario.name).toBe(0);
    notices.length=0;
    refresh=await landPrepareRefreshV1({root:live,overlay,staged:[],warm:true},ports(log,names,notices));
   }
   expect(notices.at(-1),scenario.name).toContain("progress.refresh.journal");
   await refresh.update(join(live,"lib"),join(overlay,"lib"));
   refresh.synced("lib");refresh.finish(0);
   await landUpdateTreeV1(join(live,"lib"),join(full,"lib"));
   expect(digest(overlay),scenario.name).toBe(digest(full));
   expect(files(overlay),scenario.name).toEqual(verdict.live);
   expect(files(overlay),scenario.name).toEqual(verdict.resumed);
  }finally{rmSync(directory,{recursive:true,force:true});}
 }
},60000);

const written='const {rmSync,statSync,utimesSync,writeFileSync}=require("node:fs"),at=process.env.GATE_OVERLAY+"/lib/";writeFileSync(at+"new.ts","n");const before=statSync(at+"changed.ts");writeFileSync(at+"changed.ts","GATE\\n");utimesSync(at+"changed.ts",before.atime,before.mtime);rmSync(at+"gone.ts");';

for(const ending of ["cancelled","killed"] as const)test("gates that are "+ending+" leave an open record with their start, and the next refresh lists and repairs what they wrote",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"land-gated-"));
 try{
  const live=join(directory,"live"),overlay=join(directory,"overlay"),log:Row[]=[],notices:string[]=[],manifest=overlay+".sync.json";
  for(const name of ["keep","changed","gone"])put(live,"lib/"+name+".ts",name+"\n",1000);
  const first=await landPrepareRefreshV1({root:live,overlay,staged:[],warm:false},ports(log,[],notices));
  await landCloneTreeV1(join(live,"lib"),join(overlay,"lib"));
  first.synced("lib");first.finish(0);
  await Bun.sleep(30);
  const gated=landMarkGatesV1(overlay);
  expect(readStageSyncManifestV1(manifest)?.gated).toBe(gated);
  await Bun.sleep(30);
  const code=written+(ending==="killed"?'process.kill(process.pid,"SIGKILL");':"");
  const run=spawnSync(process.execPath,["-e",code],{env:{...process.env,GATE_OVERLAY:overlay},encoding:"utf8"});
  expect(ending==="killed"?run.signal:run.status,run.stderr).toBe(ending==="killed"?"SIGKILL":0);
  if(ending==="cancelled")expect(landRecordGateWritesV1(overlay,gated,{...ports(log,[],notices),signal:{aborted:true} as AbortSignal})).toBe(0);
  expect(readStageSyncManifestV1(manifest)?.open).toBe(true);
  notices.length=0;
  const next=await landPrepareRefreshV1({root:live,overlay,staged:[],warm:true},ports(log,[],notices));
  expect(notices[0]).toContain("progress.refresh.recovered");
  expect(notices.at(-1)).toContain("progress.refresh.journal");
  await next.update(join(live,"lib"),join(overlay,"lib"));
  next.synced("lib");next.finish(0);
  expect(files(overlay)).toEqual(files(live));
  expect(readStageSyncManifestV1(manifest)?.gated).toBeUndefined();
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("a record left open without the start of gates is a run that died in its build: the live tree is walked",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"land-ungated-"));
 try{
  const live=join(directory,"live"),overlay=join(directory,"overlay"),log:Row[]=[],notices:string[]=[];
  put(live,"lib/a.ts","a\n",1000);
  const first=await landPrepareRefreshV1({root:live,overlay,staged:[],warm:false},ports(log,[],notices));
  await landCloneTreeV1(join(live,"lib"),join(overlay,"lib"));
  first.synced("lib");first.finish(0);
  notices.length=0;
  await landPrepareRefreshV1({root:live,overlay,staged:[],warm:true},ports(log,[],notices));
  expect(notices[0]).toContain("progress.refresh.unfinished");
  expect(notices.at(-1)).toContain("progress.refresh.full");
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("a warm overlay that would have to be walked is set aside folder by folder for a clone, and nothing is deleted",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"land-anew-"));
 try{
  const live=join(directory,"live"),overlay=join(directory,"overlay"),log:Row[]=[],notices:string[]=[];
  put(live,"lib/a.ts","a\n",1000);put(overlay,"lib/stale.ts","s\n",1000);put(overlay,"own/kept.ts","k\n",1000);
  const first=await landPrepareRefreshV1({root:live,overlay,staged:[],warm:false},ports(log,[],notices));
  first.synced("lib");first.finish(0);
  expect(first.anew).toBeUndefined();
  const aged=await landPrepareRefreshV1({root:live,overlay,staged:[],warm:true},ports(log,[],notices));
  expect(aged.anew).toBeDefined();
  const aside=landSetRootsAsideV1(live,overlay)!;
  expect(readdirSync(aside)).toEqual(["lib"]);
  expect(readdirSync(overlay)).toEqual(["own"]);
  expect(files(aside)).toEqual({"lib/stale.ts":"s\n"});
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("a landing build whose warm overlay would be walked clones it anew through the clone port and keeps the old folders aside",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"land-reclone-"));
 try{
  const live=join(directory,"live"),base=join(directory,"base"),overlay=join(base,"warm-0"),log:Row[]=[],notices:string[]=[],cloned:string[]=[];
  put(live,"lib/a.ts","a\n",1000);mkdirSync(base);
  const policy=readLandPolicyV1(),limits={...policy,overlay:{...policy.overlay,roots:["lib"],rustRoots:[],links:[],rootFiles:[],inputs:[],retain:true}} as typeof policy;
  const changeset={entries:[],bytes:new Map()} as never,build={clone:async(source:string,target:string)=>{cloned.push(source.slice(live.length+1));await landCloneTreeV1(source,target);}};
  await landRefreshedBuildV1(live,overlay,changeset,build,limits,ports(log,[],notices));
  expect(cloned).toEqual(["lib"]);
  put(overlay,"lib/left.ts","l\n",1000);
  await landRefreshedBuildV1(live,overlay,changeset,build,limits,{...ports(log,[],notices),now:()=>1e12});
  expect(cloned).toEqual(["lib","lib"]);
  expect(notices.some(line=>line.startsWith("progress.refresh.anew"))).toBe(true);
  expect(files(join(overlay,"lib"))).toEqual(files(join(live,"lib")));
  const aside=readdirSync(base).filter(name=>/^trash-warm-0-[0-9a-f]{6}$/u.test(name));
  expect(aside.length).toBe(1);expect(files(join(base,aside[0]!))["lib/left.ts"]).toBe("l\n");
 }finally{rmSync(directory,{recursive:true,force:true});}
});
