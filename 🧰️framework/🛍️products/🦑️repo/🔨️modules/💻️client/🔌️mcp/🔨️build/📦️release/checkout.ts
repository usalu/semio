import {captureCheckoutSnapshotV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import {randomBytes} from "node:crypto";
import {scriptInvocationEnvironment,type ScriptInvocation} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {acquireQueuedResourceLease,checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {selectNativeSourceFileReaderV1,SOURCE_DIGEST_WORKER_V1} from "../../../../📚️library/🏗️build/📥️source/🔬️observation/🟦️.ts";
import {profileMarkV1} from "../../../../📚️library/🏗️build/⏱️profile/🟨️.mjs";
import {verifiedInstalledNativeReleaseV1} from "../../📥️installation/✅️verification/🟨️.mjs";

import {settleSnapshotCargoLocksV1,stagedCargoLockEnsurerV1,type CheckoutSettlerV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🔒️lock-settle/🟦️.ts";
import {cargoWorkspaceForManifest} from "../../../../📚️library/🗂️workspaces/🦀️cargo/🟦️.ts";
import {withRepositoryCompilerStoreV1} from "../../../../📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🟦️.ts";
import {withCompilerWorkspaceSharedWriteV1} from "../../../../📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/📏️capacity/🟦️.ts";
import {captureOwnedCommandResultV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";
import {readNativeStorageReservationPolicyV1} from "../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🟦️.ts";
import {requireNativeStoragePathV1} from "../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";

/** 🔒️ Resolves the compiler's manifest against the staged checkout for lock settlement. */
export function releaseSnapshotLockScopeV1(manifest:string) {
 return {manifests:[manifest],unresolved:"refuse" as const,workspaceManifest:(stage:string,path:string)=>cargoWorkspaceForManifest(stage,path).manifest};
}

type PriorRelease=NonNullable<ReturnType<typeof verifiedInstalledNativeReleaseV1>>;

/** 🔏️ Selects only a verified installed release as a source observation worker. */
export function priorRepoReleaseForSourceVerificationV1():PriorRelease|undefined{
 try{return verifiedInstalledNativeReleaseV1(undefined);}catch{return;}
}

/** 🧷️ Refreshes the installed release only when it is still the previously held independent program. */
export function retainedPriorRepoReleaseV1(held:PriorRelease|undefined):PriorRelease|undefined{
 if(!held)return undefined;
 const current=priorRepoReleaseForSourceVerificationV1();
 return current&&current.executable===held.executable&&current.digest===held.digest&&current.releaseDigest===held.releaseDigest?current:undefined;
}

/** 📸️ Holds one verified checkout cut before the registered compiler reads its manifest. The capture is churn-tolerant: peers edit the shared tree for the whole minutes a 19 GB copy takes, so each file is kept as read and the cut is the listing, never restarted whole (the frozen cut is what the build and its receipt describe). */
export async function captureFrozenRepoReleaseSourceV1(workspace:string,manifest:string,invocation:ScriptInvocation,control:ResourceLeaseControl,prior:PriorRelease|undefined,capture:typeof captureCheckoutSnapshotV1=captureCheckoutSnapshotV1,settler?:CheckoutSettlerV1){
 const start=performance.now();
 const observe=prior?await selectNativeSourceFileReaderV1(prior.executable,invocation,control,workspace,control.signal):undefined;
 const announce=(line:string)=>{checkResourceLeaseControl(control);process.stderr.write(line+"\n");};
 const scope=releaseSnapshotLockScopeV1(manifest);
 const settle:CheckoutSettlerV1=settler??(input=>withRepositoryCompilerStoreV1(workspace,"release",control,scriptInvocationEnvironment(invocation,process.env),async(store,actual)=>{
  input.signal.throwIfAborted();
  const home=store.environment.CARGO_HOME;
  if(!home)throw Error("Bounded Cargo registry home required");
  requireNativeStoragePathV1(store.storage.backing.root,home);
  const {leaseDirectory}=readNativeStorageReservationPolicyV1(store.storage,store.control);
  const registry=await acquireQueuedResourceLease({directory:leaseDirectory,resource:"cargo:registry:"+home,mode:"shared",sharedCohort:true,owner:randomBytes(8).toString("base64url"),signal:actual.signal,control:actual});
  try{
   return await withCompilerWorkspaceSharedWriteV1(store.storage,leaseDirectory,actual,async writer=>{
    const env={...store.environment,CARGO_NET_OFFLINE:"true"};
    const ensure=stagedCargoLockEnsurerV1(async(args,cwd,signal)=>{
     signal.throwIfAborted();
     const result=await captureOwnedCommandResultV1("cargo",args,cwd,{control:writer,env,output:{maximumBytes:16777216,maximumLines:65536}});
     signal.throwIfAborted();
     return result;
    });
    return settleSnapshotCargoLocksV1({...input,scope,ensure});
   },"offline-workspace-lock");
  }finally{registry.release();}
 }));
 const cut=await capture({workspace,churn:"tolerant",settle,omitGeneratedOutputs:true,signal:control.signal,
  ...(observe?{fileObserver:(root:string)=>({maximumFiles:SOURCE_DIGEST_WORKER_V1.maximumFiles,read:(paths:readonly string[],signal:AbortSignal)=>observe(root,paths,signal)})}:{}),
  onProgress:event=>announce(event.text),onEvent:announce,
  onReuseTiming:(phase,milliseconds)=>profileMarkV1("repo.release-source.reuse."+phase,JSON.stringify({elapsedMs:Math.round(milliseconds)}))});
 profileMarkV1("repo.release-source.capture",JSON.stringify({digest:cut.digest,files:cut.files,withoutCopy:cut.reused&&cut.attempts===0,elapsedMs:Math.round(performance.now()-start)}));
 return cut;
}
