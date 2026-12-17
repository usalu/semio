import {runCapturedRepositoryKernelV1,type CapturedBuildCommandProofV1} from "../../../../../⌨️command/📥️entry/🟦️.ts";
import {answerKernelCheckV1} from "../../../../../⌨️command/📥️entry/✅️check/🟦️.ts";
import {publishProcessMatrixReadinessV1} from "./🏠️local.ts";
import {withRequestedIssuedResourceControlV1} from "@semio-tech/process/routing";
import schema from "./🔣️.json" with {type:"json"};

/** 🩺️ Publishes only through the authenticated captured command and its issued native Original. */
export async function runCapturedBuildSourceV1(args:readonly string[],proof:CapturedBuildCommandProofV1):Promise<void>{
 if(answerKernelCheckV1(args,proof))return;
 await runCapturedRepositoryKernelV1(args,proof,import.meta.semioCapturedImplementationIdentity,import.meta.semioCapturedLoaderIdentity,async(root,selection,original,control)=>{
  if(selection.length!==2||selection[0]!=="dev"||selection[1]!=="process-matrix")throw Error("Exact Process readiness command required");
  await withRequestedIssuedResourceControlV1(control,schema.policy.maximumMilliseconds,phase=>publishProcessMatrixReadinessV1(root,original,phase,process.env));
 });
}
