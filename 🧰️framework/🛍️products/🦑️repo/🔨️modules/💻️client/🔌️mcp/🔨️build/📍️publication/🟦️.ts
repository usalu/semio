import {requireIssuedResourceControlInvocationV1,type ScriptInvocation} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {readNativeCallerAuthorityV1} from "../../../../📚️library/📦️packages/🟦️typescript/📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts";
import {canonicalMcpBinV1,resolveMcpBin} from "../../../../📚️library/📦️packages/🟦️typescript/🚨️policy/🖥️cli/🟦️.ts";

/** 📍️ Selects the publication for the build mode issued to this repository operation. */
export function nativeRepoPublicationV1(workspace:string,invocation:ScriptInvocation,control:ResourceLeaseControl){
 requireIssuedResourceControlInvocationV1(control,invocation);
 checkResourceLeaseControl(control);
 const authority=readNativeCallerAuthorityV1(invocation.capabilities),mode=authority.original.buildMode;
 if(mode==="release"){
  if(workspace!==authority.originalRoot||workspace!==authority.repositoryRoot)throw Error("Release publication requires the held original checkout");
  return {mode,binary:canonicalMcpBinV1(workspace,mode)};
 }
 return {mode,binary:resolveMcpBin(workspace,mode)};
}
