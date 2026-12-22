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

/** ✅️ Returns the recorded executables only while sources, compiler identity and every executable stamp are unchanged. */
export function schedulerReceiptHoldsV1(receipt:SchedulerReceiptV1|undefined,identity:string,manifest:string):ReadonlyMap<string,string>|undefined{
 if(!receipt||receipt.identity!==identity)return undefined;
 try{
  const now=inputRows(manifest);
  if(now.length!==receipt.inputs.length||now.some((row,index)=>row.path!==receipt.inputs[index]!.path||row.digest!==receipt.inputs[index]!.digest))return undefined;
  for(const row of receipt.executables){const actual=stamp(row.path);if(Number(actual.size)!==row.size||String(actual.ino)!==row.ino||String(actual.mtimeNs)!==row.mtimeNs)return undefined;}
  return new Map(receipt.executables.map(row=>[row.name,row.path]));
 }catch{return undefined;}
}

/** 📖️ Reads and schema-admits the stored receipt text. */
export function readSchedulerReceiptV1(path:string):SchedulerReceiptV1|undefined{
 try{const bytes=readFileSync(path);if(bytes.byteLength>protocol.maximumReceiptBytes)return undefined;const value=JSON.parse(bytes.toString("utf8"));return validateJsonSchemaSubset(schema.definitions.Receipt,value,schema).length?undefined:value as SchedulerReceiptV1;}catch{return undefined;}
}

type SchedulerReceiptMissV1="receipt-missing"|"receipt-unreadable"|"compiler-environment-identity"|"source-unreadable"|"source-location"|"source-identity"|"executable-stamp"|"executable-self-proof";

/** 🔎️ Reuses only a receipt whose input and executable proofs remain current. */
export function inspectSchedulerReceiptExecutablesV1(path:string,identity:string,manifest:string,source:()=>string):Readonly<{value?:ReadonlyMap<string,string>;reason?:SchedulerReceiptMissV1}>{
 const receipt=readSchedulerReceiptV1(path);if(!receipt)return {reason:existsSync(path)?"receipt-unreadable":"receipt-missing"};
 if(receipt.identity!==identity)return {reason:"compiler-environment-identity"};
 let inputs:readonly Readonly<{path:string;digest:string}>[];try{inputs=inputRows(manifest);}catch{return {reason:"source-unreadable"};}
 if(inputs.length!==receipt.inputs.length||inputs.some((row,index)=>row.path!==receipt.inputs[index]!.path))return {reason:"source-location"};
 if(inputs.some((row,index)=>row.digest!==receipt.inputs[index]!.digest))return {reason:"source-identity"};
 const value=schedulerReceiptHoldsV1(receipt,identity,manifest);if(!value)return {reason:"executable-stamp"};if(!value.has("semio-build-scheduler"))return {reason:"executable-self-proof"};
 let digest:string;try{digest=source();}catch{return {reason:"source-unreadable"};}
 if(schedulerReceiptSourceDigestV1(receipt.inputs)!==digest||![...value.values()].every(executable=>schedulerExecutableMatchesV1(executable,digest)))return {reason:"executable-self-proof"};
 return {value};
}

/** 📸️ Reuses a receipt for a captured snapshot whose input bytes, compiler identity and executable self-proof match the recorded build. */
export function inspectCapturedSchedulerReceiptV1(path:string,identity:string,manifest:string,proof:(executable:string,digest:string)=>boolean=schedulerExecutableMatchesV1):Readonly<{value?:ReadonlyMap<string,string>;reason?:SchedulerReceiptMissV1}>{
 const receipt=readSchedulerReceiptV1(path);if(!receipt)return {reason:existsSync(path)?"receipt-unreadable":"receipt-missing"};
 if(receipt.identity!==identity)return {reason:"compiler-environment-identity"};
 let digests:readonly string[];try{digests=schedulerInputDigestsV1(manifest);}catch{return {reason:"source-unreadable"};}
 if(digests.length!==receipt.inputs.length)return {reason:"source-location"};
 if(digests.some((digest,index)=>digest!==receipt.inputs[index]!.digest))return {reason:"source-identity"};
 const value=new Map(receipt.executables.map(row=>[row.name,row.path]));
 try{for(const row of receipt.executables){const actual=stamp(row.path);if(Number(actual.size)!==row.size||String(actual.ino)!==row.ino||String(actual.mtimeNs)!==row.mtimeNs)return {reason:"executable-stamp"};}}catch{return {reason:"executable-stamp"};}
 if(!value.has("semio-build-scheduler"))return {reason:"executable-self-proof"};
 const digest=schedulerDigestInputsV1(digests);
 return [...value.values()].every(executable=>proof(executable,digest))?{value}:{reason:"executable-self-proof"};
}

/** 📣️ Reports a bounded, schema-defined scheduler receipt miss without exposing source paths. */
export function schedulerReceiptMissLineV1(reason:SchedulerReceiptMissV1):string{const value={version:1,reason};if(validateJsonSchemaSubset(schema.definitions.MissProgress,value,schema).length)throw Error("Valid scheduler receipt miss required");return "[scheduler-receipt-miss] "+JSON.stringify(value);}

/** 💾️ Publishes the receipt by atomic rename beside the executables. */
export function writeSchedulerReceiptV1(path:string,receipt:SchedulerReceiptV1):void{
 const temporary=path+"~"+process.pid;try{writeFileSync(temporary,JSON.stringify(receipt)+"\n",{flag:"w"});renameSync(temporary,path);}finally{rmSync(temporary,{force:true});}
}

/** 📄️ The receipt file name inside the compiler target directory. */
export function schedulerReceiptFileV1():string{return protocol.file;}

