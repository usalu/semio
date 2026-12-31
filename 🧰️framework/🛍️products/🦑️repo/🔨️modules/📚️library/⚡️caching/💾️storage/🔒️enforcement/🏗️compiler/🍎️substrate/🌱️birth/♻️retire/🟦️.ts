import {lstatSync,readdirSync,renameSync,rmdirSync} from "node:fs";
import {basename,dirname,join} from "node:path";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../../../../../../../🔨️modules/🏃️process/🔒️leases/🟦️.ts";
import type {ScriptInvocation} from "../../../../../../../../../../../🔨️modules/🏃️process/🧭️routing/🟦️.ts";
import {nativeDirectoryCaseModeV1} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📁️directory/🟦️.ts";
import {disposeNativeRecomputablePayloadV1,nativeRecomputableRetirementPayloadBoundV1,nativeRecomputableRetirementPendingV1} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🧹️whole/🟦️.ts";
import {repositoryPartitionBaseDirectoryV1} from "../../../../📦️budget/🟦️.ts";
import {resetInactiveRepositoryCacheNamespaceV1} from "../../../../📦️budget/📥️opening/♻️reset/🟦️.ts";
import {repositoryFundedDarwinCompilerPlacementV1,repositoryFundedDarwinCompilerPresentV1} from "../../📍️layout/⚓️active.ts";
import {compilerStoreInUseV1} from "./🔒️usage.ts";
import {compilerChildContentKindV1} from "./🔄️rebirth/🟦️.ts";

/** 🧾️ The case mode a published original compiler partition declares, `retiring` while a durable terminal record of its retirement is still to be completed (the partition was quarantined and every open of it refuses until the continuation finishes), `orphaned` when it holds entries but no anchor of any backend and no record (a native build wrote into the bare directory), or `absent` otherwise (a mounted image keeps no directory anchor, so only a case-folding directory partition is retired through the reset). */
export type OriginalCompilerCaseV1="fold-safe"|"sensitive"|"absent"|"retiring"|"orphaned";

/** 🔎️ Reads the case mode of the original compiler partition from its published anchor alone, without opening, leasing or following it. */
export function observeOriginalCompilerCaseV1(directory:string,read:(directory:string)=>"sensitive"|"fold-safe"=nativeDirectoryCaseModeV1,pending:(directory:string)=>boolean=nativeRecomputableRetirementPendingV1,orphan:(directory:string)=>boolean=anchorlessStoreV1):OriginalCompilerCaseV1{
 if(pending(directory))return"retiring";
 try{return read(directory);}catch(error){if((error as NodeJS.ErrnoException)?.code==="ENOENT")return orphan(directory)?"orphaned":"absent";throw error;}
}

/** 🕳️ Whether the directory holds entries while none of the anchors or receipts of a partition exists, so no owner can open, reset or account it. */
export function anchorlessStoreV1(directory:string):boolean{
 if(lstatSync(directory,{throwIfNoEntry:false})?.isDirectory()!==true)return false;
 const names=readdirSync(directory);
 return names.length>0&&!names.some(name=>name==="fixed.dir"||name==="fixed.dmg"||name==="image.json"||name==="storage-events.jsonl");
}

/** ⚖️ Decides the fate of the original compiler partition: a case-folding one is retired only once a case-sensitive mounted lane replaces it, so the host never has less than one usable compiler; one without an anchor is the plain store `repo cargo` builds in and stays, in use at this moment or not. */
export function selectOriginalCompilerRetirementV1(original:OriginalCompilerCaseV1,lane:boolean):"retire"|"keep"{return original==="retiring"||original==="fold-safe"&&lane?"retire":"keep";}

/** 🧾️ The names the plain store of `repo cargo` holds at its top beside those of the compiler child: its records of builds, times and profiles. */
const PLAIN_STORE_RECORDS_V1:readonly string[]=Object.freeze(["build-telemetry","timing","profile-guard.json"]);
/** 🔎️ The names in a compiler store set aside that no rule declares rebuildable: everything beside its `m` folder, and below `m` every name that is neither content of the compiler child nor a record of the plain store. An empty answer is the condition for its removal.
 * @see ./🔄️rebirth/🟦️.ts */
export function undeclaredSetAsideNamesV1(directory:string,list:(directory:string)=>readonly string[]=path=>readdirSync(path)):readonly string[]{
 const top=list(directory);
 return[...top.filter(name=>name!=="m"),...top.includes("m")?list(join(directory,"m")).filter(name=>!PLAIN_STORE_RECORDS_V1.includes(name)&&compilerChildContentKindV1(name)==="unknown").map(name=>"m/"+name):[]].sort();
}

/** ♻️ Retires the case-folding original compiler partition (a recomputable cache) through the whole-cache reset owner after its case-sensitive mounted lane exists; a busy or uncertain partition is kept and reported as not retired.
 * @see ../../../../📦️budget/📥️opening/♻️reset/🟦️.ts */
export async function retireFoldSafeOriginalCompilerV1(workspace:string,invocation:ScriptInvocation,control:ResourceLeaseControl,ports:Readonly<{observe:(directory:string)=>OriginalCompilerCaseV1;lane:(workspace:string)=>boolean;retire:(invocation:ScriptInvocation,control:ResourceLeaseControl)=>Promise<boolean>}>=Object.freeze({observe:observeOriginalCompilerCaseV1,lane:(root:string)=>repositoryFundedDarwinCompilerPresentV1(repositoryFundedDarwinCompilerPlacementV1(root)),retire:async(actual:ScriptInvocation,phase:ResourceLeaseControl)=>(await resetInactiveRepositoryCacheNamespaceV1(actual,phase,"rust")).retiredImages===1})):Promise<boolean>{
 checkResourceLeaseControl(control);
 if(selectOriginalCompilerRetirementV1(ports.observe(repositoryPartitionBaseDirectoryV1(workspace,"rust")),ports.lane(workspace))!=="retire")return false;
 let retired=false;
 try{retired=await ports.retire(invocation,control);}catch(error){checkResourceLeaseControl(control);console.error("The case-folding compiler partition is kept, its retirement failed: "+(error instanceof Error?error.message:String(error))+" / Die schreibungsfaltende Compiler-Partition bleibt erhalten, ihre Ausmusterung ist fehlgeschlagen.");}
 checkResourceLeaseControl(control);return retired;
}

type QuarantinePortsV1=Readonly<{inUse:(directory:string)=>boolean;rename:(from:string,to:string)=>void;dispose:(root:string,capsule:string,control:ResourceLeaseControl)=>Promise<number>;remove:(directory:string)=>void;exists:(directory:string)=>boolean}>;
const realPortsV1:QuarantinePortsV1=Object.freeze({inUse:(path:string)=>compilerStoreInUseV1(path),rename:renameSync,dispose:(root:string,capsule:string,phase:ResourceLeaseControl)=>disposeNativeRecomputablePayloadV1(root,capsule,nativeRecomputableRetirementPayloadBoundV1(2**40),phase),remove:rmdirSync,exists:(path:string)=>lstatSync(path,{throwIfNoEntry:false})!==undefined});

/** 🧽️ Removes a compiler store that already left its partition path (the `.orphaned` quarantine or a `-stranded-<ms>` quarantine of a failed birth, which that birth never deletes) through the bounded, identity-checked payload removal, hard links included, and only while nothing uses it. Returns whether it is gone.
 * @see ../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️whole/🟦️.ts */
export async function removeQuarantinedCompilerStoreV1(quarantine:string,control:ResourceLeaseControl,ports:QuarantinePortsV1=realPortsV1):Promise<boolean>{
 checkResourceLeaseControl(control);
 if(!ports.exists(quarantine))return true;
 if(ports.inUse(quarantine))return false;
 await ports.dispose(quarantine,quarantine,control);
 ports.remove(quarantine);
 return true;
}

/** 🚧️ Moves an anchor-less compiler store out of the way of the lane and removes it, but never while a process uses it: a store with a live lane lock or an open file is left untouched (renaming it would break the writer) and the next setup tries again. An interrupted removal resumes from the `.orphaned` sibling. Returns whether nothing of the store is left. */
export async function quarantineOrphanedCompilerStoreV1(directory:string,control:ResourceLeaseControl,ports:QuarantinePortsV1=realPortsV1):Promise<boolean>{
 checkResourceLeaseControl(control);
 const quarantine=directory+".orphaned";
 if(!ports.exists(quarantine)){
  if(!ports.exists(directory))return true;
  if(ports.inUse(directory))return false;
  ports.rename(directory,quarantine);
  if(ports.inUse(quarantine)){if(!ports.exists(directory))ports.rename(quarantine,directory);return false;}
 }
 return removeQuarantinedCompilerStoreV1(quarantine,control,ports);
}

/** 🧹️ Removes what earlier setups and failed births left beside the original compiler partition, once the case-sensitive lane exists: the `.orphaned` store when it holds only names declared rebuildable, and every `-stranded-<ms>` quarantine. The partition itself is never moved. A store in use, one with an undeclared name or a failing removal is kept, reported bilingually and never fails the setup, a cancellation propagates. Returns whether nothing is left.
 * @see ./🧪️tests/🟦️.test.ts */
export async function retireOrphanedOriginalCompilerV1(workspace:string,control:ResourceLeaseControl,ports:Readonly<{lane:(workspace:string)=>boolean;setAside:(directory:string)=>string|undefined;undeclared:(quarantine:string)=>readonly string[];stranded:(directory:string)=>readonly string[];remove:(quarantine:string,control:ResourceLeaseControl)=>Promise<boolean>}>=Object.freeze({lane:(root:string)=>repositoryFundedDarwinCompilerPresentV1(repositoryFundedDarwinCompilerPlacementV1(root)),setAside:(directory:string)=>lstatSync(directory+".orphaned",{throwIfNoEntry:false})?.isDirectory()===true?directory+".orphaned":undefined,undeclared:(quarantine:string)=>undeclaredSetAsideNamesV1(quarantine),stranded:strandedCompilerStoresV1,remove:(path:string,phase:ResourceLeaseControl)=>removeQuarantinedCompilerStoreV1(path,phase)})):Promise<boolean>{
 checkResourceLeaseControl(control);
 const directory=repositoryPartitionBaseDirectoryV1(workspace,"rust");
 if(!ports.lane(workspace))return false;
 const aside=ports.setAside(directory),paths=[...aside===undefined?[]:[aside],...ports.stranded(directory)];
 let left=false;
 for(const path of paths){
  let removed=false;
  try{
   const names=path===aside?ports.undeclared(path):[];
   if(names.length>0){left=true;console.error(`A compiler store set aside is kept, it holds undeclared names: ${path}: ${names.slice(0,8).join(", ")} / Ein beiseitegelegter Compiler-Speicher bleibt erhalten, er enthält nicht deklarierte Namen.`);continue;}
   removed=await ports.remove(path,control);
  }catch(error){checkResourceLeaseControl(control);console.error("A compiler store set aside is kept, its removal failed: "+(error instanceof Error?error.message:String(error))+" / Ein beiseitegelegter Compiler-Speicher bleibt erhalten, sein Entfernen ist fehlgeschlagen.");}
  checkResourceLeaseControl(control);
  if(!removed){left=true;console.error("A compiler store set aside is in use or kept; the next setup looks again / Ein beiseitegelegter Compiler-Speicher ist in Benutzung oder bleibt erhalten; das nächste Setup sieht wieder nach.");}
 }
 return paths.length>0&&!left;
}

/** 🏚️ The `<partition>-stranded-<ms>` quarantines that failed births of the original compiler partition left beside it. */
export function strandedCompilerStoresV1(directory:string,list:(directory:string)=>readonly string[]=path=>readdirSync(path)):readonly string[]{
 const parent=dirname(directory),prefix=basename(directory)+"-stranded-";
 return list(parent).filter(name=>name.startsWith(prefix)&&/^[0-9]+$/u.test(name.slice(prefix.length))).map(name=>join(parent,name));
}
