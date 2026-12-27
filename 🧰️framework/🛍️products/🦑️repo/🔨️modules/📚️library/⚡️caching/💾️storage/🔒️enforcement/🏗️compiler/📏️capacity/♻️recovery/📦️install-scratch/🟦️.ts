import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const policy=schema.definitions.Protocol.const;
type Entry=Readonly<{name:string;kind:string;bytes:number}>;

/** 🔏️ Refuses retirement unless its fresh census equals the actual dry-plan stamp. */
export function requireInstallScratchStampV1(actual:string,expected:string):void{
 if(!new RegExp(policy.stampPattern,"u").test(expected)||actual!==expected)throw Error("Exact current release scratch preview required");
}


/** 🧮️ Plans only the declared reproducible release directories and retains every other file. */
export function planInstallScratchV1(entries:readonly Entry[]):Readonly<{names:readonly string[];bytes:number}>{
 if(!Array.isArray(entries)||entries.length>policy.maximumEntries)throw Error("Bounded release scratch census required");
 const names:string[]=[],seen=new Set<string>();let bytes=0;
 for(const row of entries){
  if(!row||typeof row.name!=="string"||!row.name||row.name.includes("/")||row.name.includes("\\")||seen.has(row.name)||!Number.isSafeInteger(row.bytes)||row.bytes<0)throw Error("Exact release scratch census required");
  seen.add(row.name);
  if(row.kind==="symlink"||row.kind==="other")throw Error("Original release scratch entries required");
  if(policy.directories.includes(row.name)){
   if(row.kind!=="directory"||row.bytes>policy.maximumBytes-bytes)throw Error("Bounded release scratch directories required");
   names.push(row.name);bytes+=row.bytes;
  }else if(row.kind!=="file")throw Error("Undeclared release scratch directory");
 }
 return Object.freeze({names:Object.freeze(names.sort()),bytes});
}

/** 🧰️ Identifies installed binary depfiles and validates matching installed-package library depfiles. */
export function installScratchWitnessV1(installs:unknown,entries:readonly Readonly<{name:string;kind:string}>[]):readonly Readonly<{name:string;version:string}>[]{
 if(!installs||typeof installs!=="object"||Array.isArray(installs)||!Array.isArray(entries)||entries.length>policy.maximumEntries)throw Error("Cargo installation records required");
 const installed=new Map<string,string>(),packages=new Map<string,string>();
 for(const [key,value] of Object.entries(installs)){
  const match=/^([A-Za-z0-9_-]+) ([0-9][0-9A-Za-z.+-]*) \(/u.exec(key),bins=(value as {bins?:unknown})?.bins;
  if(!match||!Array.isArray(bins)||bins.length===0)throw Error("Exact installed tool records required");
  const packageName=match[1]!,library=packageName.replaceAll("-","_");
  if(packages.has(library)&&packages.get(library)!==packageName)throw Error("Ambiguous installed library records");
  packages.set(library,packageName);
  for(const name of bins){if(typeof name!=="string"||!/^[A-Za-z0-9_-]+$/u.test(name))throw Error("Bounded installed tool name required");if(installed.has(name)&&installed.get(name)!==match[2])throw Error("Conflicting installed tool records");installed.set(name,match[2]!);}
 }
 const files=new Map<string,string>();
 for(const row of entries){if(!row||typeof row.name!=="string"||!row.name||row.name.includes("/")||row.name.includes("\\")||files.has(row.name))throw Error("Exact release scratch census required");files.set(row.name,row.kind);}
 const witnesses:{name:string;version:string}[]=[];
 for(const row of entries){
  if(!row.name.endsWith(policy.depfileSuffix))continue;
  if(row.kind!=="file")throw Error("Installed tool scratch witness required");
  const name=row.name.slice(0,-policy.depfileSuffix.length),version=installed.get(name);
  if(version){witnesses.push({name,version});continue;}
  if(!name.startsWith(policy.libraryPrefix)||!packages.has(name.slice(policy.libraryPrefix.length))||files.get(name+policy.librarySuffix)!=="file")throw Error("Installed tool scratch witness required");
 }
 if(!witnesses.length)throw Error("Installed tool scratch witness required");
 return Object.freeze(witnesses);
}

import {createHash} from "node:crypto";
import {lstatSync,readFileSync,readdirSync} from "node:fs";
import {join,resolve} from "node:path";
import {withCargoCacheMaintenanceV1,deleteUnit} from "../../../../../../🧹️pruning/🟦️.ts";
import {repositoryCompilerLayoutV1} from "../../../📍️layout/🟦️.ts";
import {sameCallerCheckoutV1} from "../../../../../../📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts";
import {machinePathV1} from "../../../../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {requireCompilerWriterCustodyV1,requireCompilerExclusiveWriterCustodyV1} from "../../🟦️.ts";
import {requireNativeStorageReservationV1,type NativeStorageReservationV1} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🟦️.ts";
import {requireNativeStoragePathV1} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";
import {acquirePhysicalFileLocksV1} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/📁️physical/🟦️.ts";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {requireIssuedResourceControlInvocationV1,type ScriptInvocation} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {captureOwnedCommandV1,captureOwnedCommandResultV1} from "../../../../../../../../../../../🔨️modules/🏃️process/🎛️owned-execution/🟦️.ts";
import {assertNativeCacheDescriptorCustodyV1,planNativeCompilerDescriptorObservationV1,withNativeCompilerDescriptorWitnessesV1,assertNativeCompilerMountScopeV1,assertNativeCompilerSelectedDescriptorNamesV1,observeNativeCompilerCensusV1} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/💾️cache/📂️descriptors/🟦️.ts";
import descriptorSchema from "../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/💾️cache/🧬️schema/🔣️json/🟦️.ts";

type ScratchInput=Readonly<{storage:NativeStorageReservationV1;mode:"prototype"|"release";workspace:string;invocation:ScriptInvocation;control:ResourceLeaseControl}>;
type ScratchPlan=Readonly<{target:string;names:readonly string[];bytes:number;stamp:string}>;
type ScratchCensus=Readonly<{plan:Readonly<{names:readonly string[];bytes:number}>;stamp:string;rows:readonly Entry[];digests:ReadonlyMap<string,string>}>;
type ScratchGuard=Readonly<{pid:number;paths:readonly string[];check():void}>;

/** 🔍️ Previews reproducible install scratch under the authentic compiler writer and both Cargo stores. */
export function previewInstallScratchV1(input:ScratchInput):Promise<ScratchPlan|undefined>{return withInstallScratchV1(input,async plan=>plan);}

/** ♻️ Retires an exact previously previewed scratch plan after renewing every physical custody check. */
export function retireInstallScratchV1(input:ScratchInput,expected:string):Promise<ScratchPlan|undefined>{
 if(!new RegExp(policy.stampPattern,"u").test(expected))throw Error("Exact current release scratch preview required");
 return withInstallScratchV1(input,async(plan,census,guard)=>{
  requireInstallScratchStampV1(plan.stamp,expected);
  const {storage,control}=input,descriptor=planNativeCompilerDescriptorObservationV1(process.platform,[plan.target],storage.backing.root);
  const capture=async(command:string,args:readonly string[])=>{const result=await captureOwnedCommandResultV1(command,args,repositoryCompilerLayoutV1(storage.backing.root,input.mode).homeDirectory,{control,output:{maximumBytes:16777216,maximumLines:65536,overflow:"refuse"}});return{...result,reason:result.signal===null?"exit" as const:"cancelled" as const};};
  const mount=async()=>{if(process.platform==="darwin"){const p=descriptorSchema.definitions.CompilerMountPolicy.const;assertNativeCompilerMountScopeV1(await capture(p.command,p.args),storage.backing.root,descriptor.directories);}};
  return withNativeCompilerDescriptorWitnessesV1(descriptor.directories,()=>guard.check(),async witnesses=>{
   await mount();await witnesses.check();guard.check();
   await observeNativeCompilerCensusV1(async()=>{const observed=await capture(descriptor.command,descriptor.args);await mount();await witnesses.check();assertNativeCompilerSelectedDescriptorNamesV1(observed.stdout);for(const directory of descriptor.directories)assertNativeCacheDescriptorCustodyV1(observed,directory,{pid:guard.pid,paths:[directory,...guard.paths.filter(path=>path.startsWith(directory+"/"))]},descriptor.format);},control.signal);
   const fresh=census();requireInstallScratchStampV1(fresh.stamp,expected);const expectedRows=new Map(fresh.rows.map(row=>[row.name,row.bytes])),pending=new Set(plan.names);let removed=0;
   for(const name of plan.names){
    checkResourceLeaseControl(control);guard.check();await witnesses.check();await mount();await storage.recheck();const now=census();
    if(now.plan.names.length!==pending.size||now.plan.names.some(value=>!pending.has(value)))throw Error("Release scratch changed before retirement");
    for(const entry of pending)if(now.digests.get(entry)!==fresh.digests.get(entry)||now.rows.find(row=>row.name===entry)?.bytes!==expectedRows.get(entry))throw Error("Release scratch changed before retirement");
    const bytes=expectedRows.get(name);if(bytes===undefined||bytes>policy.maximumBytes-removed)throw Error("Release scratch retirement exceeds its bound");
    await deleteUnit(plan.target,{path:name,bytes,recencyMs:0,lockHeld:false,kind:"cargo-build"},control);removed+=bytes;pending.delete(name);
   }
   guard.check();await witnesses.check();await storage.recheck();return Object.freeze({...plan,bytes:removed});
  });
 },true);
}

async function withInstallScratchV1<T>(input:ScratchInput,body:(plan:ScratchPlan,census:()=>ScratchCensus,guard:ScratchGuard)=>Promise<T>,exclusive=false):Promise<T|undefined>{
 const {storage,control}=input;requireIssuedResourceControlInvocationV1(control,input.invocation);requireNativeStorageReservationV1(storage,control);requireCompilerWriterCustodyV1(storage.backing.root,control);if(exclusive)requireCompilerExclusiveWriterCustodyV1(storage.backing.root,control);if(!sameCallerCheckoutV1(input.invocation.capabilities,input.workspace))throw Error("Original compiler checkout required");const leaseDirectory=machinePathV1(input.workspace,".cache/b/l/m/data");
 if(storage.allocation.kind!=="compiler-workspace")throw Error("Original compiler workspace required");
 const layout=repositoryCompilerLayoutV1(storage.backing.root,input.mode),target=requireNativeStoragePathV1(storage.backing.root,join(layout.targetDirectory,policy.profile)),receipt=requireNativeStoragePathV1(storage.backing.root,join(layout.homeDirectory,".crates2.json"));
 return withCargoCacheMaintenanceV1({buildDirectory:layout.buildDirectory,relatedDirectories:[layout.targetDirectory],leaseDirectory,control,wait:false,deferPruneContention:true},async()=>{
  await storage.recheck();checkResourceLeaseControl(control);
  const root=lstatSync(target,{bigint:true});if(!root.isDirectory()||root.isSymbolicLink())throw Error("Original release target required");
  const locks=[".cargo-lock",".cargo-build-lock",".cargo-artifact-lock"].map(name=>join(target,name));
  const guard=await acquirePhysicalFileLocksV1(locks,control,{version:1,wait:false});
  try{
   const receiptFacts=lstatSync(receipt);if(!receiptFacts.isFile()||receiptFacts.isSymbolicLink()||receiptFacts.size>1048576)throw Error("Bounded Cargo installation receipt required");
   const records=JSON.parse(readFileSync(receipt,"utf8")) as {installs?:Record<string,{bins?:unknown}>};if(!records.installs||typeof records.installs!=="object")throw Error("Cargo installation records required");
   const entries=readdirSync(target,{withFileTypes:true}),witnesses=installScratchWitnessV1(records.installs,entries.map(row=>({name:row.name,kind:row.isSymbolicLink()?"symlink":row.isFile()?"file":row.isDirectory()?"directory":"other"})));
   for(const {name,version} of witnesses){const binary=requireNativeStoragePathV1(storage.backing.root,join(layout.homeDirectory,"bin",name+(process.platform==="win32"?".exe":""))),facts=lstatSync(binary);if(!facts.isFile()||facts.isSymbolicLink())throw Error("Original installed tool required");const output=await captureOwnedCommandV1(binary,["--version"],layout.homeDirectory,{control,output:{maximumBytes:4096,maximumLines:8}});if(!output.split(/\s+/u).includes(version))throw Error("Installed tool does not match Cargo receipt");}
   const census=()=>{let count=0;const digest=createHash("sha256"),digests=new Map<string,string>(),rows:Entry[]=[],current=lstatSync(target,{bigint:true});if(current.dev!==root.dev||current.ino!==root.ino||!current.isDirectory()||current.isSymbolicLink())throw Error("Original release target changed");for(const entry of readdirSync(target,{withFileTypes:true}).sort((a,b)=>a.name.localeCompare(b.name))){checkResourceLeaseControl(control);guard.check();const path=join(target,entry.name),facts=lstatSync(path,{bigint:true}),kind=facts.isSymbolicLink()?"symlink":facts.isDirectory()?"directory":facts.isFile()?"file":"other";let bytes=0;if(kind==="directory"&&policy.directories.includes(entry.name)){const own=createHash("sha256"),stack=[path];while(stack.length){const current=stack.pop()!,row=lstatSync(current,{bigint:true});if(++count>policy.maximumEntries||row.dev!==root.dev||row.isSymbolicLink()||!row.isDirectory()&&!row.isFile())throw Error("Bounded original release scratch required");const record=JSON.stringify([current,String(row.dev),String(row.ino),String(row.size),String(row.mtimeNs),String(row.ctimeNs)]);digest.update(record);own.update(record);if(row.isFile()){bytes+=Number(row.size);if(!Number.isSafeInteger(bytes)||bytes>policy.maximumBytes)throw Error("Bounded release scratch bytes required");}else for(const child of readdirSync(current).sort())stack.push(join(current,child));}digests.set(entry.name,own.digest("hex"));}rows.push({name:entry.name,kind,bytes});}return{plan:planInstallScratchV1(rows),stamp:digest.digest("hex"),rows,digests};};
   const first=census(),second=census();if(first.stamp!==second.stamp||JSON.stringify(first.plan)!==JSON.stringify(second.plan))throw Error("Release scratch changed during preview");
   const latest=lstatSync(receipt);if(latest.dev!==receiptFacts.dev||latest.ino!==receiptFacts.ino||latest.size!==receiptFacts.size||latest.mtimeMs!==receiptFacts.mtimeMs||latest.ctimeMs!==receiptFacts.ctimeMs)throw Error("Cargo installation receipt changed during preview");
   guard.check();await storage.recheck();checkResourceLeaseControl(control);const plan=Object.freeze({target:resolve(target),...first.plan,stamp:first.stamp});return await body(plan,census,guard);
  }finally{guard.close();}
 });
}
