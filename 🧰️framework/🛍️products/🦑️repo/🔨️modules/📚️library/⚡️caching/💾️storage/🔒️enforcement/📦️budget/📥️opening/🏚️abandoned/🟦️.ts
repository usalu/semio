import {lstatSync,rmSync} from "node:fs";
import {join} from "node:path";
import {acquireResourceLease,type ResourceLeaseControl} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";

/** 🏚️ What an aborted birth left in the image folder of a partition: whether it existed before this process began the birth, and whether a receipt, a backing and a mounted volume are there. */
export type AbandonedBirthFactsV1=Readonly<{existedBefore:boolean;receipt:boolean;backing:boolean;mounted:boolean}>;
/** 🏚️ Whether the folder of an aborted birth is removed at once: only a folder this process itself brought forth, without receipt and without a mounted volume, so a published image, an image of another process and a live volume are never touched. Pure and language-agnostic. */
export function abandonedBirthVerdictV1(facts:AbandonedBirthFactsV1):"remove"|"keep"{
 return !facts.existedBefore&&!facts.receipt&&!facts.mounted?"remove":"keep";
}
/** 💽️ Whether a failure is the host running out of space while the image was born (the refusal of the creation admission, a disk-full answer or the typed refusal of an image the host cannot hold, also inside an aggregate): only such a birth is the aborted birth of this process, never one that merely lost a race with another opener. Pure and language-agnostic. */
export function hostSpaceBirthFailureV1(error:unknown):boolean{
 if(error instanceof AggregateError)return error.errors.some(hostSpaceBirthFailureV1);
 const row=error as {code?:unknown;key?:unknown}|null;
 return row!==null&&typeof row==="object"&&(row.code==="ENOSPC"||row.code==="EDQUOT"||row.code==="image-does-not-fit-host"||row.key==="nativeBuild.image-host-free-insufficient");
}
const present=(path:string):boolean=>{try{lstatSync(path);return true;}catch{return false;}};
/** 🔭️ Reads the facts of an image folder: a receipt (`image.json`), a backing (`fixed.dmg` or `fixed.dir`) and a volume mounted at `m` (its device differs from its folder's). */
export function observeAbandonedBirthV1(directory:string,existedBefore:boolean):AbandonedBirthFactsV1{
 let mounted=false;try{mounted=lstatSync(join(directory,"m")).dev!==lstatSync(directory).dev;}catch{}
 return Object.freeze({existedBefore,receipt:present(join(directory,"image.json")),backing:present(join(directory,"fixed.dmg"))||present(join(directory,"fixed.dir")),mounted});
}
/** 🧹️ Removes the folder an aborted birth of this process left without receipt, at once instead of at the next collection, so the next opener births the image again from nothing; answers whether it was removed. */
export async function retireAbandonedBirthV1(directory:string,existedBefore:boolean,leaseDirectory:string,signal:AbortSignal,control?:ResourceLeaseControl):Promise<boolean>{
 if(existedBefore)return false;
 let lease;try{lease=await acquireResourceLease({directory:leaseDirectory,resource:"native-fixed-image:"+directory,mode:"exclusive",signal,timeoutMs:0,...control?{control}:{}});}catch{return false;}
 try{if(abandonedBirthVerdictV1(observeAbandonedBirthV1(directory,existedBefore))!=="remove")return false;rmSync(directory,{recursive:true,force:true});return true;}catch{return false;}finally{lease.release();}
}
