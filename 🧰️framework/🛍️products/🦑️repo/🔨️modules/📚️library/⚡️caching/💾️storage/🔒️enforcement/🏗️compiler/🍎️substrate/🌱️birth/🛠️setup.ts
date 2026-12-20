import {existsSync} from "node:fs";
import {dirname,join} from "node:path";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../../../../../../🔨️modules/🏃️process/🔒️leases/🟦️.ts";
import type {ScriptInvocation} from "../../../../../../../../../../🔨️modules/🏃️process/🧭️routing/🟦️.ts";
import {withDarwinHostCommitmentV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️host/🧮️commitment/🟦️.ts";
import {probeNativeDirectoryCaseSensitivityV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📁️directory/🟦️.ts";
import {repositoryPartitionBaseDirectoryV1} from "../../../📦️budget/🟦️.ts";
import {sampleRepositoryHostFloorV1} from "../../../📦️budget/🛡️floor/🟦️.ts";
import {repositoryCommittedDarwinCompilerLaneV1,repositoryFundedDarwinCompilerPlacementV1,repositoryFundedDarwinCompilerPresentV1,repositoryQuotedDarwinCompilerPlacementV1,reregisterDarwinCompilerLaneCustodyV1,withAdoptedDarwinCompilerChildV1} from "../📍️layout/⚓️active.ts";
import {observeExistingRepositoryCompilerV1} from "../../📥️preflight.ts";
import {darwinRustBirthAuthorizedV1,requireDarwinRustBirthAuthorityV1} from "./🎟️authority.ts";
import {withFundedDarwinCompilerChildSetupV1} from "./🔗️attach/🟦️.ts";
import {retireDeadCompilerBirthV1} from "./♻️retire/💀️birth.ts";
import {DARWIN_RUST_SUBSTRATE_RECEIPT_V1 as receipt} from "./🧾️receipt/🟦️.ts";
import {withDarwinCompilerParentSetupV1} from "./🏪️parent.ts";

/** 🗜️ Provisions a funded case-sensitive compiler lane only when the original Darwin partition cannot provide one. */
export async function provisionDarwinCompilerSubstrateV1(invocation:ScriptInvocation,control:ResourceLeaseControl):Promise<void>{
 const workspace=requireDarwinRustBirthAuthorityV1(invocation,control);
 const original=repositoryPartitionBaseDirectoryV1(workspace,"rust");
 checkResourceLeaseControl(control);
 let lane:ReturnType<typeof repositoryFundedDarwinCompilerPlacementV1>|undefined;
 try{const quoted=repositoryFundedDarwinCompilerPlacementV1(workspace);if(repositoryCommittedDarwinCompilerLaneV1(quoted))lane=quoted;}catch{}
 const verifyCommitted=async(placement:ReturnType<typeof repositoryFundedDarwinCompilerPlacementV1>)=>{
  if(!repositoryCommittedDarwinCompilerLaneV1(placement))throw Error("Committed Darwin compiler lane required after setup");
  await reregisterDarwinCompilerLaneCustodyV1(placement,control);
  await withAdoptedDarwinCompilerChildV1(placement,invocation,control,async()=>{});
 };
 if(lane){await verifyCommitted(lane);return;}
 const existing=await observeExistingRepositoryCompilerV1(workspace,invocation,control);
 if(existing==="sensitive")return;
 if(existing===undefined&&probeNativeDirectoryCaseSensitivityV1(dirname(original)))return;
 const placement=repositoryFundedDarwinCompilerPlacementV1(workspace);
 await withDarwinCompilerParentSetupV1(invocation,control,async(parent,actual)=>{
  const floor=sampleRepositoryHostFloorV1(placement.fence);
  if(!floor)throw Error("Darwin compiler host floor could not be measured");
  const {child,childKey,fence,root}=placement;
  await withDarwinHostCommitmentV1({targetAncestor:fence,target:child.directory,bytes:child.maximumPhysicalBytes,minimumFreeBytes:floor.floorBytes,control:actual,leftover:target=>retireDeadCompilerBirthV1(target,child.leaseDirectory,actual,child,directory=>existsSync(join(directory,receipt.receipt)))},(commitment,childControl)=>
   withFundedDarwinCompilerChildSetupV1({parent,invocation,control:childControl,childKey,filesystemBytes:child.filesystemBytes,commitment},async(mounted,reservation)=>{
    if(mounted.root!==root)throw Error("Exact funded Darwin compiler root required");
    await reservation.recheck();
    if(reservation.allocation.phase==="reserved")await reservation.commit();
    await mounted.recheck();
   }));
 });
 await verifyCommitted(placement);
}

/** 🌅️ Births the funded case-sensitive compiler lane for the command that demands it, so the stage needing the lane never waits for `tools setup all`; a command without birth authority, a born and committed lane (an interrupted birth directory is no lane and is retired by the birth) or a host that is no Darwin leaves everything to the ordinary case check. @see ../../../🔠️case.ts */
export async function ensureDarwinCompilerLaneV1(invocation:ScriptInvocation,control:ResourceLeaseControl):Promise<void>{
 if(process.platform!=="darwin"||!darwinRustBirthAuthorizedV1(invocation,control))return;
 const quoted=repositoryQuotedDarwinCompilerPlacementV1(requireDarwinRustBirthAuthorityV1(invocation,control));
 if(!quoted||repositoryCommittedDarwinCompilerLaneV1(quoted)&&repositoryFundedDarwinCompilerPresentV1(quoted))return;
 await provisionDarwinCompilerSubstrateV1(invocation,control);
}
