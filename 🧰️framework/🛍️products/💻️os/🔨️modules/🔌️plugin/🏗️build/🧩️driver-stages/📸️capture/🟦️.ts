import { componentSnapshotPlanV1 } from "../📸️plan/🟦️.ts";
import { componentSnapshotLockScopeV1 } from "../📸️plan/🧭️closure/🟦️.ts";
import { runSourceComponentPlanV1 } from "../📸️plan/🎯️run-source.ts";
import { readNativeStorageReservationPolicyV1 } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🟦️.ts";
import { requireNativeStoragePathV1 } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";
import { DESCRIPTOR_EMITTER_MANIFEST_V1, descriptorEmitterCargoArgumentsV1 } from "../../../🖨️describe/🛠️emitter/📋️contract/🟦️.ts";
import { captureOwnedCommandResultV1 } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️owned-execution/🟦️.ts";
import { requireIssuedResourceControlInvocationV1, scriptInvocationEnvironment } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import type { ScriptInvocation } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { readNativeCallerAuthorityV1, sameCallerCheckoutV1 } from "../../../../../../🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📦️artifacts/🟦️.ts";
import { componentPassPlanV1, prepareCargoWorkspaceInvocation } from "../../../../../../🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/🦀️cargo/🟦️.ts";
import { repositoryCargoPreparationStorageV1, withRepositoryCargoPreparationV1 } from "../../../../../../🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🛠️preparation/🟦️.ts";
import { withRepositoryCompilerStoreV1, withCompilerWorkspaceSharedWriteV1 } from "../../../../../../🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/💾️storage/🟦️.ts";
import { acquireQueuedResourceLease } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import { type CompilerAdmissionControl } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts";
import { buildModeEnvironment, type BuildMode } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎚️mode/🟦️.ts";
import { randomBytes } from "node:crypto";
import { join, relative, resolve, sep } from "node:path";
import { type NativeBuildPlanV1 } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/🧩️component-pass/📋️contract/🟦️.ts";
import { holdOwnedRunSourceV1, holdRunSourceV1, type RunSourceV1 } from "../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🎯️run-source/🟦️.ts";
import { captureCheckoutSnapshotV1, type CheckoutSettlerV1 } from "../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import { settleSnapshotCargoLocksV1, stagedCargoLockEnsurerV1, type SnapshotLockEnsureV1 } from "../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🔒️lock-settle/🟦️.ts";
import { cargoWorkspaceForManifest } from "../../../../../../🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🟦️.ts";

export type ComponentSnapshotSettlementV1=(ensure:SnapshotLockEnsureV1)=>CheckoutSettlerV1;

/** 🔒️ Limits snapshot lock reconciliation to the workspaces in the live and captured component plans. */
export function componentSnapshotLockSettlementV1(repoRoot:string,pluginIds:ReadonlySet<string>,mode:BuildMode,livePlan:NativeBuildPlanV1|undefined,extraManifests:readonly string[]=[],onFallback?:Parameters<typeof componentSnapshotLockScopeV1>[0]["onFallback"]):ComponentSnapshotSettlementV1{
 return ensure=>async input=>{
  input.signal.throwIfAborted();
  const workspaceManifest=(stage:string,manifest:string)=>cargoWorkspaceForManifest(stage,manifest).manifest;
  let stagedPlan:NativeBuildPlanV1|undefined;
  if(pluginIds.size){
   try{stagedPlan=componentSnapshotPlanV1(repoRoot,input.stage,pluginIds,mode);}
   catch{input.signal.throwIfAborted();}
   input.signal.throwIfAborted();
  }
  const scope=componentSnapshotLockScopeV1({repoRoot,pluginIds,livePlan,stagedPlan,extraManifests,...onFallback?{onFallback}:{}});
  return settleSnapshotCargoLocksV1(scope.kind==="unscoped"?{...input,ensure}:{...input,ensure,scope:{manifests:scope.manifests,workspaceManifest}});
 };
}

/** 🔏️ Seals a new component source cut using the Original Cargo home and registry custody. */
export async function captureRepositoryComponentSnapshotV1(repoRoot:string,mode:BuildMode,options:Readonly<{invocation:ScriptInvocation;control:CompilerAdmissionControl;environment:Readonly<Record<string,string|undefined>>}>,request:Omit<Parameters<typeof captureCheckoutSnapshotV1>[0],"workspace"|"signal"|"settle">,settle?:ComponentSnapshotSettlementV1):Promise<string>{
 const owned=await holdOwnedRunSourceV1(process.env,repoRoot);
 if(owned)return owned.root;
 const environment=scriptInvocationEnvironment(options.invocation,options.environment);
 return withRepositoryCompilerStoreV1(repoRoot,mode,options.control,environment,async(store,control)=>{
  const home=store.environment.CARGO_HOME,leaseDirectory=readNativeStorageReservationPolicyV1(store.storage,store.control).leaseDirectory;
  if(!home)throw Error("Bounded component snapshot Cargo home required");
  requireNativeStoragePathV1(store.storage.backing.root,home);
  const registry=await acquireQueuedResourceLease({directory:leaseDirectory,resource:"cargo:registry:"+home,mode:"shared",sharedCohort:true,owner:randomBytes(8).toString("base64url"),signal:control.signal,control});
  try{
   const snapshot=await captureCheckoutSnapshotV1({...request,workspace:repoRoot,signal:control.signal,settle:input=>withCompilerWorkspaceSharedWriteV1(store.storage,leaseDirectory,control,async writer=>{
    const ensure=stagedCargoLockEnsurerV1(async(args,cwd,signal)=>{
     signal.throwIfAborted();
     const result=await captureOwnedCommandResultV1("cargo",[...args],cwd,{control:writer,env:{...store.environment,CARGO_NET_OFFLINE:"true"},output:{maximumBytes:16777216,maximumLines:65536}});
     return {status:result.signal===null?result.status:null,stdout:result.stdout,stderr:result.stderr};
    });
    return settle?settle(ensure)(input):settleSnapshotCargoLocksV1({...input,ensure});
   },"offline-workspace-lock")});
   return snapshot.root;
  }finally{registry.release();}
 });
}

/** 🔖️ Reads the named reusable snapshot step and its owning process from the environment of a run. */
export function snapshotStepOwnerV1(environment:Readonly<Record<string,string|undefined>>):Readonly<{step:string|undefined;owner:number|undefined}>{
 const step=environment.SEMIO_SOURCE_SNAPSHOT_STEP??process.env.SEMIO_SOURCE_SNAPSHOT_STEP,ownerText=environment.SEMIO_SOURCE_SNAPSHOT_OWNER??process.env.SEMIO_SOURCE_SNAPSHOT_OWNER;
 return Object.freeze({step,owner:ownerText===undefined||!/^[1-9][0-9]*$/u.test(ownerText)?undefined:Number(ownerText)});
}

/** 📸️ Captures the one immutable managed checkout of the live tree that every compiling route of one dev run reads: the selected components and any extra Cargo manifests are prepared and lock-settled once, so models, emitter, transpile and renderer of the run share one source and concurrent live edits can never restart or invalidate their builds. A caller that already runs from a managed snapshot is held and returned as it is.
 * @see ../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🎯️run-source/🟦️.ts */
export async function captureComponentRunSourceV1(repoRoot:string,options:Readonly<{invocation:ScriptInvocation;control:CompilerAdmissionControl;pluginIds:ReadonlySet<string>;cargo?:readonly Readonly<{manifest:string;arguments:readonly string[]}>[];log?:(line:string)=>void}>):Promise<RunSourceV1>{
 requireIssuedResourceControlInvocationV1(options.control,options.invocation);
 const authority=readNativeCallerAuthorityV1(options.invocation.capabilities),mode=authority.original.buildMode,say=options.log??console.log;
 if(!sameCallerCheckoutV1(authority.original,repoRoot))throw Error("Actual run source workspace required");
 if(authority.sourceRoot!==repoRoot)return holdRunSourceV1(authority.sourceRoot,repoRoot);
 const environment=buildModeEnvironment(mode),cargo=options.cargo??[];
 const owned=cargo.length===0?await holdOwnedRunSourceV1(process.env,repoRoot):undefined;
 if(owned){say(`[snapshot] run source ${owned.root} digest ${owned.digest}`);return owned;}
 const livePlan=runSourceComponentPlanV1(options.pluginIds,cargo,()=>componentPassPlanV1(repoRoot,options.pluginIds,mode));
 const owners=componentDescriptorCargoOwnersV1(repoRoot,mode,options.pluginIds.size>0,cargo);
 await prepareComponentOwnersV1(repoRoot,livePlan,options.invocation,environment,options.control,owners);
 const {step,owner}=snapshotStepOwnerV1(environment),extra=owners.map(row=>relative(repoRoot,row.manifest).split(sep).join("/"));
 const root=await captureRepositoryComponentSnapshotV1(repoRoot,mode,{invocation:options.invocation,control:options.control,environment},{onEvent:text=>say("[snapshot] "+text),onProgress:event=>say("[snapshot] "+event.text),...step!==undefined&&owner!==undefined?{step,owner}:{}},componentSnapshotLockSettlementV1(repoRoot,options.pluginIds,mode,livePlan,extra,cause=>say("[snapshot] cargo-lock-scope: "+cause)));
 const source=await holdRunSourceV1(root,repoRoot);
 say(`[snapshot] run source ${source.root} digest ${source.digest}`);
 return source;
}

/** 🛠️ Retains the exact selected packages and profile of each component Cargo pass. */
export function componentOwnerPreparationArgumentsV1(pass: Readonly<{
  manifest: string;
  profile: string;
  target: string;
  packages: readonly Readonly<{ name: string }>[];
}>): readonly string[] {
  return ["build", "--manifest-path", pass.manifest, "--profile", pass.profile, "--target", pass.target,
    ...pass.packages.flatMap(pkg => ["-p", pkg.name])];
}

/** 🧾 Selects the host descriptor owner once alongside explicitly requested Cargo owners. */
export function componentDescriptorCargoOwnersV1(repoRoot:string,mode:BuildMode,enabled:boolean,cargo:readonly Readonly<{manifest:string;arguments:readonly string[]}>[]=[]):readonly Readonly<{manifest:string;arguments:readonly string[]}>[]{
  const manifest=resolve(repoRoot,DESCRIPTOR_EMITTER_MANIFEST_V1),args=descriptorEmitterCargoArgumentsV1(mode);
  if(!enabled || cargo.some(row=>resolve(repoRoot,row.manifest)===manifest && JSON.stringify(row.arguments)===JSON.stringify(args)))return cargo;
  return [...cargo,{manifest,arguments:args}];
}

/** 🧪️ Runs every declared crate preparation (`[package.metadata.semio.preparation]`) of the crates each Cargo pass reaches, through the same owner preparation `repo cargo` uses, before any source is admitted or snapshotted. A witnessed current receipt is not run again.
 * @see ../../../../../../🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🟦️.ts */
export async function prepareComponentOwnersV1(repoRoot: string, plan: NativeBuildPlanV1|undefined, invocation: ScriptInvocation, environment: Readonly<Record<string, string | undefined>>, control: CompilerAdmissionControl, cargo:readonly Readonly<{manifest:string;arguments:readonly string[]}>[]=[]): Promise<void> {
  const storage = repositoryCargoPreparationStorageV1(repoRoot);
  await withRepositoryCargoPreparationV1(repoRoot,repoRoot,invocation,control,scriptInvocationEnvironment(invocation,environment),async(bounded,phase)=>{
    for (const pass of plan?.passes??[]) await prepareCargoWorkspaceInvocation(storage,repoRoot,componentOwnerPreparationArgumentsV1(pass),repoRoot,bounded,phase.leaseControl);
    for (const row of cargo) await prepareCargoWorkspaceInvocation(storage,repoRoot,["build","--manifest-path",row.manifest,...row.arguments],repoRoot,bounded,phase.leaseControl);
  });
}

/** 🌱️ Runs the normal selected owner preparations before a caller captures a source image. */
export async function prepareComponentCutCandidatesV1(repoRoot: string, pluginIds: ReadonlySet<string>, invocation: ScriptInvocation, control: CompilerAdmissionControl): Promise<void> {
  requireIssuedResourceControlInvocationV1(control,invocation);
  const authority=readNativeCallerAuthorityV1(invocation.capabilities),mode=authority.original.buildMode;
  if(!sameCallerCheckoutV1(authority.original,repoRoot)||!pluginIds.size)throw Error("Actual selected component preparation required");
  const plan=componentPassPlanV1(repoRoot,pluginIds,mode),environment=buildModeEnvironment(mode);
  await prepareComponentOwnersV1(repoRoot,plan,invocation,environment,control,componentDescriptorCargoOwnersV1(repoRoot,mode,true));
}
