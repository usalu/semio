import {javascriptDependencyAdmissionRefusalV1,growJavascriptDependencyImageV1} from "../🟦️.ts";
import {withJavascriptDependencyStorageV1,type JavascriptDependencyBuildWaitV1} from "../../💾️storage/🟦️.ts";
import type {RepositoryCacheStoreV1} from "../../../../💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🟦️.ts";
import type {ResourceLeaseControl} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import type {ScriptInvocation} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";

/** 🌿️ Runs `withJavascriptDependencyStorageV1` and, when the full image refused the build after every unpinned generation was released (an overflow of its own body; an overflow of the opening is cured by the opening itself), grows the image by a bounded step and runs the build once more; any other failure, a refusal that cannot be cured and a second refusal are the original error. `body` must be safe to run again.
 * @see ../../🚦️concurrent/🧪️tests/growth.test.ts */
export async function withGrowableJavascriptDependencyStorageV1<T>(workspace:string,invocation:ScriptInvocation,phaseControl:ResourceLeaseControl,body:(store:RepositoryCacheStoreV1,control:ResourceLeaseControl)=>Promise<T>,wait:JavascriptDependencyBuildWaitV1={}):Promise<T|undefined>{
 try{return await withJavascriptDependencyStorageV1(workspace,invocation,phaseControl,body,wait);}
 catch(error){
  const refusal=javascriptDependencyAdmissionRefusalV1(error);
  if(refusal===undefined||!await growJavascriptDependencyImageV1(workspace,invocation,phaseControl,refusal,wait.language))throw error;
  return withJavascriptDependencyStorageV1(workspace,invocation,phaseControl,body,wait);
 }
}
