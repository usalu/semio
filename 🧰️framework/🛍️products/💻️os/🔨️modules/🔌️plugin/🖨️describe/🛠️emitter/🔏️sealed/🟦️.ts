import {CurrentPhysicalOwnerV1,type CurrentPhysicalFilesV1} from "../../../../../../../🔨️modules/📁️filesystem/🧾️observation/📁️current/🟦️.ts";
import type {FileObservationControlV1} from "../../../../../../../🔨️modules/📁️filesystem/🧾️observation/🟦️.ts";

export type SealedFileV1=Readonly<{path:string;sha256:string}>;

/** 🔏️ Verifies a sealed descriptor compiler against its own recorded digests and names every path with both digests; the live worktree is never consulted because the sealed binary is the product of its recorded inputs. */
export async function assertSealedFilesV1(files:Iterable<SealedFileV1>,digest:(path:string)=>Promise<string|undefined>):Promise<void>{
 const drifted:string[]=[];for(const file of files){const actual=await digest(file.path);if(actual!==file.sha256)drifted.push(file.path+" expected "+file.sha256+" actual "+(actual??"absent"));}
 if(drifted.length)throw Error("Sealed descriptor compiler file changed: "+drifted.join("; "));
}

/** 🔁️ Rechecks the same sealed file custody under a fresh bounded continuation of its original authority. */
export async function recheckSealedFilesContinuedV1(root:string,custody:CurrentPhysicalFilesV1,control:()=>FileObservationControlV1,files:Iterable<SealedFileV1>):Promise<void>{
 const physical=new CurrentPhysicalOwnerV1(root,control(),custody);await assertSealedFilesV1(files,path=>physical.digest(path));await physical.recheck();
}
