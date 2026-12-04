import{GRAPH_FARM_WORKER_ROLE_V1,runCapturedGraphFarmWorkerV1}from"../../🕸️graph/📥️inference/📦️project-nodes/🏊️project-farm/🪆️captured/🟨️.mjs";
import{runCapturedCommandKernelV1,type CapturedBuildCommandProofV1}from"./🪪️original/🟦️.ts";
export type{CapturedBuildCommandProofV1}from"./🪪️original/🟦️.ts";

/** 🧰️ Runs the authenticated verb kernel or serves its graph farm worker role. */
export function runCapturedRepositoryKernelV1(args:readonly string[],proof:CapturedBuildCommandProofV1,identity:unknown,loader:unknown,body:Parameters<typeof runCapturedCommandKernelV1>[4]):Promise<void>{
 return runCapturedCommandKernelV1(args,proof,identity,loader,body,args.length===1&&args[0]===GRAPH_FARM_WORKER_ROLE_V1?runCapturedGraphFarmWorkerV1:undefined);
}
