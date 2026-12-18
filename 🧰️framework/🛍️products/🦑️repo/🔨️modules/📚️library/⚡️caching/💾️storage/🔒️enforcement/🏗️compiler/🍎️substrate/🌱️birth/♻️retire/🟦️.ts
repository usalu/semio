import {checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../../../../../../../🔨️modules/🏃️process/🔒️leases/🟦️.ts";
import type {ScriptInvocation} from "../../../../../../../../../../../🔨️modules/🏃️process/🧭️routing/🟦️.ts";
import {nativeDirectoryCaseModeV1} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📁️directory/🟦️.ts";
import {nativeRecomputableRetirementPendingV1} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🧹️whole/🟦️.ts";
import {repositoryPartitionBaseDirectoryV1} from "../../../../📦️budget/🟦️.ts";
import {resetInactiveRepositoryCacheNamespaceV1} from "../../../../📦️budget/📥️opening/♻️reset/🟦️.ts";
import {repositoryFundedDarwinCompilerPlacementV1,repositoryFundedDarwinCompilerPresentV1} from "../../📍️layout/⚓️active.ts";

/** 🧾️ The case mode a published original compiler partition declares, `retiring` while a durable terminal record of its retirement is still to be completed (the partition was quarantined and every open of it refuses until the continuation finishes), or `absent` when it has no directory anchor (a mounted image keeps none, so only a case-folding directory partition can be retired here). */
export type OriginalCompilerCaseV1="fold-safe"|"sensitive"|"absent"|"retiring";

/** 🔎️ Reads the case mode of the original compiler partition from its published anchor alone, without opening, leasing or following it. */
export function observeOriginalCompilerCaseV1(directory:string,read:(directory:string)=>"sensitive"|"fold-safe"=nativeDirectoryCaseModeV1,pending:(directory:string)=>boolean=nativeRecomputableRetirementPendingV1):OriginalCompilerCaseV1{
 if(pending(directory))return"retiring";
 try{return read(directory);}catch(error){if((error as NodeJS.ErrnoException)?.code==="ENOENT")return"absent";throw error;}
}

/** ⚖️ Decides the fate of the original compiler partition: a case-folding one is retired only once a case-sensitive mounted lane replaces it, so the host never has less than one usable compiler. */
export function selectOriginalCompilerRetirementV1(original:OriginalCompilerCaseV1,lane:boolean):"retire"|"keep"{return original==="retiring"||original==="fold-safe"&&lane?"retire":"keep";}

/** ♻️ Retires the case-folding original compiler partition (a recomputable cache) through the whole-cache reset owner after its case-sensitive mounted lane exists; a busy or uncertain partition is kept and reported as not retired.
 * @see ../../../../📦️budget/📥️opening/♻️reset/🟦️.ts */
export async function retireFoldSafeOriginalCompilerV1(workspace:string,invocation:ScriptInvocation,control:ResourceLeaseControl,ports:Readonly<{observe:(directory:string)=>OriginalCompilerCaseV1;lane:(workspace:string)=>boolean;retire:(invocation:ScriptInvocation,control:ResourceLeaseControl)=>Promise<boolean>}>=Object.freeze({observe:observeOriginalCompilerCaseV1,lane:(root:string)=>repositoryFundedDarwinCompilerPresentV1(repositoryFundedDarwinCompilerPlacementV1(root)),retire:async(actual:ScriptInvocation,phase:ResourceLeaseControl)=>(await resetInactiveRepositoryCacheNamespaceV1(actual,phase,"rust")).retiredImages===1})):Promise<boolean>{
 checkResourceLeaseControl(control);
 if(selectOriginalCompilerRetirementV1(ports.observe(repositoryPartitionBaseDirectoryV1(workspace,"rust")),ports.lane(workspace))==="keep")return false;
 let retired=false;
 try{retired=await ports.retire(invocation,control);}catch(error){checkResourceLeaseControl(control);console.error("The case-folding compiler partition is kept, its retirement failed: "+(error instanceof Error?error.message:String(error))+" / Die schreibungsfaltende Compiler-Partition bleibt erhalten, ihre Ausmusterung ist fehlgeschlagen.");}
 checkResourceLeaseControl(control);return retired;
}
