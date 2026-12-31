import {existsSync,lstatSync,readdirSync,rmdirSync} from "node:fs";
import {join} from "node:path";
import {setTimeout as sleep} from "node:timers/promises";
import {acquireFreshResourceLeaseV1,checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../../../../../../../🔨️modules/🏃️process/🔒️leases/🟦️.ts";
import {nativeStorageMappingResourceV1} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🔒️mapping/🟦️.ts";
import {nativeImageRootV1,nativePlatformExistingImageCustodyPublishedV1} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/🟦️.ts";
import {HOST_COMMITMENT_HOLDERS_V1,hostCommitmentHolderNoticeV1,type HostCommitmentHeldV1,type HostCommitmentLeftoverV1} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️host/🧮️commitment/🚧️refusal.ts";
import {detachDiskImageAsyncV1} from "../../../../../../../../../../../🔨️modules/🏃️process/💿️image-detach/🟦️.ts";
import {compilerImageCustodyRecordedV1} from "../../📍️layout/🏷️custody.ts";
import {quarantineOrphanedCompilerStoreV1} from "./🟦️.ts";
import {decideCompilerLeftoverV1,observeCompilerLeftoverV1,type DeadBirthPortsV1} from "./🪬️adoption.ts";
import {compilerLeftoverHoldersV1} from "./🫳️holders.ts";
import {attachCompilerImageV1,compilerImageGeometryMatchesV1,compilerImageHealthyV1,compilerImageMountedV1,type DeclaredCompilerImageGeometryV1} from "./🩻️image.ts";

/** 🔎️ Whether a lease holds the image resource or the mapping resource of the image directory, tried without waiting and without keeping any. */
export async function compilerImageLeaseHeldV1(leaseDirectory:string,directory:string,control:ResourceLeaseControl):Promise<boolean>{
 const leases:{release:()=>void}[]=[];
 try{
  for(const resource of ["native-fixed-image:"+directory,nativeStorageMappingResourceV1(nativeImageRootV1(directory))]){
   checkResourceLeaseControl(control);
   try{leases.push(await acquireFreshResourceLeaseV1({directory:leaseDirectory,resource,mode:"exclusive",signal:control.signal,control}));}
   catch{control.signal.throwIfAborted();return true;}
  }
  return false;
 }finally{for(const lease of leases)lease.release();}
}

/** 📜️ Whether the custody of the image is published: its durable record, or its idle lease rows while the sweep has not dropped them yet. The sweep drops lease rows only, so the record alone keeps a healthy idle image published. */
export const compilerImageCustodyPublishedV1=(leaseDirectory:string,directory:string):boolean=>compilerImageCustodyRecordedV1(directory)||nativePlatformExistingImageCustodyPublishedV1(leaseDirectory,directory);

/** 🔌️ The real ports of the judgement of a leftover against the declared geometry. */
export const compilerLeftoverPortsV1=(declared:DeclaredCompilerImageGeometryV1):DeadBirthPortsV1=>Object.freeze({
 kind:directory=>{const row=lstatSync(directory,{throwIfNoEntry:false});return row===undefined?"absent":row.isDirectory()&&!row.isSymbolicLink()?"directory":"other";},
 entries:directory=>readdirSync(directory).length,
 mounted:compilerImageMountedV1,
 published:compilerImageCustodyPublishedV1,
 held:compilerImageLeaseHeldV1,
 geometry:directory=>compilerImageGeometryMatchesV1(directory,declared),
 attach:attachCompilerImageV1,
 healthy:compilerImageHealthyV1,
 detach:detachCompilerImageV1,
 remove:rmdirSync,
 quarantine:quarantineOrphanedCompilerStoreV1,
 holders:(leaseDirectory,directory)=>{const census=compilerLeftoverHoldersV1(leaseDirectory,directory);return census.kind==="held"?census.holders:[];},
 pause:(milliseconds,control)=>sleep(milliseconds,undefined,{signal:control.signal}),
 now:Date.now
});

/** ⏏️ Detaches the image mounted at the image root of the directory and tells whether nothing stays mounted there; a busy image is forced only while no process holds a file in it. */
export async function detachCompilerImageV1(directory:string,control:ResourceLeaseControl):Promise<boolean>{
 const request={image:join(directory,"fixed.dmg"),mount:nativeImageRootV1(directory),force:"unheld",check:()=>checkResourceLeaseControl(control)} as const;
 try{await detachDiskImageAsyncV1(request);}catch{control.signal.throwIfAborted();}
 return !compilerImageMountedV1(directory);
}

/** 🏷️ The default proof of a finished compiler image birth: its image receipt and backing exist. */
export const compilerImageCommittedV1=(directory:string):boolean=>existsSync(join(directory,"image.json"))&&existsSync(join(directory,"fixed.dmg"));

/** 🫶 Whether the leftover is a published idle image of the declared geometry that attaches and passes its filesystem check, so the birth adopts it as the existing lane instead of retiring it; an unmounted one stays attached (the adoption mounts it anyway).
 * @see ./🪬️adoption.ts */
export async function compilerLeftoverAdoptableV1(directory:string,leaseDirectory:string,control:ResourceLeaseControl,declared:DeclaredCompilerImageGeometryV1,committed:(directory:string)=>boolean=compilerImageCommittedV1,ports:DeadBirthPortsV1=compilerLeftoverPortsV1(declared)):Promise<boolean>{
 checkResourceLeaseControl(control);
 return decideCompilerLeftoverV1(await observeCompilerLeftoverV1(directory,leaseDirectory,control,committed,ports))==="adopt";
}

/** ⚖️ One judgement of a leftover against the declared geometry, acted on: what became of it, `held` while a live holder, a lane lock or an open file keeps it. */
async function judgeCompilerLeftoverV1(directory:string,leaseDirectory:string,control:ResourceLeaseControl,committed:(directory:string)=>boolean,ports:DeadBirthPortsV1):Promise<HostCommitmentLeftoverV1>{
 const verdict=decideCompilerLeftoverV1(await observeCompilerLeftoverV1(directory,leaseDirectory,control,committed,ports));
 if(verdict==="absent")return "retired";
 if(verdict==="keep")return "kept";
 if(verdict==="empty"){ports.remove(directory);return "retired";}
 if(verdict==="held")return "held";
 if(verdict==="adopt")return ports.mounted(directory)?"mounted":"published";
 if(ports.mounted(directory)&&!await ports.detach(directory,control))return "mounted";
 return await ports.quarantine(directory,control)?"retired":"held";
}

/** 💀️ Retires the directory a dead birth left where a host commitment wants a fresh target, so a killed birth never blocks the next one, by the one decision about a leftover (`decideCompilerLeftoverV1`): an absent one is gone, an empty one is removed, one that is no directory is kept, a published idle committed image of the declared geometry that attaches and passes its filesystem check is kept for its owner to adopt (`mounted` or `published`), and every other populated one (unpublished, unfinished, differently sized, not attachable or corrupt) is detached when mounted and then quarantined and removed through the identity-checked payload removal. One that a live holder, a lane lock or an open file keeps is waited for: the birth names the holders once (the image lease, the mapping lease, the lane locks and every process with a file open, by pid, command and age), judges again every poll and gives up only after the declared wait, answering `held` together with who still held it and how long it waited, so the refusal names the holder instead of failing at once. The caller proves the birth dead by holding the exclusive per-target resource of the host commitment, the same liveness rule as `reapAbandonedHostCommitmentsV1`. Returns what became of it.
 * @see ../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️host/🧮️commitment/♻️abandoned.ts
 * @see ../🧪️tests/leftover-adoption.json
 * @see ../🧪️tests/holder-wait.json */
export async function retireDeadCompilerBirthV1(directory:string,leaseDirectory:string,control:ResourceLeaseControl,declared:DeclaredCompilerImageGeometryV1,committed:(directory:string)=>boolean=compilerImageCommittedV1,ports:DeadBirthPortsV1=compilerLeftoverPortsV1(declared)):Promise<HostCommitmentLeftoverV1|HostCommitmentHeldV1>{
 const now=ports.now??Date.now,began=now();
 let named:ReturnType<NonNullable<DeadBirthPortsV1["holders"]>>|undefined;
 for(;;){
  checkResourceLeaseControl(control);
  const outcome=await judgeCompilerLeftoverV1(directory,leaseDirectory,control,committed,ports);
  if(outcome!=="held"||ports.holders===undefined||ports.pause===undefined)return outcome;
  const waited=now()-began;
  if(named===undefined){named=ports.holders(leaseDirectory,directory);console.error(hostCommitmentHolderNoticeV1(directory,named));}
  if(waited>=HOST_COMMITMENT_HOLDERS_V1.waitMilliseconds)return Object.freeze({verdict:"held" as const,holders:ports.holders(leaseDirectory,directory),waitedMilliseconds:waited});
  await control.publish({resource:"compiler-leftover-holder:"+(named[0]?.pid??"unknown"),mode:"exclusive",elapsedMs:waited});
  await ports.pause(HOST_COMMITMENT_HOLDERS_V1.pollMilliseconds,control);
 }
}
