import {captureCheckoutSnapshotV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import type {ScriptInvocation} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {selectNativeSourceFileReaderV1,SOURCE_DIGEST_WORKER_V1} from "../../../../📚️library/🏗️build/📥️source/🔬️observation/🟦️.ts";
import {profileMarkV1} from "../../../../📚️library/🏗️build/⏱️profile/🟨️.mjs";
import {verifiedInstalledNativeReleaseV1} from "../../📥️installation/✅️verification/🟨️.mjs";

type PriorRelease=NonNullable<ReturnType<typeof verifiedInstalledNativeReleaseV1>>;

/** 🔏️ Selects only a verified installed release as a source observation worker. */
export function priorRepoReleaseForSourceVerificationV1():PriorRelease|undefined{
 try{return verifiedInstalledNativeReleaseV1(undefined);}catch{return;}
}

/** 📸️ Holds one verified checkout cut before the registered compiler reads its manifest. */
export async function captureFrozenRepoReleaseSourceV1(workspace:string,invocation:ScriptInvocation,control:ResourceLeaseControl,prior:PriorRelease|undefined){
 const start=performance.now();
 const observe=prior?await selectNativeSourceFileReaderV1(prior.executable,invocation,control,workspace,control.signal):undefined;
 const announce=(line:string)=>{checkResourceLeaseControl(control);process.stderr.write(line+"\n");};
 const cut=await captureCheckoutSnapshotV1({workspace,omitGeneratedOutputLinks:true,signal:control.signal,
  ...(observe?{fileObserver:(root:string)=>({maximumFiles:SOURCE_DIGEST_WORKER_V1.maximumFiles,read:(paths:readonly string[],signal:AbortSignal)=>observe(root,paths,signal)})}:{}),
  onProgress:event=>announce(event.text),onEvent:announce,
  onReuseTiming:(phase,milliseconds)=>profileMarkV1("repo.release-source.reuse."+phase,JSON.stringify({elapsedMs:Math.round(milliseconds)}))});
 profileMarkV1("repo.release-source.capture",JSON.stringify({digest:cut.digest,files:cut.files,withoutCopy:cut.reused&&cut.attempts===0,elapsedMs:Math.round(performance.now()-start)}));
 return cut;
}
