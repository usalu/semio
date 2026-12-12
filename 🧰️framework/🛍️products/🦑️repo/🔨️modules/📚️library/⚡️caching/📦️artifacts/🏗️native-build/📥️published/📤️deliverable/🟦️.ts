import {copyFileSync,existsSync,mkdirSync,renameSync,rmSync} from "node:fs";
import {join} from "node:path";
import type {ScriptInvocation} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import type {ResourceLeaseControl} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {readNativeCallerAuthorityV1} from "../../../📋️native-orchestration/📥️invocation/🟦️.ts";
import {withRepositoryPublishedCargoExecutableV1} from "../🟦️.ts";

/** 📤️ Replaces `destination` with exactly the `names` found in the published compiler `directory`, staged beside it and swapped in whole, so a reader of the workspace deliverable never sees a partial one. */
export function copyPublishedCargoDeliverableV1(directory:string,destination:string,names:readonly string[]):void{
 for(const name of names)if(!existsSync(join(directory,name)))throw Error(`Published Cargo deliverable lacks ${name}: ${directory}`);
 const staging=`${destination}.staging-${process.pid}`;
 rmSync(staging,{recursive:true,force:true});mkdirSync(staging,{recursive:true});
 try{for(const name of names)copyFileSync(join(directory,name),join(staging,name));rmSync(destination,{recursive:true,force:true});renameSync(staging,destination);}
 finally{rmSync(staging,{recursive:true,force:true});}
}

/** 🏗️ Copies the held published executable and its sibling `names` into the workspace Nx deliverable `destination`; the compiler plan itself publishes only inside native storage, which the workspace is not.
 * @see ../🟦️.ts */
export function stagePublishedCargoDeliverableV1(manifest:string,executable:string,siblings:readonly string[],workspace:string,invocation:ScriptInvocation,control:ResourceLeaseControl,destination:string):Promise<void>{
 return withRepositoryPublishedCargoExecutableV1(manifest,executable,workspace,readNativeCallerAuthorityV1(invocation.capabilities).original.buildMode,invocation,control,async artifact=>copyPublishedCargoDeliverableV1(join(artifact.path,".."),destination,[executable,...siblings]));
}
