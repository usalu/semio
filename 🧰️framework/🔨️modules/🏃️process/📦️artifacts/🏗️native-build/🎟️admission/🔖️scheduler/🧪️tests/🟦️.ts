import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {spawnSync} from "node:child_process";
import {createHash} from "node:crypto";
import {chmodSync,linkSync,lstatSync,mkdirSync,mkdtempSync,readFileSync,rmSync,unlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import fixture from "./🔣️.json" with {type:"json"};
import {captureSchedulerReceiptV1,detachSchedulerExecutableV1,readSchedulerReceiptV1,schedulerIdentityV1,schedulerDirectoriesV1,schedulerAvailableDirectoriesV1,schedulerInputsV1,schedulerSourceDigestV1,schedulerExecutableMatchesV1,schedulerSelectedManifestV1,schedulerReceiptHoldsV1,writeSchedulerReceiptV1,type SchedulerReceiptV1} from "../🟦️.ts";

const pause=()=>new Promise<void>(done=>setTimeout(done,15));
for(const row of fixture.environment)test("scheduler identity: "+row.name,()=>{expect(schedulerIdentityV1("t",row.left)===schedulerIdentityV1("t",row.right)).toBe(row.equal);});

test("scheduler receipt: holds exactly while sources, compiler identity and executables are unchanged",async()=>{
 const root=mkdtempSync(join(tmpdir(),"scheduler-receipt-")),manifest=join(root,"Cargo.toml"),binary=join(root,"target","sched");
 try{
  mkdirSync(join(root,"src"));mkdirSync(join(root,"target"));writeFileSync(manifest,fixture.manifest);writeFileSync(join(root,"Cargo.lock"),fixture.lock);writeFileSync(join(root,"src","bin.rs"),fixture.source);
  expect(schedulerInputsV1(manifest).map(path=>path.slice(root.length+1))).toEqual(["Cargo.toml","Cargo.lock","src/bin.rs"]);
  let receipt:SchedulerReceiptV1|undefined;const identity=(toolchain:string)=>schedulerIdentityV1(toolchain,{});
  for(const step of fixture.steps as Array<{op:string;text?:string;toolchain?:string;holds?:boolean}>){
   await pause();
   if(step.op==="build"){writeFileSync(binary,"binary-"+Math.random());receipt=captureSchedulerReceiptV1(identity("t1"),manifest,new Map([["sched",binary]]));expect(receipt).toBeDefined();}
   else if(step.op==="editSource")writeFileSync(join(root,"src","bin.rs"),step.text!);
   else if(step.op==="editLock")writeFileSync(join(root,"Cargo.lock"),step.text!);
   else if(step.op==="rebuildBinary")writeFileSync(binary,"binary-"+Math.random());
   else if(step.op==="removeBinary")unlinkSync(binary);
   else if(step.op==="hold")expect(schedulerReceiptHoldsV1(receipt,identity(step.toolchain!),manifest)!==undefined).toBe(step.holds!);
  }
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("the standalone compiler wrapper receipt covers both physical process owners",()=>{
 const manifest=join(import.meta.dir,"../..","📦️packages","🦀️rust","Cargo.toml");
 const inputs=schedulerInputsV1(manifest);
 expect(new Set(inputs).size).toBe(10);
 const sources=inputs.map(path=>readFileSync(path,"utf8"));
 for(const witness of ["wait_without_reaping","ChildJob::spawn","pub struct ChildJob","CreateJobObjectW","graceMilliseconds"]){
  expect(sources.some(source=>source.includes(witness))).toBe(true);
 }
 const rows=inputs.map(input=>createHash("sha256").update(readFileSync(input)).digest("hex"));
 expect(schedulerSourceDigestV1(manifest)).toBe(createHash("sha256").update(JSON.stringify(rows)).digest("hex"));
});

test("scheduler receipt: round-trips through its file and refuses tampering",()=>{
 const root=mkdtempSync(join(tmpdir(),"scheduler-file-")),manifest=join(root,"Cargo.toml"),binary=join(root,"sched");
 try{
  mkdirSync(join(root,"src"));writeFileSync(manifest,fixture.manifest);writeFileSync(join(root,"Cargo.lock"),fixture.lock);writeFileSync(join(root,"src","bin.rs"),fixture.source);writeFileSync(binary,"x");
  const receipt=captureSchedulerReceiptV1(schedulerIdentityV1("t",{}),manifest,new Map([["sched",binary]]))!,file=join(root,"receipt.json");
  writeSchedulerReceiptV1(file,receipt);
  expect(readSchedulerReceiptV1(file)).toEqual(receipt);
  writeFileSync(file,JSON.stringify({...receipt,extra:1}));
  expect(readSchedulerReceiptV1(file)).toBeUndefined();
  writeFileSync(file,"{");
  expect(readSchedulerReceiptV1(file)).toBeUndefined();
  const python=["python3","python"].find(name=>spawnSync(name,["-c","pass"]).status===0);
  if(python){const digest=spawnSync(python,["-I","-c","import hashlib,sys;print(hashlib.sha256(open(sys.argv[1],'rb').read()).hexdigest())",manifest],{encoding:"utf8"}).stdout.trim();expect(receipt.inputs[0]!.digest).toBe(digest);expect(digest).toBe(createHash("sha256").update(readFileSync(manifest)).digest("hex"));}
 }finally{rmSync(root,{recursive:true,force:true});}
});

 test("scheduler receipt follows admitted snapshot manifest",()=>{
 const live="/live/s/Cargo.toml",snapshot="/snap/s/Cargo.toml";
 expect(schedulerSelectedManifestV1(["build","--manifest-path",snapshot],"/snap")).toBe(snapshot);
 expect(schedulerSelectedManifestV1(["build","--manifest-path=s/Cargo.toml"],"/snap")).toBe(snapshot);
 expect(schedulerSelectedManifestV1(["build","--","--manifest-path",live],"/snap")).toBe("/snap/Cargo.toml");
 expect(()=>schedulerSelectedManifestV1(["build","--manifest-path",live,"--manifest-path",snapshot],"/snap")).toThrow();
 });

 test("scheduler source proof refuses a stale or unresponsive executable",()=>{
  const root=mkdtempSync(join(tmpdir(),"scheduler-proof-")),manifest=join(root,"Cargo.toml");
  try{
   mkdirSync(join(root,"src"));writeFileSync(manifest,fixture.manifest);writeFileSync(join(root,"Cargo.lock"),fixture.lock);writeFileSync(join(root,"src","bin.rs"),fixture.source);
   const digest=schedulerSourceDigestV1(manifest);
   for(const row of fixture.proofCases)expect(schedulerExecutableMatchesV1("scheduler",digest,()=>({status:row.status,stdout:row.answer==="current"?digest+"\n":row.answer}))).toBe(row.accepted);
   writeFileSync(join(root,"src","bin.rs"),fixture.source+"// changed");expect(schedulerSourceDigestV1(manifest)).not.toBe(digest);
  }finally{rmSync(root,{recursive:true,force:true});}
 });

test("scheduler compilation lanes isolate source and compiler generations",()=>{
 const db=new Database(":memory:");try{for(const row of fixture.lanes){const left=schedulerDirectoriesV1("/target","/build",row.source,row.identity),right=schedulerDirectoriesV1("/target","/build",row.otherSource,row.otherIdentity),oracle=db.query("select ? = ? and ? = ? as equal").get(row.source,row.otherSource,row.identity,row.otherIdentity) as {equal:number};expect(left.target===right.target).toBe(Boolean(oracle.equal));expect(left.build===right.build).toBe(Boolean(oracle.equal));expect(Boolean(oracle.equal)).toBe(row.equal);expect(left.target.startsWith(join("/target","s"))).toBe(true);expect(left.build.startsWith(join("/build","s"))).toBe(true);}}finally{db.close();}
});

test("scheduler lanes recover from stale executables and refuse a fully poisoned set",()=>{
 const first=schedulerDirectoriesV1("/target","/build","source","identity"),second=schedulerDirectoriesV1("/target","/build","source","identity",1),calls:string[]=[];
 expect(schedulerAvailableDirectoriesV1("/target","/build","source","identity","prototype",path=>path===join(first.target,"prototype","semio-build-scheduler.exe"),path=>{calls.push(path);return false;},"win32")).toEqual(second);expect(calls[0]).toEndWith("semio-build-scheduler.exe");
 expect(()=>schedulerAvailableDirectoriesV1("/target","/build","source","identity","prototype",()=>true,()=>false)).toThrow();
});

test("scheduler publication detaches Cargo's hard link and preserves executable contents and rights",()=>{
 const root=mkdtempSync(join(tmpdir(),"scheduler-detach-")),intermediate=join(root,"cargo-scheduler"),published=join(root,"scheduler");
 try{
  writeFileSync(intermediate,fixture.source);
  if(process.platform!=="win32")chmodSync(intermediate,0o750);
  linkSync(intermediate,published);
  const old=lstatSync(intermediate,{bigint:true});
  expect(lstatSync(published,{bigint:true}).ino).toBe(old.ino);
  detachSchedulerExecutableV1(published);
  const detached=lstatSync(published,{bigint:true});
  expect(detached.ino).not.toBe(old.ino);
  expect(detached.nlink).toBe(1n);
  expect(readFileSync(published,"utf8")).toBe(fixture.source);
  if(process.platform!=="win32")expect(detached.mode&0o777n).toBe(old.mode&0o777n);
  detachSchedulerExecutableV1(published);
  expect(lstatSync(published,{bigint:true}).ino).toBe(detached.ino);
  writeFileSync(intermediate,"other scheduler generation");
  expect(readFileSync(published,"utf8")).toBe(fixture.source);
 }finally{rmSync(root,{recursive:true,force:true});}
});
