import {dirname} from "node:path";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../../../../../../🔨️modules/🏃️process/🔒️leases/🟦️.ts";
import type {ScriptInvocation} from "../../../../../../../../../../🔨️modules/🏃️process/🧭️routing/🟦️.ts";
import {withDarwinHostCommitmentV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️host/🧮️commitment/🟦️.ts";
import {probeNativeDirectoryCaseSensitivityV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📁️directory/🟦️.ts";
import {repositoryPartitionBaseDirectoryV1} from "../../../📦️budget/🟦️.ts";
import {sampleRepositoryHostFloorV1} from "../../../📦️budget/🛡️floor/🟦️.ts";
import {repositoryFundedDarwinCompilerPlacementV1,repositoryFundedDarwinCompilerPresentV1,withAdoptedDarwinCompilerChildV1} from "../📍️layout/⚓️active.ts";
import {observeExistingRepositoryCompilerV1} from "../../📥️preflight.ts";
import {requireDarwinRustBirthAuthorityV1} from "./🎟️authority.ts";
import {withFundedDarwinCompilerChildSetupV1} from "./🔗️attach/🟦️.ts";
import {withDarwinCompilerParentSetupV1} from "./🏪️parent.ts";

/** 🗜️ Provisions a funded case-sensitive compiler lane only when the original Darwin partition cannot provide one. */
export async function provisionDarwinCompilerSubstrateV1(invocation:ScriptInvocation,control:ResourceLeaseControl):Promise<void>{
 const workspace=requireDarwinRustBirthAuthorityV1(invocation,control);
 const original=repositoryPartitionBaseDirectoryV1(workspace,"rust");
 checkResourceLeaseControl(control);
 const existing=await observeExistingRepositoryCompilerV1(workspace,invocation,control);
 if(existing==="sensitive")return;
 if(existing===undefined&&probeNativeDirectoryCaseSensitivityV1(dirname(original)))return;
 const placement=repositoryFundedDarwinCompilerPlacementV1(workspace);
 if(repositoryFundedDarwinCompilerPresentV1(placement)){
  if(existing==="fold-safe")throw Error("Existing Darwin compiler is not case-sensitive");
  await withAdoptedDarwinCompilerChildV1(placement,invocation,control,async()=>{});
  return;
 }
 await withDarwinCompilerParentSetupV1(invocation,control,async(parent,actual)=>{
  const floor=sampleRepositoryHostFloorV1(placement.fence);
  if(!floor)throw Error("Darwin compiler host floor could not be measured");
  const {child,childKey,fence,root}=placement;
  await withDarwinHostCommitmentV1({targetAncestor:fence,target:child.directory,bytes:child.maximumPhysicalBytes,minimumFreeBytes:floor.floorBytes,control:actual},(commitment,childControl)=>
   withFundedDarwinCompilerChildSetupV1({parent,invocation,control:childControl,childKey,filesystemBytes:child.filesystemBytes,commitment},async(mounted)=>{
    if(mounted.root!==root)throw Error("Exact funded Darwin compiler root required");
    await mounted.recheck();
   }));
 });
}
