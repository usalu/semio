import{GRAPH_FARM_WORKER_ROLE_V1,runCapturedGraphFarmWorkerV1}from"../../🕸️graph/📥️inference/📦️project-nodes/🏊️project-farm/🪆️captured/🟨️.mjs";
import{runCapturedCommandKernelV1,type CapturedBuildCommandProofV1}from"./🪪️original/🟦️.ts";
import{SLICE_WORKER_ROLE_V1,runCapturedSliceWorkerV1}from"../../🏡️resident/🏗️composition/🌐️host/👷️slice-pool/🪆️captured/🟨️.mjs";
import{WALK_FARM_CHILD_ROLE_V1,runCapturedWalkFarmChildV1}from"../../🕸️graph/🧮️derived-nodes/🧩️closure-kinds/🏭️walk-farm/🪆️captured/🟨️.mjs";
export type{CapturedBuildCommandProofV1}from"./🪪️original/🟦️.ts";

/** 🎭️ Names the auxiliary role a captured process serves: exactly one argument that is a worker role entry, else none and the process runs the verb kernel. @see ./🧪️tests/🟦️.ts */
export function capturedAuxiliaryRoleV1(args:readonly string[]):"graph-farm-worker"|"slice-worker"|"walk-farm-child"|undefined{
 return args.length!==1?undefined:args[0]===GRAPH_FARM_WORKER_ROLE_V1?"graph-farm-worker":args[0]===SLICE_WORKER_ROLE_V1?"slice-worker":args[0]===WALK_FARM_CHILD_ROLE_V1?"walk-farm-child":undefined;
}

/** 🧰️ Runs the authenticated verb kernel or serves its graph farm worker, slice worker or walk farm child role. */
export function runCapturedRepositoryKernelV1(args:readonly string[],proof:CapturedBuildCommandProofV1,identity:unknown,loader:unknown,body:Parameters<typeof runCapturedCommandKernelV1>[4]):Promise<void>{
 const role=capturedAuxiliaryRoleV1(args);
 return runCapturedCommandKernelV1(args,proof,identity,loader,body,role==="graph-farm-worker"?runCapturedGraphFarmWorkerV1:role==="slice-worker"?runCapturedSliceWorkerV1:role==="walk-farm-child"?()=>runCapturedWalkFarmChildV1():undefined);
}
