import assert from "node:assert/strict";
import {spawn} from "node:child_process";
import {constants} from "node:fs";
import {lstat,open,realpath} from "node:fs/promises";
import {dirname,isAbsolute,join,resolve} from "node:path";
import {fileURLToPath} from "node:url";
import {withVerifiedCheckoutSnapshotV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import {machinePathV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {publishBimProofV1} from "./bim-proof-publication.mjs";
import {bimReleaseFollowupCountV1,bimReleaseToolingReviewPinV1} from "./bim-candidate-source-run.ts";
import {selectBimFinalSourceV1,bimCombinedScheduleIntentV1} from "./bim-final-source.ts";
import type {BimCandidateSourceOptionsV1} from "./bim-candidate-artifacts.ts";
import runSchema from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📜️run-record/🧬️schema/🔣️.json";

const digest=/^[a-f0-9]{64}$/u,runId=/^[0-9]{8}T[0-9]{9}Z-[0-9]+-[a-z0-9]+$/u;
const sha=(bytes:Uint8Array)=>Bun.SHA256.hash(bytes,"hex");
const script=fileURLToPath(import.meta.url),root=fileURLToPath(new URL("../../../../../../../",import.meta.url));
const generated=fileURLToPath(new URL("./🗑️generated/",import.meta.url));
const sourceSelector=fileURLToPath(new URL("./bim-final-source.ts",import.meta.url));
const manifest="✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/Cargo.toml";
const target="semio-s-artifact-bim-model-families-tests";
export const BIM_MOUNTED_DXF_TEST_V1="mirror::editor::bim::commands::export_sheets::tests::mounted_dxf_cancel_while_decoded_chunk_is_owned";
const testFiles=[
 ["✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📄️export-sheets/🧪️tests/🔬️unit/🦀️.rs","821ef80b24cd4ebc59215583086efd7163de4a598823a969069bd0f6796adba7"],
 ["✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/📄️sheets/🖇️vectors/🦀️.rs","be8f6d472a2f814dcf74aa513fc55ca788da4017e6ea4c74d7b3cf1219c0d0d4"],
 ["✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📄️export-sheets/🦀️.rs","6e998452de262c6a1da1bbe0c4a525b0dad9b61d6bb5b57af11cfaa281129ca2"],
 ["✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-model/🧪️tests/🔬️unit/🦀️.rs","03dfcaa3d8543ac546df7793d95c2c4d0b1a789bbef9cf0b29f7ece061c2d830"],
 ["✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📄️export-sheets/🧪️tests/🔬️unit/🧫️dxf-cancel.json","529004663b09dbcc31c3439add1fc57155a00e748236b18354458a42db69885f"],
] as const;
type Pointer=Readonly<{path:string;pin:string}>;
type Source=Readonly<{schema:string;digest:string;origin:string;root:string;followups:readonly string[];sourceLayer:Readonly<{reviewReceipt:string;receipt:string}>}>;
type Proof=Readonly<{schema:string;sourcePin:string;sourceDigest:string;codePin:string;runId:string;runPin:string;logPin:string;test:string}>;
type Run=Readonly<{version:number;id:string;state:string;exitCode:number;command:string;startedAtMs:number;finishedAtMs:number}>;
type VerificationPorts=Readonly<{source:(signal:AbortSignal,sourcePin:string)=>Promise<Uint8Array>;code:(signal:AbortSignal)=>Promise<Uint8Array>;proof:(path:string,signal:AbortSignal)=>Promise<Uint8Array>;run:(id:string,signal:AbortSignal)=>Promise<Readonly<{record:Uint8Array;log:Uint8Array}>>;sourceGuard:<T>(source:Source,signal:AbortSignal,body:()=>Promise<T>)=>Promise<T>}>;
const decode=(bytes:Uint8Array)=>JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(bytes));
const suffix=(options?:BimCandidateSourceOptionsV1)=>options?.sourceIntent?" "+options.sourceIntent:"";
const marker=(sourcePin:string,sourceDigest:string,codePin:string,options?:BimCandidateSourceOptionsV1)=>"BIM_MOUNTED_DXF_VERIFIED "+sourcePin+" "+sourceDigest+" "+codePin+suffix(options);
const command=(sourcePin:string,codePin:string,options?:BimCandidateSourceOptionsV1)=>{const bytes=Buffer.from(["repo","tools","exec","--light","bun","--",script,"--worker",sourcePin,codePin,...(options?.sourceIntent?["--source-intent",options.sourceIntent]:[])].join(" "));let end=Math.min(bytes.length,runSchema.definitions.Policy.const.maximumCommandCharacters);while(end<bytes.length&&(bytes[end]!&0xc0)===0x80)end--;return bytes.subarray(0,end).toString("utf8");};
const startedMarker=(sourcePin:string,sourceDigest:string,codePin:string,options?:BimCandidateSourceOptionsV1)=>"BIM_MOUNTED_DXF_STARTED "+sourcePin+" "+sourceDigest+" "+codePin+suffix(options);
const proofPath=(sourcePin:string)=>join(generated,"dm-"+sourcePin.slice(0,20)+".json");

function sourceOf(bytes:Uint8Array,pin:string):Source {
 assert.ok(digest.test(pin)&&sha(bytes)===pin,"Exact approved BIM source receipt required");
 const source=decode(bytes) as Source;
 assert.ok(source?.schema==="semio.bim.candidate-source/v1"&&digest.test(source.digest??"")&&isAbsolute(source.root??"")&&isAbsolute(source.origin??"")&&
  Array.isArray(source.followups)&&source.followups.length===bimReleaseFollowupCountV1&&source.followups.every(pin=>typeof pin==="string"&&digest.test(pin))&&
  source.sourceLayer?.reviewReceipt===bimReleaseToolingReviewPinV1&&source.sourceLayer.receipt===source.followups.at(-1),
  "Final reviewed BIM source required");
 return source;
}

/** 🎯️ Requires the unique exact successful libtest result and the source-bound worker marker. */
export function verifyBimMountedDxfTerminalV1(log:string,sourcePin:string,sourceDigest:string,codePin:string,options?:BimCandidateSourceOptionsV1):void {
 assert.ok(Buffer.byteLength(log)<=32*1024*1024,"Bounded governed test terminal required");
 const lines=log.split(/\r?\n/u),runs=lines.filter(line=>/^running \d+ tests?$/u.test(line));
 const cases=lines.filter(line=>/^test \S+ \.\.\./u.test(line)),summaries=lines.filter(line=>line.startsWith("test result:"));
 const marks=lines.filter(line=>line.startsWith("BIM_MOUNTED_DXF_VERIFIED ")),starts=lines.filter(line=>line.startsWith("BIM_MOUNTED_DXF_STARTED "));
 assert.deepEqual(runs,["running 1 test"],"Exactly one executed test required");
 assert.deepEqual(cases,["test "+BIM_MOUNTED_DXF_TEST_V1+" ... ok"],"Exact passing DXF test required");
 assert.equal(summaries.length,1,"Unique test summary required");
 assert.match(summaries[0]!,/^test result: ok\. 1 passed; 0 failed; 0 ignored; 0 measured; (?:0|[1-9]\d*) filtered out(?:; finished in \d+(?:\.\d+)?s)?$/u,"Successful libtest summary required");
 assert.deepEqual(starts,[startedMarker(sourcePin,sourceDigest,codePin,options)],"Exact source-bound start required");
 assert.deepEqual(marks,[marker(sourcePin,sourceDigest,codePin,options)],"Exact source-bound completion required");
 assert.ok(lines.indexOf(starts[0]!)<lines.indexOf(runs[0]!)&&lines.indexOf(runs[0]!)<lines.indexOf(cases[0]!)&&lines.indexOf(cases[0]!)<lines.indexOf(summaries[0]!)&&lines.indexOf(summaries[0]!)<lines.indexOf(marks[0]!),"Ordered completed test required");
}

/** 🧾️ Verifies a candidate-bound receipt and its current governed terminal using injectable read-only ports. */
export async function verifyBimCandidateMountedDxfWithPortsV1(sourcePin:string,pointer:Pointer,signal:AbortSignal,ports:VerificationPorts,options?:BimCandidateSourceOptionsV1):Promise<void>{
 signal.throwIfAborted();assert.ok(digest.test(sourcePin)&&pointer.path===proofPath(sourcePin)&&digest.test(pointer.pin),"Exact mounted DXF receipt pointer required");
 const sourceBytes=await ports.source(signal,sourcePin),source=sourceOf(sourceBytes,sourcePin),proofBytes=await ports.proof(pointer.path,signal);
 assert.equal(sha(proofBytes),pointer.pin,"Mounted DXF receipt changed");
 const proof=decode(proofBytes) as Proof;
 assert.ok(proof?.schema==="semio.bim.mounted-dxf-test/v1"&&proof.sourcePin===sourcePin&&proof.sourceDigest===source.digest&&
  digest.test(proof.codePin??"")&&runId.test(proof.runId??"")&&digest.test(proof.runPin??"")&&digest.test(proof.logPin??"")&&proof.test===BIM_MOUNTED_DXF_TEST_V1,
  "Mounted DXF receipt does not bind this candidate");
 await ports.sourceGuard(source,signal,async()=>{
  assert.equal(sha(await ports.code(signal)),proof.codePin,"Mounted DXF gate code changed");
  const current=await ports.run(proof.runId,signal);
  assert.equal(sha(current.record),proof.runPin,"Governed run record changed");
  assert.equal(sha(current.log),proof.logPin,"Governed run terminal changed");
  const run=decode(current.record) as Run;
  assert.ok(run?.version===1&&run.id===proof.runId&&run.state==="finished"&&run.exitCode===0&&run.command===command(sourcePin,proof.codePin,options)&&
   Number.isSafeInteger(run.startedAtMs)&&Number.isSafeInteger(run.finishedAtMs)&&run.finishedAtMs>=run.startedAtMs,"Exact completed governed run required");
  verifyBimMountedDxfTerminalV1(new TextDecoder("utf-8",{fatal:true}).decode(current.log),sourcePin,source.digest,proof.codePin,options);
  signal.throwIfAborted();
  assert.equal(sha(await ports.source(signal,sourcePin)),sourcePin,"BIM source receipt changed during verification");
  assert.equal(sha(await ports.code(signal)),proof.codePin,"Mounted DXF gate code changed during verification");
  assert.equal(sha(await ports.proof(pointer.path,signal)),pointer.pin,"Mounted DXF receipt changed during verification");
  const again=await ports.run(proof.runId,signal);
  assert.equal(sha(again.record),proof.runPin,"Governed run record changed during verification");
  assert.equal(sha(again.log),proof.logPin,"Governed run terminal changed during verification");
 });
}

async function physical(path:string,signal:AbortSignal,maximum=32*1024*1024):Promise<Buffer>{
 signal.throwIfAborted();const first=await lstat(path,{bigint:true});
 assert.ok(first.isFile()&&first.size<=BigInt(maximum)&&await realpath(dirname(path))===dirname(path),"Bounded physical evidence file required");
 const same=(x:typeof first)=>x.isFile()&&x.dev===first.dev&&x.ino===first.ino&&x.size===first.size&&x.mtimeNs===first.mtimeNs&&x.ctimeNs===first.ctimeNs;
 const file=await open(path,constants.O_RDONLY|(constants.O_NONBLOCK??0)|(constants.O_NOFOLLOW??0));
 try{assert.ok(same(await file.stat({bigint:true})),"Evidence changed before reading");const bytes=Buffer.alloc(Number(first.size));let at=0;
  while(at<bytes.length){signal.throwIfAborted();const result=await file.read(bytes,at,bytes.length-at,at);assert.ok(result.bytesRead>0,"Evidence ended early");at+=result.bytesRead;}
  assert.ok(same(await file.stat({bigint:true}))&&same(await lstat(path,{bigint:true})),"Evidence changed during reading");return bytes;
 }finally{await file.close();}
}

async function guarded<T>(source:Source,signal:AbortSignal,body:()=>Promise<T>):Promise<T>{
 return withVerifiedCheckoutSnapshotV1({workspace:source.origin,digest:source.digest,signal,immutableFiles:true},async held=>{
  assert.equal(held.root,source.root,"Final BIM source root changed");
  await held.requireFiles([manifest,...testFiles.map(([path])=>path)]);
  for(const [path,pin] of testFiles)assert.equal(sha(await physical(join(held.root,path),signal)),pin,"Required mounted DXF source changed");
  return body();
 });
}
const native=(options?:BimCandidateSourceOptionsV1):VerificationPorts=>({
 async source(signal,sourcePin){
  const result=await selectBimFinalSourceV1(generated,sourcePin,signal,async path=>{
   try{return await physical(path,signal,4*1024*1024);}
   catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return undefined;throw error;}
  },options?.sourceIntent?{intent:options.sourceIntent}:undefined);
  return result.bytes;
 },
 async code(signal){
  const files=await Promise.all([script,sourceSelector].map(path=>physical(path,signal,1024*1024)));
  return Buffer.from(JSON.stringify(files.map(sha)));
 },
 proof:(path,signal)=>physical(path,signal,1024*1024),
 async run(id,signal){assert.ok(runId.test(id));const dir=machinePathV1(root,".cache/f/runs",id);return {record:await physical(join(dir,"run.json"),signal,1024*1024),log:await physical(join(dir,"output.log"),signal)};},
 sourceGuard:guarded,
});

/** 🛡️ Revalidates the candidate, gate code and repository-owned terminal before promotion. */
export function verifyBimCandidateMountedDxfV1(sourcePin:string,pointer:Pointer,signal:AbortSignal,options?:BimCandidateSourceOptionsV1):Promise<void>{
 return verifyBimCandidateMountedDxfWithPortsV1(sourcePin,pointer,signal,native(options),options);
}

/** 🆕️ Starts a distinct governed run while preserving its inherited capacity and machine settings. */
export function bimMountedDxfRunEnvironmentV1(base:NodeJS.ProcessEnv):NodeJS.ProcessEnv{
 const env={...base};delete env.SEMIO_RUN_DIRECTORY;delete env.SEMIO_RUN_ID;return env;
}

async function child(args:readonly string[],cwd:string,signal:AbortSignal,inherit:boolean):Promise<{code:number;stdout:string}>{
 signal.throwIfAborted();let env:NodeJS.ProcessEnv={...process.env,SEMIO_LANGUAGE:"en",CARGO_TERM_COLOR:"never"};
 delete env.RUST_TEST_NOCAPTURE;delete env.RUST_TEST_THREADS;
 if(!inherit)env=bimMountedDxfRunEnvironmentV1(env);
 const processChild=spawn("repo",args,{cwd,signal,env,stdio:["ignore",inherit?"inherit":"pipe",inherit?"inherit":"pipe"]});
 let first="",found="";
 const observe=(chunk:Buffer,output:NodeJS.WriteStream)=>{
  const text=chunk.toString("utf8");output.write(text);
  if(!found){first+=text;if(first.length>16384)first=first.slice(0,16384);const match=/^Run ([0-9]{8}T[0-9]{9}Z-[0-9]+-[a-z0-9]+):/mu.exec(first);if(match)found=match[1]!;}
 };
 processChild.stdout?.on("data",(chunk:Buffer)=>observe(chunk,process.stdout));
 processChild.stderr?.on("data",(chunk:Buffer)=>observe(chunk,process.stderr));
 const code=await new Promise<number>((done,fail)=>{processChild.once("error",fail);processChild.once("close",(status,reason)=>reason===null&&status!==null?done(status):fail(Error("Governed test interrupted")));});
 signal.throwIfAborted();return {code,stdout:found};
}

async function worker(sourcePin:string,codePin:string,signal:AbortSignal,options?:BimCandidateSourceOptionsV1){
 const ports=native(options);
 assert.ok(digest.test(sourcePin)&&digest.test(codePin));assert.equal(sha(await ports.code(signal)),codePin,"Gate code changed");
 const initial=await ports.source(signal,sourcePin),source=sourceOf(initial,sourcePin);
 await guarded(source,signal,async()=>{
  console.log(startedMarker(sourcePin,source.digest,codePin,options));
  const result=await child(["cargo","--store=shared","--configuration=prototype","--parallelism=1","--","test","--manifest-path",join(source.root,manifest),
   "--locked","-p",target,"--lib","--","--exact",BIM_MOUNTED_DXF_TEST_V1,"--color=never","--test-threads=1"],source.root,signal,true);
  assert.equal(result.code,0,"Governed mounted DXF test failed");
  assert.equal(sha(await ports.source(signal,sourcePin)),sourcePin,"BIM source receipt changed");
  assert.equal(sha(await ports.code(signal)),codePin,"Gate code changed during test");
 });
 signal.throwIfAborted();console.log(marker(sourcePin,source.digest,codePin,options));
}

type PublicationPorts=Readonly<{verifyBefore:()=>Promise<void>;publish:()=>Promise<Pointer>;verifyAfter:(pointer:Pointer)=>Promise<void>;rollback:(pointer:Pointer)=>Promise<void>}>;
/** 📄️ Serializes the exact bytes verified and published for one mounted DXF receipt. */
export function bimMountedDxfProofBytesV1(value:unknown):Buffer{return Buffer.from(JSON.stringify(value,null,2)+"\n");}

/** 🧷️ Publishes only after verification and rolls back a failed or cancelled final recheck. */
export async function publishBimMountedDxfVerifiedV1(signal:AbortSignal,ports:PublicationPorts):Promise<Pointer>{
 signal.throwIfAborted();await ports.verifyBefore();signal.throwIfAborted();let pointer:Pointer|undefined;
 try{pointer=await ports.publish();signal.throwIfAborted();await ports.verifyAfter(pointer);signal.throwIfAborted();return pointer;}
 catch(error){if(pointer)await ports.rollback(pointer);throw error;}
}

/** ▶️ Runs one governed test and publishes only a candidate-bound verified success. */
export async function runBimCandidateMountedDxfV1(sourcePin:string,signal:AbortSignal,options?:BimCandidateSourceOptionsV1):Promise<Pointer>{
 assert.ok(options?.sourceIntent===undefined||options.sourceIntent===bimCombinedScheduleIntentV1,"Invalid BIM source intent");
 const ports=native(options);
 assert.ok(digest.test(sourcePin),"Exact final BIM source pin required");signal.throwIfAborted();
 const destination=proofPath(sourcePin);
 let existing:Buffer|undefined;
 try{existing=await physical(destination,signal,1024*1024);}catch(error){if((error as NodeJS.ErrnoException).code!=="ENOENT")throw error;}
 if(existing){const pointer={path:destination,pin:sha(existing)};await verifyBimCandidateMountedDxfV1(sourcePin,pointer,signal,options);return pointer;}
 const initial=await ports.source(signal,sourcePin),source=sourceOf(initial,sourcePin),codePin=sha(await ports.code(signal));
 const started=Date.now();
 await guarded(source,signal,async()=>{assert.equal(sha(await ports.source(signal,sourcePin)),sourcePin);});
 const result=await child(["tools","exec","--light","bun","--",script,"--worker",sourcePin,codePin,...(options?.sourceIntent?["--source-intent",options.sourceIntent]:[])],root,signal,false);
 assert.equal(result.code,0,"Governed mounted DXF run failed");assert.ok(runId.test(result.stdout),"Governed run identity missing");
 const observed=await ports.run(result.stdout,signal),record=decode(observed.record) as Run;
 assert.ok(record.startedAtMs>=started,"A newly issued governed run is required");
 const proof:Proof={schema:"semio.bim.mounted-dxf-test/v1",sourcePin,sourceDigest:source.digest,codePin,runId:result.stdout,runPin:sha(observed.record),logPin:sha(observed.log),test:BIM_MOUNTED_DXF_TEST_V1};
 const bytes=bimMountedDxfProofBytesV1(proof),provisional={path:destination,pin:sha(bytes)};
 const fake:VerificationPorts={...ports,proof:async()=>bytes};
 const check=()=>verifyBimCandidateMountedDxfWithPortsV1(sourcePin,provisional,signal,fake,options);
 let withdraw:(()=>Promise<void>)|undefined;
 return publishBimMountedDxfVerifiedV1(signal,{
  verifyBefore:check,
  publish:async()=>{withdraw=await publishBimProofV1(destination,bytes,check,signal);return provisional;},
  verifyAfter:pointer=>verifyBimCandidateMountedDxfV1(sourcePin,pointer,signal),
  rollback:async()=>{assert.ok(withdraw,"Owned proof withdrawal required");await withdraw();},
 });
}

if(import.meta.main){
 const [mode,sourcePin,codePin,...rest]=process.argv.slice(2),controller=new AbortController(),stop=()=>controller.abort(Error("Mounted DXF test cancelled"));
 process.once("SIGINT",stop);process.once("SIGTERM",stop);
 try{
  if(mode==="--worker"){
   assert.ok(sourcePin&&codePin&&(rest.length===0||(rest.length===2&&rest[0]==="--source-intent"&&rest[1]===bimCombinedScheduleIntentV1)));
   await worker(sourcePin,codePin,controller.signal,rest.length?{sourceIntent:bimCombinedScheduleIntentV1}:undefined);
  }
  else{assert.ok(mode&&sourcePin===undefined&&codePin===undefined&&rest.length===0,"Provide the final BIM source receipt SHA-256");console.log(JSON.stringify(await runBimCandidateMountedDxfV1(mode,controller.signal)));}
 }finally{process.off("SIGINT",stop);process.off("SIGTERM",stop);}
}
