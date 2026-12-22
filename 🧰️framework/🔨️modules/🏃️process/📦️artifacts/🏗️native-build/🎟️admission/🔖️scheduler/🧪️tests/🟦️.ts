import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {spawnSync} from "node:child_process";
import {createHash} from "node:crypto";
import {chmodSync,linkSync,lstatSync,mkdirSync,mkdtempSync,readFileSync,rmSync,unlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {requireTestToolV1} from "../../../../../🧪️testing/🧰️toolchain/🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};
import receiptMisses from "./receipt-misses.json" with {type:"json"};
import {captureSchedulerReceiptV1,detachSchedulerExecutableV1,inspectCapturedSchedulerReceiptV1,inspectSchedulerReceiptExecutablesV1,schedulerReceiptMissLineV1,readSchedulerReceiptV1,schedulerIdentityV1,schedulerDirectoriesV1,schedulerAvailableDirectoriesV1,schedulerInputsV1,schedulerSourceDigestV1,schedulerExecutableMatchesV1,schedulerSelectedManifestV1,schedulerReceiptHoldsV1,writeSchedulerReceiptV1,type SchedulerReceiptV1} from "../🟦️.ts";
import capturedCases from "./captured.json" with {type:"json"};

test("captured scheduler receipt binds source bytes, compiler and executable",()=>{
 const root=mkdtempSync(join(tmpdir(),"scheduler-captured-")),db=new Database(":memory:");
 try{const live=join(root,"live"),held=join(root,"held"),binary=join(root,"scheduler"),file=join(root,"receipt");for(const dir of [live,held]){mkdirSync(join(dir,"src"),{recursive:true});writeFileSync(join(dir,"Cargo.toml"),fixture.manifest);writeFileSync(join(dir,"Cargo.lock"),fixture.lock);writeFileSync(join(dir,"src","bin.rs"),fixture.source);}writeFileSync(binary,"binary");const identity=schedulerIdentityV1("toolchain",{}),receipt=captureSchedulerReceiptV1(identity,join(live,"Cargo.toml"),new Map([["semio-build-scheduler",binary]]))!;writeSchedulerReceiptV1(file,receipt);
  for(const row of capturedCases){writeFileSync(join(held,"src","bin.rs"),fixture.source+(row.same?"":" changed"));const actual=inspectCapturedSchedulerReceiptV1(file,row.identity?identity:"foreign",join(held,"Cargo.toml"),()=>row.binary);const oracle=db.query("select ?1 and ?2 and ?3 accepted").get(row.same,row.identity,row.binary) as {accepted:number};expect(Boolean(actual.value),row.name).toBe(row.accepted);expect(Boolean(actual.value),row.name).toBe(Boolean(oracle.accepted));}
 }finally{db.close();rmSync(root,{recursive:true,force:true});}
});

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

test("the standalone compiler wrapper receipt covers physical process ownership and private delivery",()=>{
 const root=join(import.meta.dir,"../.."),manifest=join(root,"📦️packages","🦀️rust","Cargo.toml");
 const inputs=schedulerInputsV1(manifest);
 expect(new Set(inputs).size).toBe(13);
 for(const path of [["🦀️.rs"],["🔌️delivery","🦀️.rs"],["🔌️delivery","🧬️schema","🔣️.json"]]){
  expect(inputs).toContain(join(root,"🔖️owned-growth",...path));
 }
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
  const receipt=captureSchedulerReceiptV1(schedulerIdentityV1("t",{}),manifest,new Map([["semio-build-scheduler",binary]]))!,file=join(root,"receipt.json");
  writeSchedulerReceiptV1(file,receipt);
  expect(readSchedulerReceiptV1(file)).toEqual(receipt);
  const sourceDigest=()=>schedulerSourceDigestV1(manifest);
  expect(inspectSchedulerReceiptExecutablesV1(file,schedulerIdentityV1("changed",{}),manifest,sourceDigest)).toEqual({reason:"compiler-environment-identity"});
  expect(inspectSchedulerReceiptExecutablesV1(file,receipt.identity,manifest,()=>{throw Error("source lost");})).toEqual({reason:"source-unreadable"});
  const inspection=inspectSchedulerReceiptExecutablesV1(file,receipt.identity,manifest,sourceDigest);
  expect(inspection).toEqual({reason:"executable-self-proof"});
  expect(schedulerReceiptMissLineV1(inspection.reason!)).toContain("executable-self-proof");
  writeFileSync(file,JSON.stringify({...receipt,extra:1}));
  expect(inspectSchedulerReceiptExecutablesV1(file,receipt.identity,manifest,sourceDigest)).toEqual({reason:"receipt-unreadable"});
  expect(readSchedulerReceiptV1(file)).toBeUndefined();
  writeFileSync(file,"{");
  expect(readSchedulerReceiptV1(file)).toBeUndefined();
  const digest=spawnSync(requireTestToolV1("python"),["-I","-c","import hashlib,sys;print(hashlib.sha256(open(sys.argv[1],'rb').read()).hexdigest())",manifest],{encoding:"utf8"}).stdout.trim();expect(receipt.inputs[0]!.digest).toBe(digest);expect(digest).toBe(createHash("sha256").update(readFileSync(manifest)).digest("hex"));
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

test("scheduler receipt refuses a publication without the scheduler executable",()=>{
 const root=mkdtempSync(join(tmpdir(),"scheduler-name-")),manifest=join(root,"Cargo.toml"),binary=join(root,"other"),file=join(root,"receipt.json");
 try{
  mkdirSync(join(root,"src"));writeFileSync(manifest,fixture.manifest);writeFileSync(join(root,"Cargo.lock"),fixture.lock);writeFileSync(join(root,"src","bin.rs"),fixture.source);writeFileSync(binary,"x");
  const identity=schedulerIdentityV1("t",{}),receipt=captureSchedulerReceiptV1(identity,manifest,new Map([["other",binary]]))!;writeSchedulerReceiptV1(file,receipt);let sourceCalls=0;
  expect(inspectSchedulerReceiptExecutablesV1(file,identity,manifest,()=>{sourceCalls++;return "digest";}).reason).toBe("executable-self-proof");expect(sourceCalls).toBe(0);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("scheduler receipt diagnostics report missing and malformed data without leaking contents",()=>{
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR!,"scheduler-miss-")),file=join(root,"receipt.json");using db=new Database(":memory:");
 try{for(const row of receiptMisses){if(row.contents!==null)writeFileSync(file,row.contents);const actual=inspectSchedulerReceiptExecutablesV1(file,"identity",join(root,"Cargo.toml"),()=>"digest"),oracle=db.query("select case when ?1 is null then ?2 else ?3 end reason").get(row.contents,"receipt-missing","receipt-unreadable") as {reason:string};expect(actual.reason).toBe(oracle.reason);expect(actual.reason).toBe(row.reason);const line=schedulerReceiptMissLineV1(actual.reason!);expect(line).not.toContain("secret-invalid");expect(JSON.parse(line.slice("[scheduler-receipt-miss] ".length))).toEqual({version:1,reason:row.reason});}}finally{rmSync(root,{recursive:true,force:true});}
});
