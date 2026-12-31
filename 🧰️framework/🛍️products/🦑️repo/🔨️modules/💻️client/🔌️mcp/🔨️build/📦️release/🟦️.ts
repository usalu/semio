import {withFrozenReleaseSourceLaneV1} from "../../../../📚️library/⚡️caching/📦️artifacts/🏗️native-build/🧊️release-lane/🟦️.ts";
import {nativeRepoPublicationV1} from "../📍️publication/🟦️.ts";
import {createHash} from "node:crypto";
import {lstat,mkdir,mkdtemp,readFile,realpath,rm,writeFile} from "node:fs/promises";
import {basename,dirname,isAbsolute,join,normalize,relative,resolve} from "node:path";
import {validateJsonSchemaSubset} from "../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {
 checkoutSnapshotBaseV1,checkoutSnapshotProtocolV1,readCheckoutSnapshotRowsV1,requireCheckoutSnapshotRootV1,verifyCheckoutSnapshotV1,withExistingCheckoutSnapshotV1,
 type CheckoutSnapshotV1,
} from "../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import {withCapturedCargoArtifactsTaskV1,type CapturedCargoArtifactsV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/🟦️.ts";
import {decodeCargoProvenanceV1,type CargoProvenanceV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/🧾️receipt/🟦️.ts";
import {machOSignatureDefectV1} from "../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🔏️signature/🟦️.ts";
import {stageVerifiedArtifactsV1} from "../../../../../../../🔨️modules/🏃️process/📦️artifacts/📤️publication/🟦️.ts";
import {requireIssuedResourceControlV1,type ScriptInvocation} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {checkResourceLeaseControl,ExistingResourceLeaseAbsentErrorV1,type ResourceLeaseControl} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {repositoryCargoSnapshotEnvironmentV1,withRepositoryCargoArtifactPlanV1} from "../../../../📚️library/⚡️caching/📦️artifacts/🏗️native-build/🟦️.ts";
import {runRepositoryRetainedCargoCheckV1} from "../../../../📚️library/⚡️caching/📦️artifacts/📋️native-orchestration/🟦️.ts";
import {repositoryCargoNetworkV1} from "../../../../📚️library/📦️packages/🟦️typescript/🦀️cargo/🟦️.ts";
import {cargoWorkspaceForManifest} from "../../../../📚️library/🗂️workspaces/🦀️cargo/🟦️.ts";
import {withExistingRepositoryLeaseNamespaceV1,withExistingRepositoryStrictCommandLeasesV1} from "../../../../📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🟦️.ts";
import {repositoryLeaseDirectoryV1} from "../../../../📚️library/📦️packages/🟦️typescript/💾️storage/🟦️.ts";
import {withExistingRetainedRepositoryCompilerStoreV1,type RepositoryCompilerStoreV1} from "../../../../📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🟦️.ts";
import {repositoryCompilerCaseUsableV1} from "../../../../📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🔠️case.ts";
import {nativeDirectoryProtocolV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/📁️directory/🟦️.ts";
import {preflightExistingRepositoryCompilerV1} from "../../../../📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/📥️preflight.ts";
import {projectRepoUiRustInputsV1,publishRepoUiRustInputsV1} from "../🎚️ui-inputs/🟦️.ts";
import {nativeRepoExecutableEvidenceV1,verifyNativeReleaseReceiptV1,type NativeReleaseExecutableV1,type NativeReleaseReceiptV1} from "../../📥️installation/✅️verification/🟨️.mjs";
import {captureFrozenRepoReleaseSourceV1,priorRepoReleaseForSourceVerificationV1,releaseSnapshotLockScopeV1,retainedPriorRepoReleaseV1} from "./checkout.ts";
import {selectNativeSourceFileReaderV1,SOURCE_DIGEST_WORKER_V1} from "../../../../📚️library/🏗️build/📥️source/🔬️observation/🟦️.ts";
import {profileMarkV1} from "../../../../📚️library/🏗️build/⏱️profile/🟨️.mjs";
import {builtArtifactsIdentityV1,readBuiltArtifactsManifestV1} from "../../../../📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🏗️built-artifacts/🟦️.ts";
import {fleetFetchContextV1} from "../../../../📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟦️.ts";
import {GREEN_GENERATION_POLICY_V1,greenInstallSourcePolicyV1,runGreenInstallSourceV1} from "../../../../📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟢️green-generation/🟦️.ts";
import {homedir} from "node:os";
import {releaseArtifactSigningV1,shareReleaseArtifactsV1,signedReleaseBinaryV1} from "./🔏️signed/🟦️.ts";
import {nativeFallbackArgumentsV1,nativeFallbackBuildV1,nativeFallbackDecisionV1} from "./🛟️native-fallback/🟦️.ts";
import {fallbackInputSourcesV1,provenanceInputSourcesV1,recordReleaseInputsV1} from "./🧾️native-inputs/🟦️.ts";
import {awaitWorkspaceMembersV1,scopedSnapshotLockSettlerV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🔒️lock-settle/🟦️.ts";
import {machinePathV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {runSealedPhaseV1} from "../../../../../../../🔨️modules/📁️filesystem/🧾️observation/🔁️churn/🔒️sealed/🟦️.ts";
import {observePhysicalFileV1,readPhysicalFileV1} from "../../../../../../../🔨️modules/📁️filesystem/🧾️observation/🟦️.ts";
import {catalogueRuntimeFromTextV1} from "../../../../📚️library/🏗️build/⚙️operations/🗜️runtime/🟦️.ts";
import checkoutExtentSchema from "../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🧬️schema/extent.json" with {type:"json"};
import schema from "./🔣️.json" with {type:"json"};

export {priorRepoReleaseForSourceVerificationV1} from "./checkout.ts";

const receiptName=schema.definitions.publication.const.filename;

const inputs=["Cargo.lock",".cargo/config.toml","rust-toolchain.toml"] as const;
const sha256=(value:string)=>createHash("sha256").update(value).digest("hex");
type SourceCut=Pick<CheckoutSnapshotV1,"root"|"origin"|"state"|"digest">;
type ReleaseFacts=NativeReleaseReceiptV1;

function releaseExecutableNames(platform:string):readonly [string,string]{
 const suffix=platform==="win32"?".exe":"";
 return ["repo"+suffix,schema.definitions.publication.const.dispatcherStem+suffix];
}

/** 🔏️ Observes exactly the two platform executables within live compiler capture custody. */
export function observeFrozenRepoExecutablesV1(files:ReadonlyMap<string,string>,platform:string,check:()=>void):readonly [NativeReleaseExecutableV1,NativeReleaseExecutableV1]{
 const [name,dispatcherName]=releaseExecutableNames(platform);
 const frontend=files.get(name),dispatcher=files.get(dispatcherName);
 if(files.size!==2||!frontend||!dispatcher)throw Error("Completed Cargo capture must contain the exact release executable pair");
 const observe=(name:string,path:string):NativeReleaseExecutableV1=>{
  const {digest,bytes}=nativeRepoExecutableEvidenceV1(path,check,platform);
  return {name,sha256:digest,bytes};
 };
 const binary=observe(name,frontend),thin=observe(dispatcherName,dispatcher);
 if(binary.sha256===thin.sha256)throw Error("The frontend and dispatcher require distinct compiler artifacts");
 return [binary,thin];
}

/** 🔏️ Refuses a captured release file that is not a single-link executable without a Mach-O signature defect. */
async function requireExecutableCaptureV1(files:Iterable<readonly [string,string]>):Promise<void>{
 for(const [name,path] of files){
  const file=await lstat(path),defect=await machOSignatureDefectV1(path);
  if(!file.isFile()||file.nlink!==1||process.platform!=="win32"&&(file.mode&0o111)===0||defect){
   throw Error("Frozen release capture is not executable: "+name+(defect?": "+defect:""));
  }
 }
}

/** 🔏️ Binds the exact immutable lock, configuration and toolchain consumed by the compiler. */
export async function repoReleaseInputsV1(cut:SourceCut,manifest:string,observation:Pick<CargoProvenanceV1,"status"|"cancelled"|"cwd"|"manifest"|"invocationInputs">):Promise<readonly [string,string,string]>{
 if(observation.status!==0||observation.cancelled||resolve(observation.cwd)!==cut.root||resolve(observation.manifest)!==manifest)throw Error("Completed Cargo observation must belong to the frozen checkout");
 const seal=await requireCheckoutSnapshotRootV1(cut.root,cut.origin);
 if(seal.digest!==cut.digest)throw Error("Frozen release source digest changed");
 const rows=await readCheckoutSnapshotRowsV1(cut.root);
 const witnessed=(path:typeof inputs[number]):string=>{
  const expected=rows.get(path),matches=observation.invocationInputs.filter(row=>row.path===join(cut.root,path));
  if(expected===undefined||matches.length!==1||matches[0]?.sha256!==expected)throw Error("Frozen release compiler input differs: "+path);
  return expected;
 };
 return [witnessed(inputs[0]),witnessed(inputs[1]),witnessed(inputs[2])];
}

type PriorRelease=NonNullable<ReturnType<typeof priorRepoReleaseForSourceVerificationV1>>;
type ReleaseVerifier=Readonly<{invocation:ScriptInvocation;prior:PriorRelease}>;

/** 🔬️ Checks the sealed source against the captured digest and complete strict tree, using prior Rust file observations when qualified. */
export async function verifyFrozenRepoReleaseSourceV1(cut:SourceCut,source:string,destination:string,control:ResourceLeaseControl,verification?:ReleaseVerifier):Promise<number>{
 checkResourceLeaseControl(control);
 const current=retainedPriorRepoReleaseV1(verification?.prior);
 const prior=current&&current.executable!==source&&dirname(current.executable)!==destination?current:undefined;
 const started=performance.now();
 const native=verification&&prior?await selectNativeSourceFileReaderV1(prior.executable,verification.invocation,control,cut.root,control.signal):undefined;
 let published=-Infinity,observed=0;
 const verified=await verifyCheckoutSnapshotV1(cut.root,{signal:control.signal,strictLinks:true,...native?{fileObserver:{
  maximumFiles:SOURCE_DIGEST_WORKER_V1.maximumFiles,
  pendingBatches:2,
  read:async(paths:readonly string[],signal:AbortSignal)=>{
   const files=await native(cut.root,paths,signal);
   if(files)observed+=files.filter(file=>file!==null).length;
   return files;
  },
 }}:{},onProgress:async files=>{
  if(files!==1&&files%256!==0)return;
  const now=performance.now();
  if(now-published>=1000){
   await control.publish({resource:"repo:release-source",mode:"shared",elapsedMs:now-started});
   published=now;
  }
  await control.yieldContinuation();
 }});
 if(!verified.ok||verified.extra.length||verified.digest!==cut.digest){
  const describe=(rows:readonly string[])=>rows.length===0?"0":`${rows.length} (${rows.slice(0,4).map(row=>JSON.stringify(row.slice(0,256))).join(", ")})`;
  throw Error(`Frozen release source changed before publication. Digest match ${verified.digest===cut.digest}. Changed ${describe(verified.changed)}. Extra ${describe(verified.extra)}.`);
 }
 checkResourceLeaseControl(control);
 if(observed)profileMarkV1("repo.release-source.native-observed",JSON.stringify({files:observed}));
 return observed;
}

/** 📦️ Publishes the exact release executables and their source receipt together through the artifact owner. */
export async function stageFrozenRepoReleaseV1(options:Readonly<{cut:SourceCut;facts:ReleaseFacts;source:string;dispatcherSource?:string;destination:string;owner:string;leaseDirectory:string;control:ResourceLeaseControl;verification?:ReleaseVerifier}>):Promise<void>{
 const {cut,facts,source,dispatcherSource,destination,owner,leaseDirectory,control}=options;
 if(validateJsonSchemaSubset(schema,facts).length||facts.source!==cut.digest||Boolean(facts.dispatcher)!==Boolean(dispatcherSource))throw Error("Closed frozen release receipt required");
 verifyNativeReleaseReceiptV1(JSON.stringify(facts)+"\n",process.platform,facts.binary.sha256,facts.binary.bytes);
 requireIssuedResourceControlV1(control);
 checkResourceLeaseControl(control);
 const seal=await requireCheckoutSnapshotRootV1(cut.root,cut.origin);
 if(dirname(cut.root)!==checkoutSnapshotBaseV1(cut.origin)||seal.digest!==cut.digest)throw Error("Exact frozen checkout state required");
 const artifacts=[{path:source,binary:facts.binary},...facts.dispatcher&&dispatcherSource?[{path:dispatcherSource,binary:facts.dispatcher}]:[]];
 for(const artifact of artifacts){
  const file=await lstat(artifact.path);
  if(!file.isFile()||file.nlink!==1||file.size!==artifact.binary.bytes)throw Error("Frozen release executable extent differs from compiler capture");
 }
 await mkdir(cut.state,{recursive:true});
 const scratch=await mkdtemp(join(cut.state,"fr-"));
 try{
  const signing={check:()=>checkResourceLeaseControl(control)};
  const signed=await signedReleaseBinaryV1(source,facts,scratch,signing);
  const dispatcher=facts.dispatcher&&dispatcherSource?await signedReleaseBinaryV1(dispatcherSource,{binary:facts.dispatcher},scratch,signing):undefined;
  const published={...signed.facts,...dispatcher?{dispatcher:dispatcher.facts.binary}:{}};
  const receipt=join(scratch,receiptName),text=JSON.stringify(published)+"\n";
  const files:[string,string][]=[[published.binary.name,signed.source],[receiptName,receipt]];
  const digests:[string,string][]=[[published.binary.name,published.binary.sha256],[receiptName,sha256(text)]];
  if(dispatcher){files.push([dispatcher.facts.binary.name,dispatcher.source]);digests.push([dispatcher.facts.binary.name,dispatcher.facts.binary.sha256]);}
  await writeFile(receipt,text,{flag:"wx"});
  await stageVerifiedArtifactsV1(destination,owner,new Map(files),new Map(digests),{leaseDirectory,control,beforeCommit:async()=>{await verifyFrozenRepoReleaseSourceV1(cut,source,destination,control,options.verification);}});
 }finally{await rm(scratch,{recursive:true,force:true});}
}

function frozenRepoReleaseCargoSelectionV1(){
 return {manifest:"🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/📦️packages/🦀️rust/Cargo.toml",arguments:["--bins"]};
}

/** 🧭️ Resolves the release producer's canonical paths from the held original before it prepares any files. */
export function repoReleasePlacementV1(workspace:string,invocation:ScriptInvocation,control:ResourceLeaseControl,destination?:string){
 const {mode,binary}=nativeRepoPublicationV1(workspace,invocation,control);
 if(mode!=="release")throw Error("Release build requires the held original checkout");
 const outlet=destination??dirname(binary);
 if(!isAbsolute(outlet)||normalize(outlet)!==outlet||/[\u0000\r\n]/u.test(outlet)||join(outlet,receiptName).length>256)throw Error("Bounded absolute release publication directory required");
 const {manifest:tail}=frozenRepoReleaseCargoSelectionV1();
 return {tail,binary:join(outlet,basename(binary)),name:basename(binary),owner:join(workspace,"🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp")+":native:release"};
}

type FrozenReleaseOptions=Readonly<{workspace:string;invocation:ScriptInvocation;control:ResourceLeaseControl;destination?:string;
 replay?:Readonly<{root:string;digest:string}>}>;

/** 🧪️ Checks the exact retained release's library and binaries under the original managed Cargo authority. */
export async function checkFrozenRepoReleaseV1(options:FrozenReleaseOptions&Readonly<{replay:NonNullable<FrozenReleaseOptions["replay"]>}>):Promise<void>{
 const {workspace,invocation,control,replay}=options,{tail}=repoReleasePlacementV1(workspace,invocation,control,options.destination);
 await runRepositoryRetainedCargoCheckV1(workspace,{version:1,root:replay.root,digest:replay.digest,manifest:tail,profile:"release"},invocation,control);
}

/** 📋️ Inspects the normal release selection using the caller's existing compiler store and an already-retained cut. */
export async function inspectFrozenRepoReleasePlanV1(options:Readonly<{
 workspace:string;invocation:ScriptInvocation;control:ResourceLeaseControl;store?:RepositoryCompilerStoreV1;
 replay:NonNullable<FrozenReleaseOptions["replay"]>;
}>){
 const {workspace,invocation,control}=options;
 const replay=Object.freeze({root:options.replay.root,digest:options.replay.digest});
 const selected=frozenRepoReleaseCargoSelectionV1();
 return withExistingRetainedRepositoryCompilerStoreV1(workspace,"release",invocation,control,(store,actual)=>{
  if(options.store!==undefined&&options.store!==store)throw Error("Original retained release compiler store required");
  return withFrozenReleaseSourceLaneV1(workspace,replay,invocation,actual,releaseSourceCut=>
   withRepositoryCargoArtifactPlanV1(join(replay.root,selected.manifest),[...selected.arguments],workspace,{
    producer:"artifact",sourceRoot:replay.root,releaseSourceCut,invocation,control:actual,
    network:repositoryCargoNetworkV1(invocation,workspace),
    consume(){throw Error("Held release inspection cannot consume Cargo artifacts");},
   },"inspect",async plan=>{
    await plan.recheck();
    return Object.freeze({facts:plan.facts,identity:plan.identity,execution:Object.freeze({...plan.execution})});
   }));
 });
}

/** 🔒️ Retains the exact existing lease namespace throughout one release operation; on a host where no lease database was ever provisioned and the native fallback applies, nothing can hold a lease in it, so the operation runs without it (only before its body started).
 * @see ./🛟️native-fallback/🧬️schema/🔣️.json */
export async function withReleaseLeaseNamespaceV1<T>(workspace:string,invocation:ScriptInvocation,control:ResourceLeaseControl,body:()=>Promise<T>):Promise<T>{
 let started=false;
 const run=async()=>{started=true;return {value:await body()};},ambient=await withExistingRepositoryLeaseNamespaceV1(workspace,control,run);if(ambient!==undefined)return ambient.value;
 let strict:{value:T}|undefined;
 try{strict=await withExistingRepositoryStrictCommandLeasesV1(workspace,invocation,control,run);}catch(error){if(started||!(error instanceof ExistingResourceLeaseAbsentErrorV1)||!nativeFallbackDecisionV1(process.platform,error,process.env))throw error;checkResourceLeaseControl(control);return body();}if(strict===undefined)throw Error("Existing repository lease namespace required");return strict.value;
}

/** 📌️ Captures the release's generated inputs and holds its immutable source in the calling process. */
export async function prepareFrozenRepoReleaseCutV1(options:FrozenReleaseOptions,prior=priorRepoReleaseForSourceVerificationV1(),native=false){
 const {workspace,invocation,control}=options;
 const {tail}=repoReleasePlacementV1(workspace,invocation,control,options.destination);
 return withReleaseLeaseNamespaceV1(workspace,invocation,control,async()=>{
  if(!native)await preflightExistingRepositoryCompilerV1(workspace,invocation,control);
  publishRepoUiRustInputsV1(workspace,projectRepoUiRustInputsV1(workspace),()=>checkResourceLeaseControl(control));
  return captureFrozenRepoReleaseSourceV1(workspace,tail,invocation,control,prior,undefined,native?scopedSnapshotLockSettlerV1(releaseSnapshotLockScopeV1(tail)):undefined);
 });
}

/** 🏭️ Produces a release through Cargo's admitted immutable source and retains its exact publication; a worker of a fleet first adopts the promoted release of its tree (`adoptPromotedNativeForWorkerV1`) and compiles only when none matches, locally and unpublished.
 * @see ../../📥️installation/🛬️adoption/🧬️schema/🔣️.json */
export async function buildFrozenRepoReleaseV1(options:FrozenReleaseOptions):Promise<void>{
 const {workspace,invocation,control,replay}=options;
 const {binary,owner}=repoReleasePlacementV1(workspace,invocation,control,options.destination);
 return withReleaseLeaseNamespaceV1(workspace,invocation,control,async()=>{
  const prior=priorRepoReleaseForSourceVerificationV1();
   const requested=process.env[GREEN_GENERATION_POLICY_V1.sourceEnvironment]??"",{readyFitInstallV1,readyFitTextV1}=await import("../../../../📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🧲️fit/🟦️.ts"),fit=await readyFitInstallV1({root:workspace,source:requested});
   if(fit.keeps){console.log(fit.line);return;}
   const source=fit.source,sourcePolicy=greenInstallSourcePolicyV1(source);
   if(replay&&sourcePolicy.replay){
   await withExistingCheckoutSnapshotV1(workspace,replay.root,control.signal,async snapshot=>{
    if(snapshot.digest!==replay.digest)throw Error("Frozen release replay requires its exact source digest");
    const state=machinePathV1(workspace,checkoutSnapshotProtocolV1().stateDirectory);
    await produceFrozenRepoReleaseV1(options,{...snapshot,state},prior);
   });
   return;
  }
  const check=()=>checkResourceLeaseControl(control);let context:ReturnType<typeof fleetFetchContextV1>|undefined;const fleet=()=>context??=fleetFetchContextV1(process.env,workspace),adopt=async()=>{
    const [{adoptGreenRepoReleaseV1},{greenAdoptionTrustV1}]=await Promise.all([import("../🟢️green/🟦️.ts"),import("../../📥️installation/🛬️adoption/🟦️.ts")]);
    const signing=releaseArtifactSigningV1({check}),trust=await greenAdoptionTrustV1(workspace,check);
    if(signing===undefined)return {state:"build" as const,reason:"Machine signing identity unavailable / Signaturidentität dieses Rechners nicht verfügbar"};
    return adoptGreenRepoReleaseV1({binary,publication:{owner,leaseDirectory:repositoryLeaseDirectoryV1(workspace),control},context:fleet(),home:homedir(),check,stale:requested===GREEN_GENERATION_POLICY_V1.sourceHeal,source,...signing.verify===undefined?{}:{verifyArtifact:signing.verify},...trust===undefined?{}:{trust}});
  };
  const held=async()=>{try{return await adopt();}catch(error){check();return {state:"build" as const,reason:String((error as Error)?.message??error).slice(0,200)};}};
  return runGreenInstallSourceV1(source,{adopt:fit.holds?held:adopt,heal:async adoption=>{
    if(fit.holds)return adoption;
    const {awaitGreenHealInstallV1}=await import("../../../../📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🩹️green-heal/🔌️real/🟦️.ts");
    const waited=await awaitGreenHealInstallV1({root:workspace,storeRoot:fleet().storeRoot,source,adopt,check:()=>checkResourceLeaseControl(control),say:line=>console.log(line)});
    return waited.adoption??adoption;
   },accept:async adoption=>{
    if(fit.holds&&adoption.state==="build"){console.log(readyFitTextV1("failed",{reason:adoption.reason??"?"}));return true;}
    return (await import("../🟢️green/🟦️.ts")).requireGreenAdoptionV1(source,adoption);
   },build:async()=>{
    const {adoptPromotedNativeForWorkerV1}=await import("../../📥️installation/🛬️adoption/🟦️.ts");
    if(await adoptPromotedNativeForWorkerV1({workspace,binary,scratch:machinePathV1(workspace,checkoutSnapshotProtocolV1().stateDirectory),check,say:line=>console.log(line),publish:(files,digests)=>stageVerifiedArtifactsV1(dirname(binary),owner,files,digests,{leaseDirectory:repositoryLeaseDirectoryV1(workspace),control})}))return;
    await awaitWorkspaceMembersV1({workspace,signal:control.signal,report:line=>console.log(line)});
    await produceReleaseWithFallbackV1(options,prior);
   }});
 });
}

/** 🧭️ Whether the release can be built through the compiler partition: false only when this Darwin host refuses its case capability (no funded lane adopted) and the native fallback is not switched off. The decision is made before any admitted work, because a refusal raised inside the admitted scope closes the process admission and the fallback would be refused with it. */
async function compilerPartitionUsableV1(options:FrozenReleaseOptions):Promise<boolean>{
 const refusal=Error(nativeDirectoryProtocolV1().refusals.caseInsensitive);
 if(!nativeFallbackDecisionV1(process.platform,refusal,process.env))return true;
 const {repositoryCommittedDarwinCompilerLaneV1,repositoryQuotedDarwinCompilerPlacementV1,repositoryFundedDarwinCompilerPresentV1,reregisterDarwinCompilerLaneCustodyV1}=await import("../../../../📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/📍️layout/⚓️active.ts");
 const placement=repositoryQuotedDarwinCompilerPlacementV1(options.workspace);
 if(placement&&repositoryCommittedDarwinCompilerLaneV1(placement))await reregisterDarwinCompilerLaneCustodyV1(placement,options.control);
 if(placement&&repositoryFundedDarwinCompilerPresentV1(placement))return true;
 return repositoryCompilerCaseUsableV1(options.workspace,options.control);
}

/** 🛟️ Produces the release through the compiler partition; when it refuses on Darwin for case capability or for absent compiler custody (declared refusals, not switched off) the same frozen source is built by a native cargo build and continues through the same receipt, signing and publication.
 * @see ./🛟️native-fallback/🧬️schema/🔣️.json */
async function produceReleaseWithFallbackV1(options:FrozenReleaseOptions,prior:PriorRelease|undefined):Promise<void>{
 let cut:SourceCut|undefined;
 if(!await compilerPartitionUsableV1(options)){await produceFrozenRepoReleaseV1(options,await prepareFrozenRepoReleaseCutV1(options,prior,true),prior,true);return;}
 try{
  cut=await prepareFrozenRepoReleaseCutV1(options,prior);
  await produceFrozenRepoReleaseV1(options,cut,prior);
 }catch(error){
  if(error instanceof FrozenReleasePreflightErrorV1||options.control.signal.aborted||!nativeFallbackDecisionV1(process.platform,error,process.env))throw error;
  await produceFrozenRepoReleaseV1(options,cut??await prepareFrozenRepoReleaseCutV1(options,prior,true),prior,true);
 }
}

class FrozenReleasePreflightErrorV1 extends Error {
 constructor(cause:unknown){super("Frozen release Cargo preflight failed: "+String((cause as Error)?.message??cause),{cause});}
}

/** 🔏️ Observes the same physical lock before and after the managed check without retaining the file bytes. */
async function observeFrozenReleaseLockV1(cut:SourceCut,control:ResourceLeaseControl):Promise<string>{
 checkResourceLeaseControl(control);
 const path=join(cut.root,"Cargo.lock"),{size}=await lstat(path),chunkBytes=64*1024;
 if(await realpath(path)!==path)throw Error("Exact physical frozen release lock required");
 const claim=await observePhysicalFileV1(path,{maxBytes:size,maxWork:Math.ceil(size/chunkBytes)+5,chunkBytes,
  cancelled:()=>control.signal.aborted,remainingMs:()=>checkResourceLeaseControl(control)??Number.MAX_SAFE_INTEGER,onProgress:()=>{}});
 return claim.sha256;
}

/** 🗜️ Confirms that the native dispatcher embeds the catalogue of this exact release cut. */
async function verifyFrozenOperationCatalogueV1(cut:SourceCut,control:ResourceLeaseControl):Promise<void>{
 const policy=schema.definitions.cataloguePreflight.const,chunkBytes=64*1024;
 const maximumBytes=checkoutExtentSchema.definitions.Policy.const.maximumFileBytes;
 const decoder=new TextDecoder("utf-8",{fatal:true});
 const read=async(name:string)=>{
  checkResourceLeaseControl(control);
  const path=join(cut.root,policy.directory,name);
  if(await realpath(path)!==path)throw Error("Exact physical frozen operation catalogue required");
  const {bytes}=await readPhysicalFileV1(path,{maxBytes:maximumBytes,maxWork:Math.ceil(maximumBytes/chunkBytes)+5,chunkBytes,
   cancelled:()=>control.signal.aborted,remainingMs:()=>checkResourceLeaseControl(control)??Number.MAX_SAFE_INTEGER,onProgress:()=>{}});
  return decoder.decode(bytes);
 };
 const authored=await read(policy.source),runtime=await read(policy.runtime);
 if(runtime!==catalogueRuntimeFromTextV1(authored))throw Error("Frozen native operation catalogue differs from its authored catalogue");
 checkResourceLeaseControl(control);
}

async function produceFrozenRepoReleaseV1(options:FrozenReleaseOptions,cut:SourceCut,prior:PriorRelease|undefined,native=false):Promise<void>{
 const {workspace,invocation,control}=options;
 const {tail,binary,name,owner}=repoReleasePlacementV1(workspace,invocation,control,options.destination);
 const leaseDirectory=repositoryLeaseDirectoryV1(workspace);
 const sourceManifest=join(cut.root,tail),{arguments:cargoArguments}=frozenRepoReleaseCargoSelectionV1();
 if(relative(await realpath(cut.root),await realpath(sourceManifest))!==normalize(tail))throw Error("Release Cargo manifest must be physically contained in the frozen checkout");
 const [frontendName,dispatcherName]=releaseExecutableNames(process.platform);
 if(frontendName!==name)throw Error("Frozen release destination does not name this platform's frontend");
 const compile=():Promise<void>=>withFrozenReleaseSourceLaneV1(workspace,cut,invocation,control,async releaseSourceCut=>{
  let checkedLock:string;
  try{
   if(cargoWorkspaceForManifest(cut.root,sourceManifest).lock!=="Cargo.lock")throw Error("Exact frozen release workspace lock required");
   await verifyFrozenOperationCatalogueV1(cut,control);
   checkedLock=await observeFrozenReleaseLockV1(cut,control);
   const status=await runRepositoryRetainedCargoCheckV1(workspace,{version:1,root:cut.root,digest:cut.digest,manifest:tail,profile:"release"},invocation,control);
   if(status!==0||await observeFrozenReleaseLockV1(cut,control)!==checkedLock)throw Error("Successful Cargo check of the exact frozen release lock required");
   checkResourceLeaseControl(control);
  }catch(error){throw new FrozenReleasePreflightErrorV1(error);}
  await mkdir(cut.state,{recursive:true});
  const retained=await mkdtemp(join(cut.state,"rp-"));
  try{
   let facts:ReleaseFacts|undefined,sources:readonly string[]|undefined;
   let consume:((capture:CapturedCargoArtifactsV1)=>Promise<void>)|undefined;
   await withRepositoryCargoArtifactPlanV1(sourceManifest,cargoArguments,workspace,{producer:"artifact",sourceRoot:cut.root,releaseSourceCut,invocation,control,network:repositoryCargoNetworkV1(invocation,workspace),deliverables:[name,dispatcherName],consume(capture){if(!consume)throw Error("Live frozen release plan required");return consume(capture);}},"produce",async plan=>{
    facts=undefined;
    if(plan.facts.mode!=="release"||resolve(plan.facts.root)!==cut.root||plan.execution.manifest!==sourceManifest)throw Error("Release compilation must use the frozen checkout");
    consume=capture=>withCapturedCargoArtifactsTaskV1(capture,async view=>{
     const [binary,dispatcher]=observeFrozenRepoExecutablesV1(view.files,process.platform,()=>checkResourceLeaseControl(view.control));
     await requireExecutableCaptureV1(view.files);
     const provenance=decodeCargoProvenanceV1(view.observation),[lock,configuration,toolchain]=await repoReleaseInputsV1(cut,sourceManifest,provenance);
     sources=await provenanceInputSourcesV1(provenance,path=>readFile(path,"utf8")).catch(()=>undefined);
     if(lock!==checkedLock)throw Error("Release compiler observation differs from the checked frozen lock");
     await stageVerifiedArtifactsV1(retained,owner+":capture",view.files,new Map([[binary.name,binary.sha256],[dispatcher.name,dispatcher.sha256]]),{leaseDirectory,control:view.control});
     facts={version:1,source:cut.digest,lock,configuration,toolchain,toolchainIdentity:sha256(plan.facts.toolchain),recipe:plan.facts.configuration,plan:plan.identity,observation:view.observationSha256,binary,dispatcher};
    });
    await plan.produce();
   });
   if(!facts)throw Error("Actual frozen release compiler publication required");
   await stageFrozenRepoReleaseV1({cut,facts,source:join(retained,name),dispatcherSource:join(retained,dispatcherName),destination:dirname(binary),owner,leaseDirectory,control,...prior?{verification:{invocation,prior}}:{}});
   await recordReleaseInputsV1({root:cut.root,binary,receipt:join(dirname(binary),receiptName),sources:async()=>{if(sources===undefined)throw Error("build script outputs unreadable");return sources;},say:line=>console.log(line)});
  }finally{await rm(retained,{recursive:true,force:true});}
 });
 const compileNative=async():Promise<void>=>{
  await verifyFrozenOperationCatalogueV1(cut,control);
  await mkdir(cut.state,{recursive:true});
  const retained=await mkdtemp(join(cut.state,"rp-"));
  try{
   const {toolchainIdentity,directory}=await nativeFallbackBuildV1({root:cut.root,manifest:sourceManifest,digest:cut.digest,names:[name,dispatcherName],destination:retained,invocation,control,workspace,frame:await repositoryCargoSnapshotEnvironmentV1(cut.root,cut.origin).catch(()=>({})),say:line=>console.log(line)});
   const paths=new Map([[name,join(retained,name)],[dispatcherName,join(retained,dispatcherName)]]);
   const [builtBinary,builtDispatcher]=observeFrozenRepoExecutablesV1(paths,process.platform,()=>checkResourceLeaseControl(control));
   await requireExecutableCaptureV1(paths);
   const rows=await readCheckoutSnapshotRowsV1(cut.root),[lock,configuration,toolchain]=inputs.map(path=>{const row=rows.get(path);if(row===undefined)throw Error("Frozen release compiler input missing: "+path);return row;}) as [string,string,string];
   const recipe=sha256(JSON.stringify(nativeFallbackArgumentsV1(tail)));
   const facts:ReleaseFacts={version:1,source:cut.digest,lock,configuration,toolchain,toolchainIdentity,recipe,plan:sha256(JSON.stringify([cut.digest,toolchainIdentity,recipe])),observation:sha256(builtBinary.sha256+":"+builtDispatcher.sha256),binary:builtBinary,dispatcher:builtDispatcher};
   await stageFrozenRepoReleaseV1({cut,facts,source:join(retained,name),dispatcherSource:join(retained,dispatcherName),destination:dirname(binary),owner,leaseDirectory,control,...prior?{verification:{invocation,prior}}:{}});
   await recordReleaseInputsV1({root:cut.root,binary,receipt:join(dirname(binary),receiptName),sources:()=>fallbackInputSourcesV1(directory,[name,dispatcherName],cut.root),say:line=>console.log(line)});
  }finally{await rm(retained,{recursive:true,force:true});}
 };
 const identity=builtArtifactsIdentityV1(cut.root,["rust-toolchain.toml",".cargo/config.toml"]);
 const retainedIdentity=await shareReleaseArtifactsV1({kind:"native-repo",name:"repo-release",sourceClosure:cut.digest,identity,base:dirname(binary),artifacts:[name,receiptName,dispatcherName],executables:[name,dispatcherName],publication:{owner,leaseDirectory,control},context:fleetFetchContextV1(process.env,workspace),say:line=>console.log(line)},()=>runSealedPhaseV1(native?compileNative:compile,{signal:control.signal}),{check:()=>checkResourceLeaseControl(control)});
 checkResourceLeaseControl(control);
 const retained=await readBuiltArtifactsManifestV1(dirname(binary));
 await (await import("../🟢️green/🟦️.ts")).recordRetainedGreenContractsV1({cut,identity:retainedIdentity,binary,retained,signal:control.signal,remainingMs:()=>checkResourceLeaseControl(control)??Number.MAX_SAFE_INTEGER,selectNative:prior&&(async expected=>
  (await import("../🟢️green/🔬️observation/🟦️.ts")).selectOwnedNativeGreenContractReaderV1({prior,qualify:()=>retainedPriorRepoReleaseV1(prior),binary,expected,signal:control.signal},invocation,control))});
 checkResourceLeaseControl(control);
}
