import {existsSync} from "node:fs";
import {nativeStorageBackendOfDirectoryV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🔌️backends/📋️contract/🟦️.ts";
import {DARWIN_RUST_COMPILER_SUBSTRATE_V1} from "../🟦️.ts";
import {dirname,join} from "node:path";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../../../../../../🔨️modules/🏃️process/🔒️leases/🟦️.ts";
import type {ScriptInvocation} from "../../../../../../../../../../🔨️modules/🏃️process/🧭️routing/🟦️.ts";
import {withDarwinHostCommitmentV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️host/🧮️commitment/🟦️.ts";
import {probeNativeDirectoryCaseSensitivityV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📁️directory/🟦️.ts";
import {repositoryPartitionBaseDirectoryV1} from "../../../📦️budget/🟦️.ts";
import {sampleRepositoryHostFloorV1} from "../../../📦️budget/🛡️floor/🟦️.ts";
import {repositoryCommittedDarwinCompilerLaneV1,repositoryFundedDarwinCompilerPlacementV1,repositoryFundedDarwinCompilerPresentV1,repositoryQuotedDarwinCompilerPlacementV1,repositorySizedDarwinCompilerChildGeometryV1,reregisterDarwinCompilerLaneCustodyV1,withAdoptedDarwinCompilerChildV1} from "../📍️layout/⚓️active.ts";
import {observeExistingRepositoryCompilerV1} from "../../📥️preflight.ts";
import {darwinRustBirthAuthorizedV1,requireDarwinRustBirthAuthorityV1} from "./🎟️authority.ts";
import {withFundedDarwinCompilerChildSetupV1} from "./🔗️attach/🟦️.ts";
import type {RepositoryCacheStoreV1} from "../../../📦️budget/📥️opening/🏪️store/🟦️.ts";
import {retireDeadCompilerBirthV1} from "./♻️retire/💀️birth.ts";
import {makeRoomForDarwinCompilerChildV1} from "./♻️retire/⚓️funded.ts";
import {compilerChildRebirthModeV1,decideCompilerChildRebirthV1,rebirthCompilerChildV1,type CompilerChildRebirthModeV1,type CompilerChildRebirthOutcomeV1} from "./♻️retire/🔄️rebirth/🟦️.ts";
import {createDarwinCompilerChildRebirthPortsV1} from "./♻️retire/🔄️rebirth/⚙️ports.ts";
import {DARWIN_RUST_SUBSTRATE_RECEIPT_V1 as receipt} from "./🧾️receipt/🟦️.ts";
import {withDarwinCompilerParentSetupV1} from "./🏪️parent.ts";

/** 🔠️ Determines whether the original backend can serve the compiler without a funded lane. */
export function originalCompilerCanServeV1(backend:string,mode:"sensitive"|"fold-safe"|undefined,parentSensitive:boolean):boolean{
 if(backend===DARWIN_RUST_COMPILER_SUBSTRATE_V1.mountedBackend)return mode==="sensitive";
 return backend===DARWIN_RUST_COMPILER_SUBSTRATE_V1.directoryBackend&&(mode==="sensitive"||mode===undefined&&parentSensitive);
}

/** 🪙️ Funds, births and mounts the compiler child of `placement` inside the parent setup scope, after making room for it in the parent journal. */
export async function fundDarwinCompilerChildV1(workspace:string,invocation:ScriptInvocation,placement:ReturnType<typeof repositoryFundedDarwinCompilerPlacementV1>,parent:RepositoryCacheStoreV1,actual:ResourceLeaseControl):Promise<void>{
 const floor=sampleRepositoryHostFloorV1(placement.fence);
 if(!floor)throw Error("Darwin compiler host floor could not be measured");
 await makeRoomForDarwinCompilerChildV1(workspace,parent,placement,actual);
 const {child,childKey,fence,root}=placement;
 const started=performance.now();
 await actual.publish({resource:"compiler-child:acquiring-commitment",mode:"exclusive",elapsedMs:0});
 await withDarwinHostCommitmentV1({targetAncestor:fence,target:child.directory,bytes:child.maximumPhysicalBytes,minimumFreeBytes:floor.floorBytes,control:actual,leftover:target=>retireDeadCompilerBirthV1(target,child.leaseDirectory,actual,child,directory=>existsSync(join(directory,receipt.receipt)))},async(commitment,childControl)=>{
  await childControl.publish({resource:"compiler-child:opening",mode:"exclusive",elapsedMs:performance.now()-started});
  return withFundedDarwinCompilerChildSetupV1({parent,invocation,control:childControl,childKey,filesystemBytes:child.filesystemBytes,commitment},async(mounted,reservation)=>{
   await childControl.publish({resource:"compiler-child:mounted",mode:"exclusive",elapsedMs:performance.now()-started});
   if(mounted.root!==root)throw Error("Exact funded Darwin compiler root required");
   await reservation.recheck();
   if(reservation.allocation.phase==="reserved")await reservation.commit();
   await mounted.recheck();
  });
 });
}

/** 🪺️ Provisions a funded case-sensitive compiler lane only when the original Darwin partition cannot provide one. */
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
 const backend=nativeStorageBackendOfDirectoryV1(original,{platform:process.platform}).id;
 if(originalCompilerCanServeV1(backend,existing,backend===DARWIN_RUST_COMPILER_SUBSTRATE_V1.directoryBackend&&existing===undefined&&probeNativeDirectoryCaseSensitivityV1(dirname(original))))return;
 const placement=repositoryFundedDarwinCompilerPlacementV1(workspace);
 await withDarwinCompilerParentSetupV1(invocation,control,(parent,actual)=>fundDarwinCompilerChildV1(workspace,invocation,placement,parent,actual));
 await verifyCommitted(placement);
}

/** 🔄️ Retires the funded compiler child once and births it again at the size the policy quotes now, when it was born smaller (an image cannot grow in place and every commitment of it is pinned to its size): `waiting` queues behind the running compilers for the declared bound and names who holds the child, `opportunistic` acts only when the child is idle this moment; neither stops a holder, new commands wait in the queue meanwhile, and a child that stays held is kept as it is. A reborn child is adopted again through the ordinary provisioning. Without an explicit mode nothing is retired. Answers what became of the child.
 * @see ./♻️retire/🔄️rebirth/🟦️.ts */
export async function rebirthUndersizedDarwinCompilerChildV1(invocation:ScriptInvocation,control:ResourceLeaseControl,mode:CompilerChildRebirthModeV1|undefined=compilerChildRebirthModeV1(process.env)):Promise<CompilerChildRebirthOutcomeV1>{
 if(mode===undefined)return {verdict:"fit"};
 if(process.platform!=="darwin"||!darwinRustBirthAuthorizedV1(invocation,control))return {verdict:"absent"};
 const workspace=requireDarwinRustBirthAuthorityV1(invocation,control);
 let placement:ReturnType<typeof repositoryFundedDarwinCompilerPlacementV1>;
 try{placement=repositoryFundedDarwinCompilerPlacementV1(workspace);}catch{return {verdict:"absent"};}
 const verdict=decideCompilerChildRebirthV1({committed:repositoryCommittedDarwinCompilerLaneV1(placement),pinnedFilesystemBytes:placement.child.filesystemBytes,quotedFilesystemBytes:repositorySizedDarwinCompilerChildGeometryV1(workspace)?.filesystemBytes});
 if(verdict!=="rebirth")return {verdict};
 const outcome=await withDarwinCompilerParentSetupV1(invocation,control,(parent,actual)=>rebirthCompilerChildV1(createDarwinCompilerChildRebirthPortsV1({workspace,parent,control:actual,placement,fund:fresh=>fundDarwinCompilerChildV1(workspace,invocation,fresh,parent,actual)}),actual,mode));
 if(outcome.verdict==="reborn")await provisionDarwinCompilerSubstrateV1(invocation,control);
 return outcome;
}

/** 🌅️ Births the funded case-sensitive compiler lane for the command that demands it, so the stage needing the lane never waits for `tools setup all`; a command without birth authority, a born and committed lane (an interrupted birth directory is no lane and is retired by the birth) or a host that is no Darwin leaves everything to the ordinary case check. @see ../../../🔠️case.ts */
export async function ensureDarwinCompilerLaneV1(invocation:ScriptInvocation,control:ResourceLeaseControl):Promise<void>{
 if(process.platform!=="darwin"||!darwinRustBirthAuthorizedV1(invocation,control))return;
 const quoted=repositoryQuotedDarwinCompilerPlacementV1(requireDarwinRustBirthAuthorityV1(invocation,control));
 if(!quoted)return;
 if(repositoryCommittedDarwinCompilerLaneV1(quoted)&&repositoryFundedDarwinCompilerPresentV1(quoted)){await rebirthUndersizedDarwinCompilerChildV1(invocation,control);return;}
 await provisionDarwinCompilerSubstrateV1(invocation,control);
}
