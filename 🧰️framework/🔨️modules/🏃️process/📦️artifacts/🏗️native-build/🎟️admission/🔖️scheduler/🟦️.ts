import {createHash} from "node:crypto";
import {spawnSync} from "node:child_process";
import {chmodSync,copyFileSync,existsSync,lstatSync,mkdtempSync,readFileSync,renameSync,writeFileSync,rmSync} from "node:fs";
import {dirname,isAbsolute,join,resolve,win32} from "node:path";
import {validateJsonSchemaSubset} from "../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import { runtimeParseTomlV1 } from "../../../../../../📦️packages/🟦️typescript/⚙️runtime/📄️parse/🟦️.ts";
import {schedulerProofResultV1} from "./🔎️proof/🟦️.ts";
import { refuseNativeBuildV1 } from "../../📖️texts/🟦️.ts";

const protocol=Object.freeze({...schema.definitions.Protocol.const});
const digestOf=(bytes:Uint8Array|string)=>createHash("sha256").update(bytes).digest("hex");

/** 🧾️ Proves that the scheduler executables on disk are the build of exactly these sources under this compiler identity. */
export type SchedulerReceiptV1=Readonly<{version:1;identity:string;inputs:readonly Readonly<{path:string;digest:string}>[];executables:readonly Readonly<{name:string;path:string;size:number;ino:string;mtimeNs:string}>[]}>;

/** 🏷️ Hashes the compiler generation with every Cargo and Rust environment entry that can change the produced binary. */
export function schedulerIdentityV1(toolchain:string,environment:Readonly<Record<string,string|undefined>>):string{
 const entries=Object.entries(environment).filter(([name,value])=>value!==undefined&&protocol.environmentPrefixes.some(prefix=>name.startsWith(prefix))).sort(([a],[b])=>a<b?-1:a>b?1:0);
 return digestOf(JSON.stringify({version:protocol.version,toolchain,entries}));
}

/** 🧭️ Uses the admitted Cargo manifest for both scheduler compilation and its source receipt. */
export function schedulerSelectedManifestV1(args:readonly string[],cwd:string):string{
 let manifest:string|undefined;
 for(let index=0;index<args.length;index++){
  const arg=args[index]!;
  if(arg==="--")break;
  let value:string|undefined;
  if(arg==="--manifest-path"){value=args[++index];if(!value||value.startsWith("-"))throw Error("Scheduler manifest path requires a value");}
  else if(arg.startsWith("--manifest-path=")){value=arg.slice("--manifest-path=".length);if(!value)throw Error("Scheduler manifest path requires a value");}
  else continue;
  if(manifest!==undefined)throw refuseNativeBuildV1("invalid","admission.one-scheduler-manifest-path-required");
  manifest=value;
 }
 return resolve(cwd,manifest??"Cargo.toml");
}

/** 📂️ Lists the manifest, lockfile, binary sources and the scheduler's shared process owner. */
export function schedulerInputsV1(manifest:string):readonly string[]{
 const document=runtimeParseTomlV1(readFileSync(manifest,"utf8")) as {bin?:Array<{name?:string;path?:string}>},directory=dirname(manifest);
 const inputs=[manifest,join(directory,"Cargo.lock")];
 for(const row of document.bin??[]){
  const source=resolve(directory,row.path??"src/main.rs");inputs.push(source);
  if(row.name==="semio-build-scheduler"){
   const owner=dirname(source),path=join(owner,"🔖️scheduler","🧬️schema","🔣️.json"),bytes=readFileSync(path);
   if(bytes.byteLength>protocol.maximumInputBytes)throw refuseNativeBuildV1("invalid","admission.bounded-scheduler-input-required");
   const roster=(JSON.parse(bytes.toString("utf8")) as {definitions?:{ProcessOwnerInputs?:{const?:unknown}}}).definitions?.ProcessOwnerInputs?.const;
   if(validateJsonSchemaSubset(schema.definitions.ProcessOwnerInputsContract,roster,schema).length||!Array.isArray(roster)||roster.some(value=>typeof value!=="string"||value.includes("\0")||isAbsolute(value)||win32.isAbsolute(value)||/^[A-Za-z]:/u.test(value)))throw Error("Closed scheduler process-owner input roster required");
   for(const path of roster)inputs.push(resolve(owner,path));
  }
 }
 return inputs;
}

/** 🔗️ Gives a Cargo hard-linked executable its own inode before recording its receipt. */
export function detachSchedulerExecutableV1(path:string):void{
 const row=lstatSync(path);if(!row.isFile()||row.isSymbolicLink())throw refuseNativeBuildV1("invalid","admission.plain-scheduler-file-required");if(row.nlink===1)return;
 const directory=mkdtempSync(join(dirname(path),".sched-")),copy=join(directory,"binary");
 try{copyFileSync(path,copy);chmodSync(copy,row.mode&0o7777);renameSync(copy,path);}finally{rmSync(directory,{recursive:true,force:true});}
}

const stamp=(path:string)=>{const row=lstatSync(path,{bigint:true});if(!row.isFile()||row.isSymbolicLink()||row.nlink!==1n)throw refuseNativeBuildV1("invalid","admission.plain-scheduler-file-required");return row;};
const inputRows=(manifest:string)=>schedulerInputsV1(manifest).map(path=>{const bytes=readFileSync(path);if(bytes.byteLength>protocol.maximumInputBytes)throw refuseNativeBuildV1("invalid","admission.bounded-scheduler-input-required");return Object.freeze({path,digest:digestOf(bytes)});});

/** 🔏️ Binds executable proof to the ordered content of every admitted scheduler input. */
export function schedulerInputDigestsV1(manifest:string):readonly string[]{return inputRows(manifest).map(row=>row.digest);}
export function schedulerSourceDigestV1(manifest:string):string{return schedulerDigestInputsV1(schedulerInputDigestsV1(manifest));}
export function schedulerDigestInputsV1(digests:readonly string[]):string{return digestOf(JSON.stringify(digests));}

/** 🗂️ Isolates Cargo fingerprints and artifacts by scheduler source and compiler identity. */
export function schedulerDirectoriesV1(target:string,build:string,source:string,identity:string,attempt=0):Readonly<{target:string;build:string}>{
 const lane=digestOf(JSON.stringify([source,identity])).slice(0,32)+(attempt?"-"+attempt:"");return Object.freeze({target:join(target,"s",lane),build:join(build,"s",lane)});
}
export function schedulerReceiptSourceDigestV1(rows:readonly Readonly<{digest:string}>[]):string{return schedulerDigestInputsV1(rows.map(row=>row.digest));}

/** 🚦️ Selects a bounded clean lane when a prior scheduler executable fails its source proof. */
export function schedulerAvailableDirectoriesV1(target:string,build:string,source:string,identity:string,profile:string,exists:(path:string)=>boolean=existsSync,probe:(path:string,digest:string)=>boolean=schedulerExecutableMatchesV1,platform:string=process.platform):Readonly<{target:string;build:string}>{
 for(let attempt=0;attempt<4;attempt++){const directories=schedulerDirectoriesV1(target,build,source,identity,attempt),binary=join(directories.target,profile,"semio-build-scheduler"+(platform==="win32"?".exe":""));if(!exists(binary)||probe(binary,source))return directories;}
 throw refuseNativeBuildV1("failed","admission.no-scheduler-compilation-lane-with-valid-source");
}

/** 🪪️ An executable must itself report the exact input digest it was built with. */
export function schedulerExecutableMatchesV1(path:string,digest:string,probe:(path:string,args:readonly string[])=>{status:number|null;stdout:string}=(file,args)=>spawnSync(file,[...args],{encoding:"utf8",timeout:5000,maxBuffer:256,windowsHide:true})):boolean{
 try{const result=probe(path,["--semio-scheduler-source"]);return result.status===0&&result.stdout.trim()===digest;}catch{return false;}
}

/** 🔍️ Checks the physical executable and reports only its bounded proof facts. */
export function requireSchedulerSourceProofV1(path:string,expected:string,source:string):void{
 const probe=source===expected?spawnSync(path,["--semio-scheduler-source"],{encoding:"utf8",timeout:5000,maxBuffer:256,windowsHide:true}):{status:null,stdout:null};
 const result=schedulerProofResultV1(expected,source,probe);
 if(result.reason!=="ok")throw refuseNativeBuildV1("failed","admission.build-scheduler-proof-refused",{detail:JSON.stringify(result)});
}

/** 📸️ Records the receipt after a successful build; any unreadable or unusual file refuses it. */
export function captureSchedulerReceiptV1(identity:string,manifest:string,executables:ReadonlyMap<string,string>):SchedulerReceiptV1|undefined{
 try{
  const rows=[...executables].sort(([a],[b])=>a<b?-1:a>b?1:0).map(([name,path])=>{const row=stamp(path);return Object.freeze({name,path,size:Number(row.size),ino:String(row.ino),mtimeNs:String(row.mtimeNs)});});
  const receipt:SchedulerReceiptV1=Object.freeze({version:1,identity,inputs:Object.freeze(inputRows(manifest)),executables:Object.freeze(rows)});
  return validateJsonSchemaSubset(schema.definitions.Receipt,receipt,schema).length?undefined:receipt;
 }catch{return undefined;}
}

type SchedulerReceiptMissReasonV1="receipt-missing"|"receipt-unreadable"|"compiler-environment-identity"|"source-unreadable"|"source-location"|"source-identity"|"executable-stamp"|"executable-self-proof";
type SchedulerReceiptCheckV1<T>=Readonly<{value:T;reason?:never}|{reason:SchedulerReceiptMissReasonV1;value?:never}>;

export function schedulerReceiptMissLineV1(reason:SchedulerReceiptMissReasonV1):string{
 const row={version:1,reason};
 if(validateJsonSchemaSubset(schema.definitions.MissProgress,row,schema).length)throw Error("Closed scheduler receipt miss reason required");
 return "[scheduler-receipt-miss] "+JSON.stringify(row);
}

function checkSchedulerReceiptV1(receipt:SchedulerReceiptV1,identity:string,manifest:string,contentOnly=false):SchedulerReceiptCheckV1<ReadonlyMap<string,string>>{
 if(receipt.identity!==identity)return {reason:"compiler-environment-identity"};
 let now:ReturnType<typeof inputRows>;
 try{now=inputRows(manifest);}catch{return {reason:"source-unreadable"};}
 if(now.length!==receipt.inputs.length)return {reason:"source-identity"};
 for(const [index,row] of now.entries()){
  const original=receipt.inputs[index]!;
  if(!contentOnly&&row.path!==original.path)return {reason:"source-location"};
  if(row.digest!==original.digest)return {reason:"source-identity"};
 }
 try{for(const row of receipt.executables){const actual=stamp(row.path);if(Number(actual.size)!==row.size||String(actual.ino)!==row.ino||String(actual.mtimeNs)!==row.mtimeNs)return {reason:"executable-stamp"};}}
 catch{return {reason:"executable-stamp"};}
 return {value:new Map(receipt.executables.map(row=>[row.name,row.path]))};
}

/** 🔏️ Admits a scheduler receipt for the exact selected source bytes and compiler, even when the source has moved to a held checkout. */
export function inspectCapturedSchedulerReceiptV1(path:string,identity:string,manifest:string,probe:(path:string,digest:string)=>boolean=schedulerExecutableMatchesV1):SchedulerReceiptCheckV1<ReadonlyMap<string,string>>{
 const receipt=readSchedulerReceiptCheckV1(path);if(!receipt.value)return {reason:receipt.reason};
 const checked=checkSchedulerReceiptV1(receipt.value,identity,manifest,true);if(!checked.value)return checked;
 if(!checked.value.has("semio-build-scheduler"))return {reason:"executable-self-proof"};
 let digest:string;try{digest=schedulerSourceDigestV1(manifest);}catch{return {reason:"source-unreadable"};}
 return [...checked.value.values()].every(value=>probe(value,digest))?checked:{reason:"executable-self-proof"};
}

/** ✅️ Returns the recorded executables only while sources, compiler identity and every executable stamp are unchanged. */
export function schedulerReceiptHoldsV1(receipt:SchedulerReceiptV1|undefined,identity:string,manifest:string):ReadonlyMap<string,string>|undefined{
 return receipt&&checkSchedulerReceiptV1(receipt,identity,manifest).value;
}

function readSchedulerReceiptCheckV1(path:string):SchedulerReceiptCheckV1<SchedulerReceiptV1>{
 let bytes:Buffer;
 try{bytes=readFileSync(path);}catch(error){return {reason:(error as NodeJS.ErrnoException)?.code==="ENOENT"?"receipt-missing":"receipt-unreadable"};}
 if(bytes.byteLength>protocol.maximumReceiptBytes)return {reason:"receipt-unreadable"};
 try{
  const value=JSON.parse(bytes.toString("utf8"));
  return validateJsonSchemaSubset(schema.definitions.Receipt,value,schema).length?{reason:"receipt-unreadable"}:{value:value as SchedulerReceiptV1};
 }catch{return {reason:"receipt-unreadable"};}
}

/** 📖️ Reads and schema-admits the stored receipt text. */
export function readSchedulerReceiptV1(path:string):SchedulerReceiptV1|undefined{return readSchedulerReceiptCheckV1(path).value;}

/** 🔍️ Admits a receipt only when all recorded executables prove the current scheduler source. */
export function inspectSchedulerReceiptExecutablesV1(path:string,identity:string,manifest:string,sourceDigest:()=>string):SchedulerReceiptCheckV1<ReadonlyMap<string,string>>{
 const receipt=readSchedulerReceiptCheckV1(path);
 if(receipt.value===undefined)return {reason:receipt.reason};
 const checked=checkSchedulerReceiptV1(receipt.value,identity,manifest);
 if(checked.value===undefined)return checked;
 if(!checked.value.has("semio-build-scheduler"))return {reason:"executable-self-proof"};
 let digest:string;
 try{digest=sourceDigest();}catch{return {reason:"source-unreadable"};}
 return [...checked.value.values()].every(path=>schedulerExecutableMatchesV1(path,digest))?checked:{reason:"executable-self-proof"};
}

/** 💾️ Publishes the receipt by atomic rename beside the executables. */
export function writeSchedulerReceiptV1(path:string,receipt:SchedulerReceiptV1):void{
 const temporary=path+"~"+process.pid;try{writeFileSync(temporary,JSON.stringify(receipt)+"\n",{flag:"w"});renameSync(temporary,path);}finally{rmSync(temporary,{force:true});}
}

/** 📄️ The receipt file name inside the compiler target directory. */
export function schedulerReceiptFileV1():string{return protocol.file;}

