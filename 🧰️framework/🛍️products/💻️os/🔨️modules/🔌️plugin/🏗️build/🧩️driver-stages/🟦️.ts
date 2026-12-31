import type {ArtifactPublicationOptions} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/📤️publication/🟦️.ts";
import {withManagedCheckoutCargoRegistrySourceV1} from "../../../../../🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/📥️dependencies/🟢️ready/💾️storage/🟦️.ts";
import {withPreparedPlaygroundProductsV1} from "../../../../../🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🤲️producer/📸️playground.ts";
import {retryArtifactCompilerTempfailV1} from "../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔁️tempfail/🟦️.ts";
import {checkResourceLeaseControl} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {withOrdinaryDescriptorLaneV1} from "../../../../../🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🏗️native-build/📸️ordinary-lane/🟦️.ts";
import {retryComponentPassWardenV1,runContainedComponentPassV1} from "../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧯️warden-retry/🟦️.ts";
import type {StageMemoryV1} from "../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🧮️stage-memory/🟦️.ts";
import {NativeBuildReserveShortfallV1,retryComponentBuildStorageV1,retryNativeBuildLaneStorageV1,type RetainedLedgerV1} from "../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/💾️storage-gate/🟦️.ts";
import {createCompilerRoomBuildV1,type CompilerRoomBuildV1} from "../../../../../🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/📏️capacity/⏳️room/🟦️.ts";
import {preparedBrowserCompletionEnabledV1,publishPreparedBrowserCompletionV1} from "./📸️plan/🏁️completion/🟦️.ts";
import {requireOwnedPlaygroundSourceCutRequestV1} from "../../../../../🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/📸️cut/🟦️.ts";
import {requirePreparedComponentFactoryRostersV1,requirePreparedVariantPluginsV1,type PreparedComponentCutV1} from "./📸️plan/✅️held/🟦️.ts";
import {componentSnapshotPlanV1} from "./📸️plan/🟦️.ts";
import {componentScansV1,describeComponentProductV1,keepComponentProductV1,lookupComponentProductV1,type ComponentBuildV1} from "../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/♻️component-product/🟦️.ts";
import {inputStoreV1} from "../../../../../../🔨️modules/🏃️process/📦️artifacts/♻️input-store/🟦️.ts";
import {variantCatalogEntriesV1} from "./📸️plan/🧩️prototype/🟦️.ts";
import {componentClosurePlanSourceV1,componentClosureRunV1,componentClosureStartV1,componentSnapshotLockScopeV1,componentsDescribePlanV1,componentsDescribeSummaryV1} from "./📸️plan/🧭️closure/🟦️.ts";
import {runSourceComponentPlanV1} from "./📸️plan/🎯️run-source.ts";
import {requireComponentSourceV1,requireComponentSourcePlanV1} from "./📸️plan/🧭️authority/🟦️.ts";
import {requireRetainedComponentFactoryClaimV1,requireRetainedComponentFactoryClaimRostersV1,requireMatchingRetainedFactoryDescriptorV1,type RetainedComponentClaimV1,type RetainedComponentFactoryClaimV1} from "./📸️plan/🔏️retained/🟦️.ts";
import {ensureNativeTranspileV1} from "../../🌐️browser-bundle/🏗️materialization/🦀️native-transpile/📜️script.ts";
import {checkDescriptorEmitterCapabilitiesV1,descriptorEmitterReleaseReplyExistsV1,ensureFreshDescriptorEmitterV1,ensureFreshPinnedDescriptorEmitterV1,ensurePinnedDescriptorEmitterV1,withCompilerStoreDescriptorEmitterV1,withDescriptorEmitterTaskV1,withDescriptorEmitterV1,requireRetainedReleaseDescriptorEmitterRequestV1,type RetainedReleaseDescriptorEmitterV1,type DescriptorEmitterV1} from "../../🖨️describe/🛠️emitter/🟦️.ts";
import {collectDescriptorEmitterReleaseHandoffsV1,createDescriptorEmitterReleaseJobV1,descriptorEmitterReleaseArtifactRequestV1} from "../../🖨️describe/🛠️emitter/🤝️release-handoff/🟦️.ts";
import{readNativeStorageReservationPolicyV1}from"../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🟦️.ts";
import {requireNativeStoragePathV1} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";
import type{CargoCompilerInputsPortV1}from"@semio-tech/process/artifacts/native-build/inputs";
import{DESCRIPTOR_EMITTER_MANIFEST_V1,descriptorEmitterCargoArgumentsV1,type DescriptorEmitterPinV1}from"../../🖨️describe/🛠️emitter/📋️contract/🟦️.ts";
import { availableParallelism } from "node:os";
import { captureOwnedCommandResultV1,OwnedCommandFailure,runOwnedCommand } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️owned-execution/🟦️.ts";
import { retireArtifactDirectoriesV1 } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/📤️publication/🟦️.ts";
import { machinePathV1 } from "../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import { RELEASE_PROVENANCE_COMPLETION_V1 } from "../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/📦️partial-provenance/🟦️.ts";
import { nativeBuildIndependentJobPlanV1 } from "../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/📋️prerequisites/🟦️.ts";
import { withoutJobserverEnvironmentV1 } from "../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎰️jobserver/🟦️.ts";
import {dirname} from "node:path";
import {beginAcceptedPhysicalCleanupV1,checkAcceptedPhysicalCleanupV1,readAcceptedPhysicalCleanupV1,withAcceptedPhysicalCleanupV1,withIssuedResourceOperationV1,requireIssuedResourceControlInvocationV1,scriptInvocationEnvironment,scriptResourceProcessEnvironmentV1,withRequestedIssuedResourceControlV1} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import type {ScriptInvocation} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { readNativeCallerAuthorityV1,sameCallerCheckoutV1 } from "../../../../../🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📦️artifacts/🟦️.ts";
import { withRepositoryCargoPassInputsV1, repositoryCargoSourceMemoV1, repositoryCargoCompilerInputsV1, repositoryCargoConsumptionV1, type CargoDependencyNetworkV1, componentPassPlanV1, nativeBuildPipelinePlanV1, prepareCargoWorkspaceInvocation } from "../../../../../🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/🦀️cargo/🟦️.ts";
import { repositoryCargoPreparationStorageV1, withRepositoryCargoPreparationV1 } from "../../../../../🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🛠️preparation/🟦️.ts";
import { relieveUnitCacheHeadroomV1, relieveUnitStorageV1, repositoryCachePartitionRootDataV1, retryAfterOutOfSpaceV1, withUnitPressureRecheckV1, withRepositoryCompilerStoreV1, withRepositoryComponentLaneV1, withCompilerWorkspaceSharedWriteV1, withCompilerWorkspaceStageWriteV1, withRepositoryCacheStoreV1 } from "../../../../../🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/💾️storage/🟦️.ts";
import {runtimeCatalogBuildInventoryV1} from "../../📇️registry/📖️catalog-view/🟦️.ts";
import { acquireQueuedResourceLease,requireMaterializedPathV1 } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import { compileUnitsForHostV1, describeCompileUnitsV1, planFleetJobsV1, readCompileUnitsHostV1, requireGrantedCompileUnitsV1, withCompilerCapacityConsumptionV1, type CompilerAdmissionControl } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts";
import { buildModeEnvironment, readBuildMode, type BuildMode } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎚️mode/🟦️.ts";
import { resolveLanguageV1 } from "../../../../../../📦️packages/🟦️typescript/⚙️runtime/🗣️language/🟦️.ts";
import { CATALOG_LANGUAGES_V1 } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/📖️catalog/🟦️.ts";
import { createHash,randomBytes } from "node:crypto";
import { existsSync, lstatSync, mkdirSync, readFileSync, rmSync, statSync } from "node:fs";
import type { ReleaseJobPhasesV1 } from "../../../../../../../🌎️hub/🏗️bootstrap/🧾️provenance/♻️phase-receipts/🕸️node-gate/🚀️release-jobs/🟦️.ts";
import { basename, isAbsolute, join,relative,resolve,sep } from "node:path";
import { nativeBuildGenerationKindV1, nativeBuildPassInputRequestsV1, nativeBuildSchedulerInputRequestV1, requireNativeBuildSchedulerCompatibilityV1, runNativeBuildDriverV1, type LinkedComponentV1, type NativeBuildOutcomeV1, type NativeBuildDriverOptionsV1, type NativeBuildStageContextV1, type NativeBuildStageV1 } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/🧩️component-pass/🟦️.ts";
import{graphRealisedWorkV1,nativeReleaseWorkUnitsV1,type NativeBuildGenerationKindV1,type NativeBuildGenerationV1,type NativeBuildJobV1,type NativeBuildPipelineV1,type NativeBuildPlanV1} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/🧩️component-pass/📋️contract/🟦️.ts";
import { componentBrowserProductsRootV1,factoryBrowserLayoutV1,optimizeComponentCoresV1,publishComponentBrowserV1, transpileComponentModulesV1, type ComponentModuleWorkV1, type TranspiledComponentV1, type OptimizedComponentV1 } from "../../🌐️browser-bundle/🏗️materialization/🚀️commands/🟦️.ts";
import { componentDeliverableV1, SHIPPED_COMPONENT_PROFILE, componentProfileV1, type ComponentReceiptV1 } from "../../🖨️describe/🏷️component-receipt/🟦️.ts";
import { componentSourcesV1, type ComponentSourcesV1 } from "../../🖨️describe/🏷️component-receipt/🌳️sources/🟦️.ts";
import { componentStageTargetV1, settleComponentDescriptorV1, type ComponentDescribeModeV1 } from "../../🖨️describe/🧩️component-stage/🟦️.ts";
import { withDescriptorPairWriteV1 } from "../../🖨️describe/🔒️pair-lease/🟦️.ts";
import type { SemanticDescriptorEmissionV1 } from "../../🖨️describe/🛂️descriptor-emission/🟦️.ts";
import {combineComponentDescriptorPairsV1} from "../../🖨️describe/🧩️merge/🧩️core/🟦️.ts";
import {DESCRIPTOR_JSON_FILENAME,DESCRIPTOR_PACK_FILENAME} from "../../🖨️describe/🏗️component-build/🟦️.ts";
import {CATALOG_DESCRIPTOR_MAX_BYTES} from "../../📇️registry/✅️catalog-verification/🟦️.ts";
import {readArtifactBytesV1} from "../../🌐️browser-bundle/📦️distribution/📋️inventory/🟦️.ts";


import {withComponentModelPublicationV1,describeComponentModelV1,publishComponentModelEvidenceV1,type PublishedComponentModelV1,type ComponentModelPublicationV1} from "../../📦️model/🟦️.ts";
import {captureComponentProductLeaseTaskV1} from "../../📦️model/🔒️lease-task/🟦️.ts";
import {componentStagePlanV1,runComponentDescribeV1,type ComponentStageFacetV1} from "./📋️contract/🟦️.ts";
import { playgroundClosureRootsV1, runtimeComponentClosure } from "../../../../../🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📇️inventory/🟨️.mjs";
import { holdOwnedRunSourceV1, holdRunSourceV1, type RunSourceV1 } from "../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🎯️run-source/🟦️.ts";
import { captureCheckoutSnapshotV1, readCheckoutSnapshotRowsV1, checkoutSnapshotOfV1, checkoutSnapshotOriginPathV1, checkoutSnapshotPathV1, forgetCheckoutSnapshotStepV1, holdCheckoutSnapshotV1, requireCheckoutSnapshotRootV1, type CheckoutSettlerV1 } from "../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import {settleSnapshotCargoLocksV1,stagedCargoLockEnsurerV1,type SnapshotLockEnsureV1} from "../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🔒️lock-settle/🟦️.ts";
import {cargoWorkspaceForManifest} from "../../../../../🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🟦️.ts";
import { isConcurrentEditV1 } from "../../../../../../🔨️modules/📁️filesystem/🧾️observation/🔁️churn/🟦️.ts";
import { stageFleetDecoratorV1, stageFleetEventTextV1 } from "../../../../../🦑️repo/🔨️modules/📚️library/⚡️caching/☁️stage-fleet/🟦️.ts";
import { describeComponentJobsV1, planComponentJobsV1 } from "../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🧵️job-slots/🟦️.ts";
import { fleetIdleSlotsV1, fleetLinkedSlotsV1 } from "../../../../../🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🚦️admission/🟦️.ts";
import { componentPassPeakV1, componentPeakProfilesV1 } from "./🪪️peak-profile/🟦️.ts";
import { offloadLinkerIdentityV1 } from "../../../../../🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🧰️toolchain/🟦️.ts";
import { componentFinalCratePeaksV1, readUnitHistoryV1, unitHistoryPathV1 } from "../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🟦️.ts";
import { lightSlotsHeldV1 } from "../../../../../🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🟦️.ts";

type ComponentBrowserStageOwnerV1=(work:ComponentModuleWorkV1,transpiled:TranspiledComponentV1,optimized:OptimizedComponentV1|null,receipt:ComponentReceiptV1,sources:ComponentSourcesV1)=>Promise<void>;
type ComponentDescribeStageOwnerV1=(context:NativeBuildStageContextV1,body:(emitter:DescriptorEmitterV1,control:CompilerAdmissionControl)=>Promise<void>,pairOwner?:string)=>Promise<void>;
type FactoryGroupV1=Awaited<ReturnType<typeof requirePreparedComponentFactoryRostersV1>>[number];
type FactoryMemberV1=Readonly<{group:FactoryGroupV1;shard:FactoryGroupV1["shards"][number]}>;

/** 🔏️ Verifies all held factory emissions against the exact source-cut descriptor pair. */
export async function verifyRetainedFactoryGroupV1(workspace:string,sourceRoot:string,invocation:ScriptInvocation,control:Parameters<typeof requireRetainedComponentFactoryClaimV1>[2],claim:RetainedComponentFactoryClaimV1,group:FactoryGroupV1,emissions:ReadonlyMap<string,Readonly<{jsonBytes:Uint8Array;packBytes:Uint8Array}>>):Promise<void>{
 const check=()=>{
  const source=requireRetainedComponentFactoryClaimV1(claim,invocation,control);
  const rosters=requireRetainedComponentFactoryClaimRostersV1(claim,invocation,control,new Set([group.plugin]));
  if(source.sourceRoot!==sourceRoot||rosters.length!==1||JSON.stringify(rosters[0])!==JSON.stringify(group))throw Error("Exact retained factory source and roster required");
 };
 check();control.signal.throwIfAborted();
 const manifest=resolve(sourceRoot,group.owner.manifest),relativeManifest=relative(sourceRoot,manifest);
 if(!relativeManifest||relativeManifest===".."||relativeManifest.startsWith(`..${sep}`)||isAbsolute(relativeManifest))throw Error("Factory owner must be inside retained source");
 const target=componentStageTargetV1(sourceRoot,manifest);
 if(target.pluginId!==group.plugin||target.packageName!==group.owner.name)throw Error("Exact retained factory owner required");
 const expected=new Set<string>(),pairs:Readonly<{jsonBytes:Uint8Array;packBytes:Uint8Array}>[]=[];
 for(const shard of group.shards){
  const key=resolve(workspace,shard.manifest),part=relative(workspace,key);
  if(!part||part===".."||part.startsWith(`..${sep}`)||isAbsolute(part)||expected.has(key))throw Error("Distinct factory manifests inside workspace required");
  expected.add(key);const pair=emissions.get(key);if(!pair)throw Error("Every retained factory emission required");pairs.push(pair);
 }
 if(emissions.size!==expected.size||[...emissions.keys()].some(key=>!expected.has(key)))throw Error("Exact retained factory emissions required");
 const rows=await readCheckoutSnapshotRowsV1(sourceRoot),jsonPath=join(target.ownerRoot,DESCRIPTOR_JSON_FILENAME),packPath=join(target.ownerRoot,DESCRIPTOR_PACK_FILENAME);
 const jsonKey=relative(sourceRoot,jsonPath).split(sep).join("/"),packKey=relative(sourceRoot,packPath).split(sep).join("/");
 if(!jsonKey||!packKey||jsonKey.startsWith("../")||packKey.startsWith("../")||isAbsolute(jsonKey)||isAbsolute(packKey))throw Error("Retained descriptor paths must be inside source");
 const jsonBytes=await readArtifactBytesV1(jsonPath,CATALOG_DESCRIPTOR_MAX_BYTES,control.signal),packBytes=await readArtifactBytesV1(packPath,CATALOG_DESCRIPTOR_MAX_BYTES,control.signal);
 if(rows.get(jsonKey)!==createHash("sha256").update(jsonBytes).digest("hex")||rows.get(packKey)!==createHash("sha256").update(packBytes).digest("hex"))throw Error("Retained descriptor bytes differ from source receipt");
 const combined=combineComponentDescriptorPairsV1({version:1,pluginId:group.plugin,packageId:target.packageId,mode:"release",shards:group.shards},pairs);
 requireMatchingRetainedFactoryDescriptorV1(combined,{jsonBytes,packBytes});check();control.signal.throwIfAborted();
}


/** 🧩️ The post-link stages of one shipped plugin or extension component inside a build driver, each holding one jobserver token and cached by content:
 * `describe` (the semantic descriptor exactly these bytes answer, verified against the committed pair) and `transpile` start the moment the component is
 * staged and run beside the rest of the compilation; `optimize` (`wasm-opt -Oz` per core) follows transpilation and verification of the linked compiler source closure; `probe` runs the assembled module's own
 * `describe()`; `publish` waits for the pass's provenance, writes the receipt bound to the Merkle root of the component's unit closure and publishes the
 * module; the `discard` finalizer then removes an assembled module no publish took and the stage work directory, whatever failed or was cancelled. A component
 * without a deployment directory is described and receipted only. `describeMode` `write` replaces a differing committed pair
 * (`components describe`) instead of refusing it. A plan's `stageAfter` adds the jobs of the same driver a stage
 * consumes (the descriptor emitter before `describe`, browser support before `browser`).
 * @see ../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🟦️.ts
 * @see ../../🖨️describe/🏷️component-receipt/🧬️schema/🔣️.json */
export function componentDriverStagesV1(repoRoot:string,invocation:ScriptInvocation,publisher:ComponentModelPublicationV1,facet:ComponentStageFacetV1,describeMode:ComponentDescribeModeV1,withDescribe:ComponentDescribeStageOwnerV1,withBrowser:ComponentBrowserStageOwnerV1,sourceRoot:string=repoRoot,preparedCut?:PreparedComponentCutV1,withCompletion?:(work:ComponentModuleWorkV1,model:PublishedComponentModelV1)=>Promise<void>,retainedClaim?:RetainedComponentClaimV1,retainedControl?:CompilerAdmissionControl,sourceTargets?:boolean,factory?:FactoryMemberV1,retainedFactoryClaim?:RetainedComponentFactoryClaimV1,recordFactoryEmission?:(manifest:string,emission:Readonly<{jsonBytes:Uint8Array;packBytes:Uint8Array}>)=>void,keepProduct?:(context:NativeBuildStageContextV1,component:LinkedComponentV1)=>Promise<void>):(component:LinkedComponentV1)=>readonly NativeBuildStageV1[]{
 if(retainedFactoryClaim!==undefined){if(preparedCut!==undefined||retainedClaim!==undefined||!factory||!retainedControl||!recordFactoryEmission||(facet!=="model"&&(facet!=="browser"||!withCompletion))||requireComponentSourceV1({retainedFactoryClaim},invocation,retainedControl)?.sourceRoot!==sourceRoot)throw Error("Exact retained factory stage authority required");}
 if(retainedClaim!==undefined){if(preparedCut!==undefined||facet!=="model"||!retainedControl||requireComponentSourceV1({retainedClaim},invocation,retainedControl)?.sourceRoot!==sourceRoot)throw Error("Exact retained model stage authority required");}
 return component=>{
  const snapshotTarget=sourceTargets===true||preparedCut!==undefined||retainedClaim!==undefined||retainedFactoryClaim!==undefined||readNativeCallerAuthorityV1(invocation.capabilities).sourceRoot!==repoRoot,targetRoot=snapshotTarget?sourceRoot:repoRoot,targetManifest=snapshotTarget?checkoutSnapshotPathV1({root:sourceRoot,origin:repoRoot},component.package.manifest):component.package.manifest,replaced=preparedCut&&retainedControl?requirePreparedVariantPluginsV1(preparedCut,invocation,retainedControl):[],target=componentStageTargetV1(targetRoot,targetManifest,replaced.find(plugin=>plugin.alternatePackage===component.package.name)),deliverable=Object.freeze({profile:componentProfileV1(component.pass.profile),directory:dirname(component.staged),wasm:component.staged,receipt:join(dirname(component.staged),"🧾️component.json")});
  let browserPublished=false,model:PublishedComponentModelV1|undefined,receipt:ComponentReceiptV1|undefined,sources:ComponentSourcesV1|undefined,transpiled:TranspiledComponentV1|undefined,optimized:OptimizedComponentV1|null=null,work:ComponentModuleWorkV1|undefined;
  const checkFactory=async(control:CompilerAdmissionControl)=>{if(!factory)return;const selected=new Set([target.pluginId]),groups=retainedFactoryClaim?requireRetainedComponentFactoryClaimRostersV1(retainedFactoryClaim,invocation,control,selected):preparedCut?await requirePreparedComponentFactoryRostersV1(preparedCut,invocation,control,selected):undefined;if(!groups)throw Error("Held factory cut required");const group=groups.find(row=>row.plugin===factory.group.plugin),shard=group?.shards.find(row=>row.manifest===target.cratePath+"/Cargo.toml"&&row.package===target.packageName);if(!shard||JSON.stringify(shard)!==JSON.stringify(factory.shard)||JSON.stringify(group)!==JSON.stringify(factory.group))throw Error("Exact held factory membership required");};
  const workOf=(control:CompilerAdmissionControl,cache:ComponentModuleWorkV1["cache"],root:string,environment:Readonly<Record<string,string|undefined>>,memory:StageMemoryV1):ComponentModuleWorkV1=>{if(!work){const directory=requireMaterializedPathV1(join(root,"w",target.packageName));rmSync(directory,{recursive:true,force:true});mkdirSync(directory,{recursive:true});work={invocation,repoRoot,target,deliverable,cache,work:directory,control,...preparedCut?{preparedCut}:{}};}work={...work,control,cache,environment,memory};return work;};
  const run:Readonly<Record<string,NativeBuildStageV1["run"]>>={
   describe:context=>withDescribe(context,async(emitter,control)=>{await checkFactory(control);const emission=await describeComponentModelV1(publisher,component,{...context,control},emitter);if(factory&&retainedFactoryClaim){await checkFactory(control);combineComponentDescriptorPairsV1({version:1,pluginId:target.pluginId,packageId:target.packageId,mode:"release",shards:[factory.shard]},[emission]);recordFactoryEmission!(component.package.manifest,emission);}else if(!factory){const drift=settleComponentDescriptorV1(targetRoot,target,deliverable,emission,describeMode);if(drift.length&&describeMode==="write")context.log(`[describe] ${target.pluginId}: rewrote ${drift.length} committed paths`);}},describeMode==="write"&&!factory?target.ownerRoot:undefined),
   model:async context=>{const provenance=await context.provenance();model=await publishComponentModelEvidenceV1(publisher,component,provenance);receipt=model.receipt;sources=componentSourcesV1(provenance.sources);},
   transpile:async context=>{transpiled=await transpileComponentModulesV1(workOf(context.control,context.cache,context.generation.root,context.environment,context.memory));},
   optimize:async context=>{await context.provenance();optimized=await optimizeComponentCoresV1(workOf(context.control,context.cache,context.generation.root,context.environment,context.memory),transpiled!,context.parallelism);},
   browser:async context=>{await checkFactory(context.control);if(!receipt||!sources||!transpiled)throw Error("Actual model and transpile must complete");await withBrowser(workOf(context.control,context.cache,context.generation.root,context.environment,context.memory),transpiled,optimized,receipt,sources);browserPublished=true;},
   complete:async context=>{await checkFactory(context.control);if(!receipt||facet==="browser"&&(target.directoryName!==undefined||factory!==undefined)&&!browserPublished)throw Error("Actual model and selected browser publication must complete");if(withCompletion){if(!model||!work)throw Error("Actual completed browser component required");await withCompletion({...work,control:context.control},model);}if(keepProduct)await keepProduct(context,component);},
   discard:async()=>{if(work)rmSync(work.work,{recursive:true,force:true});}
  };
  return componentStagePlanV1({version:1,facet},target.directoryName!==undefined||factory!==undefined).map(row=>Object.freeze({name:row.name,after:row.name==="model"?[...row.after,`provenance:${component.pass.id}`,RELEASE_PROVENANCE_COMPLETION_V1]:row.name==="optimize"?[...row.after,`provenance:${component.pass.id}`]:row.after,capacity:row.name==="optimize"?"parallel":row.name==="discard"?"cleanup":row.name==="model"||row.name==="complete"?"io":"single",run:run[row.name]!}));
 };
}

/** 🛠️ Finds the exact declared descriptor emitter job that this plan's describe stage consumes. */
function planEmitterJobV1(repoRoot:string,plan:NativeBuildPlanV1):NativeBuildJobV1|undefined{
 const emitterRoot=dirname(resolve(repoRoot,DESCRIPTOR_EMITTER_MANIFEST_V1));
 return plan.jobs?.find(job=>job.cwd===emitterRoot&&job.command[0]==="repo"&&job.command[1]==="./📜️script.ts"&&job.command[2]==="build"&&plan.stageAfter?.describe?.includes(`job:${job.id}`));
}

type DescriptorEmitterReleaseJobV1=ReturnType<typeof createDescriptorEmitterReleaseJobV1>;
type ComponentCargoLaneV1=Readonly<{freshLane?:boolean;minimumLaneFreeBytes?:number;retainedUnits?:RetainedLedgerV1}>;
type ComponentSnapshotSettlementV1=(ensure:SnapshotLockEnsureV1)=>CheckoutSettlerV1;

/** 🔒️ Limits snapshot lock reconciliation to the workspaces in the live and captured component plans. */
function componentSnapshotLockSettlementV1(repoRoot:string,pluginIds:ReadonlySet<string>,mode:BuildMode,livePlan:NativeBuildPlanV1|undefined,extraManifests:readonly string[]=[],onFallback?:Parameters<typeof componentSnapshotLockScopeV1>[0]["onFallback"]):ComponentSnapshotSettlementV1{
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
async function captureRepositoryComponentSnapshotV1(repoRoot:string,mode:BuildMode,options:Readonly<{invocation:ScriptInvocation;control:CompilerAdmissionControl;environment:Readonly<Record<string,string|undefined>>}>,request:Omit<Parameters<typeof captureCheckoutSnapshotV1>[0],"workspace"|"signal"|"settle">,settle?:ComponentSnapshotSettlementV1):Promise<string>{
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
function snapshotStepOwnerV1(environment:Readonly<Record<string,string|undefined>>):Readonly<{step:string|undefined;owner:number|undefined}>{
 const step=environment.SEMIO_SOURCE_SNAPSHOT_STEP??process.env.SEMIO_SOURCE_SNAPSHOT_STEP,ownerText=environment.SEMIO_SOURCE_SNAPSHOT_OWNER??process.env.SEMIO_SOURCE_SNAPSHOT_OWNER;
 return Object.freeze({step,owner:ownerText===undefined||!/^[1-9][0-9]*$/u.test(ownerText)?undefined:Number(ownerText)});
}

/** 📸️ Captures the one immutable managed checkout of the live tree that every compiling route of one dev run reads: the selected components and any extra Cargo manifests are prepared and lock-settled once, so models, emitter, transpile and renderer of the run share one source and concurrent live edits can never restart or invalidate their builds. A caller that already runs from a managed snapshot is held and returned as it is.
 * @see ../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🎯️run-source/🟦️.ts */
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

/** 📸️ Binds release builds and explicitly requested prototype builds to one immutable source generation. The Cargo passes, configuration, lockfile and provenance read the held checkout. Authority, leases, caches and committed descriptor pairs stay on the live root.
 * @see ../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts */
async function runRepositoryComponentDriverV1(repoRoot: string, mode: BuildMode, plan: NativeBuildPlanV1, options: Parameters<typeof runRepositoryComponentDriverRootedV1>[4] & Readonly<{snapshotSources?: true | string;snapshotSettle?:ComponentSnapshotSettlementV1;sourceProof?:Readonly<{root:string;digest:string}>}>): Promise<NativeBuildOutcomeV1> {
  options={...options,room:options.room??createCompilerRoomBuildV1()};
  const declared=readNativeCallerAuthorityV1(options.invocation.capabilities).sourceRoot,say=options.log??console.log;
  const run = (root: string, snapshotDigest?: string) => {
    const build = () => runRepositoryComponentDriverRootedV1(repoRoot, root, mode, plan, {...options, ...snapshotDigest === undefined ? {} : {snapshotDigest}});
    return options.preparedCut === undefined ? withPreparedPlaygroundProductsV1(repoRoot, options.invocation, options.control, build) : build();
  };
  if (mode !== "release" && !options.snapshotSources && declared === repoRoot) return run(repoRoot);
  const requested = typeof options.snapshotSources === "string" ? options.snapshotSources : undefined;
  if (declared !== repoRoot && requested !== undefined && requested !== declared) throw Error("Component snapshot must match the Original source root");
  if (requested !== undefined) {
    if (!checkoutSnapshotOfV1(requested, repoRoot)) throw Error("Retained component snapshot must be a managed checkout directory");
    let snapshot;
    try { snapshot = lstatSync(requested); }
    catch (error) {
      if (error instanceof Error && "code" in error && error.code === "ENOENT") throw Error(`Retained component snapshot is missing or retired: ${requested}`, { cause: error });
      throw error;
    }
    if (!snapshot.isDirectory()) throw Error("Retained component snapshot must be a managed checkout directory");
  }
  const {step,owner}=snapshotStepOwnerV1(options.environment);
  const root = requested ?? (declared!==repoRoot?declared:await captureRepositoryComponentSnapshotV1(repoRoot,mode,options,{onEvent:text=>say("[snapshot] "+text),...step!==undefined&&owner!==undefined?{step,owner}:{}},options.snapshotSettle));
  if(options.sourceProof!==undefined&&options.sourceProof.root!==root)throw Error("Exact proved component source required");
  if (requested !== undefined && options.sourceProof===undefined) await holdCheckoutSnapshotV1(repoRoot, basename(root));
  const proof = options.sourceProof??await requireCheckoutSnapshotRootV1(root, repoRoot);
  say(`[snapshot] source root ${root} digest ${proof.digest}`);
  try{
   if(requested!==undefined&&options.sourceProof===undefined&&options.preparedCut===undefined&&options.describeMode==="write")return await withManagedCheckoutCargoRegistrySourceV1(repoRoot,proof.digest,options.invocation,options.control,held=>{if(held.root!==root)throw Error("Exact managed component registry source required");return run(root,proof.digest);});
   return await run(root,proof.digest);
  }
  catch(error){
   if(step!==undefined&&(isConcurrentEditV1(error)||/lockfile|source snapshot/iu.test(error instanceof Error?error.message:String(error))))await forgetCheckoutSnapshotStepV1(repoRoot,step);
   throw error;
  }
}

function componentCompilerWorkspaceV1(invocation:ScriptInvocation,control:CompilerAdmissionControl,repoRoot:string):string {
  requireIssuedResourceControlInvocationV1(control,invocation);
  const authority=readNativeCallerAuthorityV1(invocation.capabilities);
  if(!sameCallerCheckoutV1(authority.original,repoRoot))throw Error("Actual component compiler workspace required");
  return repoRoot;
}

/** 🧹️ Retires completed, unheld descriptor handoffs before an ordinary release needs compiler space. */
async function collectOrdinaryDescriptorHandoffsV1(repoRoot:string,invocation:ScriptInvocation,control:CompilerAdmissionControl,report:(line:string)=>void):Promise<void>{
 checkResourceLeaseControl(control);
 try{
  const leases=machinePathV1(repoRoot,".cache/b/l/m/data");
  await withRepositoryCacheStoreV1(repoRoot,"products",invocation,control,async(store,phase)=>{
   await store.recheck();
   try{await collectDescriptorEmitterReleaseHandoffsV1(store.root,leases,phase);}finally{await store.recheck();}
  });
 }catch(error){checkResourceLeaseControl(control);report("[descriptor-emitter-handoff] collection unavailable: "+String(error instanceof Error?error.message:error));}
}

/** 🏪️ Runs one build driver over `plan` inside the repository's charged compiler store of `mode`, the one owner every component driver run goes through:
 * the store issues the native storage reservation, the configured Source boundary, the Cargo home, target and build directories and the stage cache root,
 * and the bounded registry custody of every pass manifest is held under the caller's own network grant BEFORE the compiler writer custody is taken, so the
 * driver acquires in ascending lock order (cargo registry rank 2, then the image writer rank 7) like every other Cargo flow. The writer custody is SHARED, like an
 * ordinary Cargo command: the pass only grows its own lanes, stage cache and run directories (each under its own build, store or product lease) plus content-addressed
 * outputs, so component builds and Cargo commands run side by side and only maintenance asks for the exclusive custody.
 * @see ../../../../../../🔨️modules/🏃️process/🔒️leases/🧭️order/🔣️policy.json
 * @see ../../../../../🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🟦️.ts
 * @see ../../../../../🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/📥️dependencies/🟦️.ts */
async function runRepositoryComponentDriverRootedV1(repoRoot: string, sourceRoot: string, mode: BuildMode, plan: NativeBuildPlanV1, options: Readonly<{ invocation:ScriptInvocation;room?:CompilerRoomBuildV1;snapshotDigest?:string;sourceTargets?:boolean;preparedCut?:PreparedComponentCutV1;retainedClaim?:RetainedComponentClaimV1;retainedFactoryClaim?:RetainedComponentFactoryClaimV1;retainedEmitter?:RetainedReleaseDescriptorEmitterV1;facet:ComponentStageFacetV1;describeMode:ComponentDescribeModeV1;network: CargoDependencyNetworkV1; control: CompilerAdmissionControl; environment: Readonly<Record<string, string | undefined>>; generation: NativeBuildGenerationKindV1; emitterHeld?:true; emitterPin?:DescriptorEmitterPinV1; releaseEmitter?:DescriptorEmitterReleaseJobV1; independentJobs?:true; serialPassFallback?:true; serialCompilerGrowth?:true; partialProvenance?:true; releaseWorkUnits?: number; consume?:NativeBuildDriverOptionsV1["consume"];maximumObservationBytes?:number;retainCompilationBytes?:number; jobEnvironment?: (job: NativeBuildJobV1, generation: NativeBuildGenerationV1) => Readonly<Record<string, string>>; log?: (line: string) => void }> & ComponentCargoLaneV1): Promise<NativeBuildOutcomeV1> {
  const room=options.room;
  if (!plan.passes.length) throw Error("Component build driver requires declared Cargo passes");
  const heldSource=requireComponentSourceV1(options,options.invocation,options.control);if(heldSource&&heldSource.sourceRoot!==sourceRoot)throw Error("Exact component source root required");
  const preparedVariant=options.preparedCut&&heldSource?requireOwnedPlaygroundSourceCutRequestV1(options.invocation,heldSource).variant:undefined;
  const toolRoot=readNativeCallerAuthorityV1(options.invocation.capabilities).codeRoot;
  const schedulerSource={cwd:sourceRoot,originCwd:repoRoot,...sourceRoot!==repoRoot&&!(heldSource&&resolve(toolRoot)===resolve(repoRoot))?{schedulerFromPreparedCut:true as const}:{}};
  requireNativeBuildSchedulerCompatibilityV1({...schedulerSource,environment:{...options.environment,SEMIO_BUILD_MODE:mode}});
  const source=Object.freeze({root:sourceRoot,origin:repoRoot}),toSource=(path:string):string=>checkoutSnapshotPathV1(source,path),toOrigin=(path:string):string=>checkoutSnapshotOriginPathV1(source,path);
  const sourcePlan:NativeBuildPlanV1=sourceRoot===repoRoot?plan:Object.freeze({...plan,passes:plan.passes.map(pass=>Object.freeze({...pass,manifest:toSource(pass.manifest),packages:pass.packages.map(row=>Object.freeze({...row,manifest:toSource(row.manifest)}))}))});
  const originOf=(component:LinkedComponentV1):LinkedComponentV1=>sourceRoot===repoRoot?component:Object.freeze({...component,pass:Object.freeze({...component.pass,manifest:toOrigin(component.pass.manifest),packages:component.pass.packages.map(row=>Object.freeze({...row,manifest:toOrigin(row.manifest)}))}),package:Object.freeze({...component.package,manifest:toOrigin(component.package.manifest)})});
  const snapshotTargets=options.sourceTargets===true||heldSource!==undefined||readNativeCallerAuthorityV1(options.invocation.capabilities).sourceRoot!==repoRoot;
  const replaced=options.preparedCut?requirePreparedVariantPluginsV1(options.preparedCut,options.invocation,options.control):[];
  const targets=plan.passes.flatMap(pass=>pass.packages.map(row=>snapshotTargets?componentStageTargetV1(sourceRoot,toSource(row.manifest),replaced.find(plugin=>plugin.alternatePackage===row.name)):componentStageTargetV1(repoRoot,row.manifest)));
  const factorySelection=new Set(targets.map(target=>target.pluginId)),factoryGroups=options.retainedFactoryClaim?requireRetainedComponentFactoryClaimRostersV1(options.retainedFactoryClaim,options.invocation,options.control,factorySelection):options.preparedCut&&options.facet==="browser"?await requirePreparedComponentFactoryRostersV1(options.preparedCut,options.invocation,options.control,factorySelection):[];
  if(factoryGroups.length&&((options.retainedFactoryClaim?mode!=="release"||plan.passes.flatMap(pass=>pass.packages).length!==factoryGroups.reduce((count,group)=>count+group.shards.length,0):factoryGroups.length!==1||mode!=="prototype"||plan.passes.length!==1||plan.passes[0]?.packages.length!==factoryGroups[0]!.shards.length)||(plan.jobs?.length??0)!==0||Object.values(plan.stageAfter??{}).some(rows=>rows.length)))throw Error("Independent authorized factory pass required");
  if(options.retainedFactoryClaim&&!factoryGroups.length)throw Error("Exact retained factory roster required");
  const factoryEmissions=new Map<string,Readonly<{jsonBytes:Uint8Array;packBytes:Uint8Array}>>(),factories=new Map<string,FactoryMemberV1>(),completedFactories=new Map<string,Readonly<{component:string;package:string;cratePath:string;apps:readonly string[];modelGeneration:string;browserPath:string;byteReceiptPath:string}>>();
  for(const group of factoryGroups)for(const shard of group.shards){const manifest=resolve(repoRoot,shard.manifest),target=targets.find(row=>resolve(repoRoot,row.cratePath,"Cargo.toml")===manifest&&row.packageName===shard.package);if(!target||factories.has(manifest))throw Error("The driver must include each held factory exactly once");factories.set(manifest,{group,shard});}
  if(mode==="release"&&!options.releaseEmitter)await collectOrdinaryDescriptorHandoffsV1(repoRoot,options.invocation,options.control,options.log??console.log);
  let selectedEmitterPin=options.emitterPin;
  if(selectedEmitterPin){
   if(mode!=="prototype"||options.emitterHeld||options.releaseEmitter||planEmitterJobV1(repoRoot,plan))throw Error("Published descriptor emitter selection requires an independent prototype component build");
   await ensurePinnedDescriptorEmitterV1(repoRoot,options.invocation,options.control,selectedEmitterPin);
  }else if(!options.retainedEmitter&&!options.emitterHeld&&!options.releaseEmitter&&!planEmitterJobV1(repoRoot,plan)){
   const ensure=async(lane?:Parameters<typeof ensureFreshPinnedDescriptorEmitterV1>[5])=>{
    if(mode==="prototype")selectedEmitterPin=await ensureFreshPinnedDescriptorEmitterV1(repoRoot,options.invocation,options.control,options.log,sourceRoot,lane);
    else await ensureFreshDescriptorEmitterV1(repoRoot,options.invocation,options.control,options.log,undefined,sourceRoot,lane);
   };
   if(options.snapshotDigest!==undefined)await withOrdinaryDescriptorLaneV1(repoRoot,sourceRoot,options.snapshotDigest,options.invocation,options.control,ensure);
   else await ensure();
  }
  if(options.facet==="browser"&&(factoryGroups.length>0||targets.some(target=>target.directoryName!==undefined))){const held=options.preparedCut?heldSource:undefined;if(held===undefined&&options.snapshotDigest!==undefined)await withOrdinaryDescriptorLaneV1(repoRoot,sourceRoot,options.snapshotDigest,options.invocation,options.control,lane=>ensureNativeTranspileV1(repoRoot,options.invocation,options.control,options.environment,sourceRoot,undefined,lane));else await ensureNativeTranspileV1(repoRoot,options.invocation,options.control,options.environment,sourceRoot,held);}
  const declarations=targets.map(target=>({manifest:snapshotTargets?toOrigin(target.manifestPath):target.manifestPath,intent:{version:1 as const,mode,pluginId:target.pluginId,cratePath:target.cratePath},packageId:target.packageId,packageName:target.packageName}));
  return withRepositoryCacheStoreV1(repoRoot,"dependencies",options.invocation,options.control,(_store,storePhase)=>{
   const environment=scriptInvocationEnvironment(options.invocation,options.environment);
   return withRepositoryCompilerStoreV1(repoRoot,mode,storePhase,environment,async(store,control)=>{
   const buildsEmitter=planEmitterJobV1(repoRoot,plan)!==undefined;
   if(!buildsEmitter&&!options.releaseEmitter)await checkDescriptorEmitterCapabilitiesV1(repoRoot,options.invocation,store,control,selectedEmitterPin,options.retainedEmitter?requireRetainedReleaseDescriptorEmitterRequestV1(options.retainedEmitter,options.invocation,control,sourceRoot):undefined);
   const withProductLeaseTask=captureComponentProductLeaseTaskV1();
   const jobAttempt:NativeBuildDriverOptionsV1["jobAttempt"]=(job,phase)=>{
    if(job.id!==options.releaseEmitter?.id)return;
    return options.releaseEmitter.attempt(phase,async request=>{
     if(!await descriptorEmitterReleaseReplyExistsV1(repoRoot,options.invocation,phase,request))return false;
     return withProductLeaseTask(()=>withCompilerStoreDescriptorEmitterV1(repoRoot,options.invocation,store,phase,emitter=>withDescriptorEmitterTaskV1(emitter,options.invocation,async()=>true),undefined,request));
    });
   };
   const leaseDirectory=readNativeStorageReservationPolicyV1(store.storage,store.control).leaseDirectory;
   const withDescribe:ComponentDescribeStageOwnerV1=(context,body,pairOwner)=>withProductLeaseTask(()=>
    withCompilerStoreDescriptorEmitterV1(repoRoot,options.invocation,store,context.control,async(emitter,reader)=>{
     if(options.retainedEmitter)requireRetainedReleaseDescriptorEmitterRequestV1(options.retainedEmitter,options.invocation,reader,sourceRoot);
      const write=()=>withCompilerWorkspaceStageWriteV1(store.storage,leaseDirectory,reader,writer=>body(emitter,writer));
      const result=await (pairOwner ? withDescriptorPairWriteV1(leaseDirectory,pairOwner,reader.signal,reader,write) : write());
     if(options.retainedEmitter)requireRetainedReleaseDescriptorEmitterRequestV1(options.retainedEmitter,options.invocation,reader,sourceRoot);return result;},selectedEmitterPin,options.retainedEmitter?requireRetainedReleaseDescriptorEmitterRequestV1(options.retainedEmitter,options.invocation,context.control,sourceRoot):options.releaseEmitter?.selected()));

   const withBrowserLeaseTask:ComponentBrowserStageOwnerV1=(work,transpiled,optimized,receipt,sources)=>withProductLeaseTask(()=>
    publishComponentBrowserV1(work,transpiled,optimized,receipt,sources,(phase,body)=>withCompilerWorkspaceStageWriteV1(store.storage,leaseDirectory,phase,writer=>{
     requireNativeStoragePathV1(store.storage.backing.root,work.work);
     requireNativeStoragePathV1(store.storage.backing.root,transpiled.directory);
     if(optimized!==null)requireNativeStoragePathV1(store.storage.backing.root,optimized.directory);
     return body(writer);
    })));

   return withRepositoryComponentLaneV1({storage:store.storage,root:store.root,sharedBuild:store.buildDirectory,workspace:repoRoot,sourceRoot,crates:declarations.map(row=>row.packageName),environment,control,policyControl:store.control,...(options.freshLane===true?{fresh:options.freshLane}:{}),...(options.minimumLaneFreeBytes===undefined?{}:{minimumFreeBytes:options.minimumLaneFreeBytes})},async lane=>{
   const {prepareRepositoryCargoSchedulerV1}=await import("../../../../../🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🧰️native-helpers/🟦️.ts");
   const scheduler=await prepareRepositoryCargoSchedulerV1(options.invocation,control,repoRoot,store,sourceRoot,undefined,{},{repeats:room});
   const retainedUnits:RetainedLedgerV1=options.retainedUnits??{attempt:undefined};
   let fleetLight=0;
   const serialCompilerGrowth=options.serialCompilerGrowth?(await import("../../../../../🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🟦️.ts")).createGrantGrowthPortV1({environment:store.environment}):undefined;
   const withCargoInputs=(control:CompilerAdmissionControl):CargoCompilerInputsPortV1=>(request,body)=>repositoryCargoCompilerInputsV1({repeats:room,workspace:repoRoot,sourceRoot,invocation:options.invocation,consumption:repositoryCargoConsumptionV1(request.arguments,resolve(request.manifest)===resolve(repoRoot,DESCRIPTOR_EMITTER_MANIFEST_V1)?"descriptor-emitter":"artifact"),network:options.network,control,storage:store.storage})(request,body);
   const peakProfiles=componentPeakProfilesV1(repoRoot,mode,plan.passes);
   const passInputs={workspace:repoRoot,sourceRoot,invocation:options.invocation,network:options.network,storage:store.storage},requestOptions=(control:CompilerAdmissionControl)=>({cwd:sourceRoot,build:lane.build,target:lane.target,environment:store.environment,control}),requests=(control:CompilerAdmissionControl)=>[...nativeBuildPassInputRequestsV1(sourcePlan,requestOptions(control)),nativeBuildSchedulerInputRequestV1({...requestOptions(control),...schedulerSource})];
   const language=resolveLanguageV1(CATALOG_LANGUAGES_V1,[],process.env).language,say=(line:string)=>(options.log??console.log)(line);
   const productStore=inputStoreV1(repoRoot),reusable=!factoryGroups.length&&options.retainedClaim===undefined&&options.retainedFactoryClaim===undefined;
   const productBuild=(packageName:string,manifest:string,target:string,profile:string,units:readonly string[]):ComponentBuildV1=>({package:packageName,manifest,target,profile,mode,toolchain:store.toolchain.digest,units,environment:{...store.environment,SEMIO_BUILD_MODE:mode}});
   const reuse:NonNullable<NativeBuildDriverOptionsV1["reuse"]>=async(pass,row,units)=>{const found=await lookupComponentProductV1(productStore,sourceRoot,productBuild(row.name,relative(sourceRoot,row.manifest),pass.target,pass.profile,units),control.signal);say(describeComponentProductV1(language,row.name,found));return found.hit?{wasm:found.wasm,provenance:found.provenance}:undefined;};
   const keepProduct=reusable?async(context:NativeBuildStageContextV1,component:LinkedComponentV1)=>{const compiled=await context.compiled();if(!compiled)return;try{say(describeComponentProductV1(language,component.package.name,await keepComponentProductV1(productStore,sourceRoot,productBuild(component.package.name,relative(repoRoot,component.package.manifest),component.pass.target,component.pass.profile,compiled.units),component.wasm,await context.provenance(),await componentScansV1(sourceRoot,compiled.scripts))));}catch(error){context.signal.throwIfAborted();say(`[component-product] ${component.package.name}: ${error instanceof Error?error.message:String(error)}`);}}:undefined;
   const buildStages=(linked:LinkedComponentV1,publisher:unknown)=>{
    const component=originOf(linked),factory=factories.get(resolve(component.package.manifest));
    const completion=factory&&(!options.retainedFactoryClaim||options.facet==="browser")?async(work:ComponentModuleWorkV1,model:PublishedComponentModelV1)=>{const layout=factoryBrowserLayoutV1(componentBrowserProductsRootV1(work),factory.shard.manifest),key=resolve(repoRoot,factory.shard.manifest);if(completedFactories.has(key))throw Error("Factory completion repeated");completedFactories.set(key,Object.freeze({component:factory.shard.component,package:factory.shard.package,cratePath:work.target.cratePath,apps:factory.shard.apps,modelGeneration:model.generation,browserPath:layout.directory,byteReceiptPath:join(layout.receiptDirectory,"receipt.json")}));}:options.preparedCut&&(mode==="prototype"||replaced.length>0)&&options.facet==="browser"&&((replaced.some(plugin=>plugin.alternatePackage===component.package.name)&&targets.some(target=>target.packageName===component.package.name&&target.directoryName!==undefined))||(targets[0]?.directoryName!==undefined&&preparedBrowserCompletionEnabledV1(preparedVariant??"",plan.passes.length,plan.passes[0]?.packages.length??0,plan.jobs?.length??0,Object.values(plan.stageAfter??{}).reduce((count,rows)=>count+rows.length,0))))?(work:ComponentModuleWorkV1,model:PublishedComponentModelV1)=>withProductLeaseTask(()=>withCompilerWorkspaceStageWriteV1(store.storage,leaseDirectory,work.control,writer=>publishPreparedBrowserCompletionV1({...work,control:writer},model,selectedEmitterPin))):undefined;
    return componentDriverStagesV1(repoRoot,options.invocation,publisher as ComponentModelPublicationV1,options.facet,options.describeMode,withDescribe,withBrowserLeaseTask,sourceRoot,options.preparedCut,completion,options.retainedClaim,control,options.sourceTargets,factory,options.retainedFactoryClaim,options.retainedFactoryClaim?(manifest,emission)=>{const key=resolve(manifest);if(factoryEmissions.has(key))throw Error("Factory emission repeated");factoryEmissions.set(key,emission);}:undefined,keepProduct)(component).map(stage=>stage.name==="describe"||stage.capacity==="cleanup"?stage:{...stage,run:(context:NativeBuildStageContextV1)=>withIssuedResourceOperationV1(context.control,()=>withCompilerWorkspaceSharedWriteV1(store.storage,leaseDirectory,context.control,()=>stage.run(context),{stageBytes:context.headroomBytes},{repeats:room}))});
   };
   const completeFactories=async(held:CompilerAdmissionControl)=>{
    if(!factoryGroups.length)return;
    if(options.retainedFactoryClaim){for(const group of factoryGroups){const pairs=new Map(group.shards.map(shard=>{const key=resolve(repoRoot,shard.manifest),value=factoryEmissions.get(key);if(!value)throw Error("Every retained factory emission required");if(options.facet==="browser"&&!completedFactories.has(key))throw Error("Every retained factory browser must complete");return [key,value] as const;}));await verifyRetainedFactoryGroupV1(repoRoot,sourceRoot,options.invocation,held,options.retainedFactoryClaim,group,pairs);}if(factoryEmissions.size!==factories.size)throw Error("Exact retained factory emissions required");return;}
    if(!options.preparedCut)throw Error("Held factory cut required");
    const actual=await requirePreparedComponentFactoryRostersV1(options.preparedCut,options.invocation,held,new Set(factoryGroups.map(group=>group.plugin)));if(JSON.stringify(actual)!==JSON.stringify(factoryGroups))throw Error("Factory plan changed before completion");
    const {publishPreparedBrowserGroupV1}=await import("./📸️plan/🏁️completion/🧩️members/📤️publication/🟦️.ts");
    for(const group of actual){const rootTarget=componentStageTargetV1(sourceRoot,join(sourceRoot,group.owner.manifest));if(rootTarget.directoryName===undefined||rootTarget.packageName!==group.owner.name||rootTarget.pluginId!==group.plugin)throw Error("Exact grouped owner deployment required");const members=group.shards.map(shard=>{const member=completedFactories.get(resolve(repoRoot,shard.manifest));if(!member)throw Error("Every grouped factory must complete");return member;});await withProductLeaseTask(()=>withCompilerWorkspaceStageWriteV1(store.storage,leaseDirectory,held,writer=>publishPreparedBrowserGroupV1({workspace:repoRoot,invocation:options.invocation,control:writer,preparedCut:options.preparedCut!,rootTarget,members})));}
   };
   const linkedSlots=(peakMegabytes:number,signal:AbortSignal)=>{
    const linker=offloadLinkerIdentityV1(store.toolchain.root);
    return linker===undefined?Promise.resolve(null):fleetLinkedSlotsV1(store.environment,{signal,peakMegabytes},{linker,target:"wasm32-wasip2"});
   };
   const phased=async<T>(body:(jobPhases:ReleaseJobPhasesV1|undefined)=>Promise<T>):Promise<T>=>retryNativeBuildLaneStorageV1(async()=>{
    if(mode!=="release"||!sourcePlan.jobs?.length)return body(undefined);
    const hub="../../../../../../../🌎️hub/🏗️bootstrap/🧾️provenance/♻️phase-receipts/",[{diskPhaseStoreV1},{releaseJobSourceDigestV1,withReleaseJobPhasesV1}]=await Promise.all([import(hub+"💾️disk-store/🟦️.ts"),import(hub+"🕸️node-gate/🚀️release-jobs/🟦️.ts")]),lockfile=resolve(repoRoot,"Cargo.lock");
    return withReleaseJobPhasesV1({jobs:sourcePlan.jobs,store:diskPhaseStoreV1(join(store.root,"components","job-phases")),generationId:`release:${store.toolchain.root}`,toolchain:store.toolchain.root,lockfileSha256:createHash("sha256").update(existsSync(lockfile)?readFileSync(lockfile):"").digest("hex"),sourceDigest:releaseJobSourceDigestV1(repoRoot),outputRoot:machinePathV1(repoRoot,".cache","b","p","m"),control:{cancelled:()=>control.signal.aborted}},body);
   },{signal:control.signal,laneDevice:()=>{try{return String(statSync(lane.build).dev);}catch{return undefined;}},recover:minimum=>lane.recoverStorage(minimum)});
   return phased(jobPhases=>retryComponentPassWardenV1(()=>retryArtifactCompilerTempfailV1(()=>retryAfterOutOfSpaceV1({store:store.root,language,report:say,retryable:error=>!(error instanceof NativeBuildReserveShortfallV1)},()=>withUnitPressureRecheckV1(()=>relieveUnitStorageV1(store.root,{environment:store.environment,language,report:say}),()=>runContainedComponentPassV1(control,control=>withRepositoryCargoPassInputsV1({...passInputs,control},requests(control),inputs=>runNativeBuildDriverV1({scheduler,storage:store.storage,sourceBoundary:store.sourceBoundary,sourceMemo:repositoryCargoSourceMemoV1(store),decorateStageCache:stageFleetDecoratorV1({workspaceRoot:repoRoot,environment:store.environment,report:event=>say(stageFleetEventTextV1(language,event))}),withCargoInputs:withCargoInputs(control),withPassInputs:(rows,body)=>withRepositoryCargoPassInputsV1({...passInputs,control:inputs},rows,body),plan:sourcePlan,growStorage:request=>lane.growStorage(request),...(options.snapshotDigest===undefined?{}:{retained:{ledger:retainedUnits,source:options.snapshotDigest,toolchain:store.toolchain.digest}}),serialCompilerGrowth,serialPassFallback:options.serialPassFallback,...(options.partialProvenance?{partialProvenance:true as const}:{}),...schedulerSource,compilerWorkspace:()=>componentCompilerWorkspaceV1(options.invocation,options.control,repoRoot),cacheRoot:join(store.root,"components"),shared:{target:lane.target,build:lane.build},generation:options.generation,leaseDirectory:leaseDirectory,environment:store.environment,control:inputs,withCapacity:(async compile=>{const language=resolveLanguageV1(CATALOG_LANGUAGES_V1,[],process.env).language,report=options.log??console.log;await relieveUnitStorageV1(store.root,{environment:store.environment,language,report:line=>report(line)});const units=await compileUnitsForHostV1({environment:store.environment,signal:inputs.signal}),waitStart=Date.now(),operation="component build";report(describeCompileUnitsV1(language,"planned",{operation,preferred:units.decision.preferred,minimum:units.decision.minimum,cores:units.host.cores,reason:units.decision.reason}));return withCompilerWorkspaceSharedWriteV1(store.storage,leaseDirectory,inputs,writer=>withCompilerCapacityConsumptionV1({request:units.request,directory:leaseDirectory,control:writer,environment:store.environment,...(options.independentJobs?{independentJobs:true as const}:{})},async(facts,held)=>{requireGrantedCompileUnitsV1(units.decision,facts.parallelism);report(describeCompileUnitsV1(language,"granted",{operation,granted:facts.parallelism,cores:units.host.cores,seconds:Math.round((Date.now()-waitStart)/1000)}));return withComponentModelPublicationV1({room,workspace:repoRoot,sourceRoot,invocation:options.invocation,preparedCut:options.preparedCut,retainedClaim:options.retainedClaim,retainedFactoryClaim:options.retainedFactoryClaim,storage:store.storage,storageControl:store.control,control:held,toolchain:store.toolchain,declarations,withProductLeaseTask},async publisher=>{completedFactories.clear();factoryEmissions.clear();const outcome=await compile(facts,held,publisher);await completeFactories(held);return outcome;});}),"compiler",{repeats:room});}) as NonNullable<NativeBuildDriverOptionsV1["withCapacity"]>,fleetJobs:async facts=>{const language=resolveLanguageV1(CATALOG_LANGUAGES_V1,[],process.env).language,report=options.log??console.log,host=await readCompileUnitsHostV1({environment:store.environment,signal:facts.signal}),idle=await fleetIdleSlotsV1(store.environment,{signal:facts.signal}),plan=planFleetJobsV1({local:facts.local,fleetIdle:idle,grantedMegabytes:host.grantedMegabytes,availableMegabytes:host.availableMegabytes,pressure:host.pressure,unitMegabytes:facts.unitMegabytes});fleetLight=plan.remote;report(describeCompileUnitsV1(language,"fleet",{operation:"component build",jobs:plan.jobs,local:plan.local,remote:plan.remote,idle:idle??0,reason:plan.reason}));return plan;},componentJobs:async facts=>{const language=resolveLanguageV1(CATALOG_LANGUAGES_V1,[],process.env).language,report=options.log??console.log,host=await readCompileUnitsHostV1({environment:store.environment,signal:facts.signal}),root=store.environment.SEMIO_UNIT_CACHE_ROOT,recorded=root===undefined?undefined:await readUnitHistoryV1(unitHistoryPathV1(join(store.root,"components"))).catch(()=>undefined);const peak=componentPassPeakV1({root,crates:facts.crates,profiles:peakProfiles,seeds:recorded===undefined?[]:componentFinalCratePeaksV1(recorded,peakProfiles.historyProfileOf)}),slots=await linkedSlots(peak,facts.signal),plan=planComponentJobsV1({local:1,fleetSlots:slots,availableMegabytes:host.availableMegabytes,pressure:host.pressure,unitMegabytes:facts.unitMegabytes});report(describeComponentJobsV1(language,{operation:"component build",jobs:plan.jobs,local:plan.local,remote:plan.remote,slots:slots??0,peak,reason:plan.reason}));return plan;},fleetSlots:async facts=>{const root=store.environment.SEMIO_UNIT_CACHE_ROOT,peak=componentPassPeakV1({root,crates:facts.crates,profiles:peakProfiles,seeds:[]});return linkedSlots(peak,facts.signal);},fleetRunning:()=>store.environment.SEMIO_UNIT_CACHE_ROOT?lightSlotsHeldV1(store.environment.SEMIO_UNIT_CACHE_ROOT,fleetLight):0,withStageWriter:(phase,write)=>withCompilerWorkspaceStageWriteV1(store.storage,leaseDirectory,phase,write),reclaimStorage:({needBytes})=>relieveUnitCacheHeadroomV1(store.storage,needBytes,undefined,{signal:inputs.signal,say:(line:string)=>(options.log??console.log)(line)}).then(()=>undefined),stages:buildStages,...(reusable?{reuse}:{}),...(options.consume?{consume:options.consume,maximumObservationBytes:options.maximumObservationBytes,retainCompilationBytes:options.retainCompilationBytes}:{}),...(options.jobEnvironment?{jobEnvironment:options.jobEnvironment}:{}),...(options.releaseEmitter?{jobAttempt}:{}),...(options.log?{log:options.log}:{}),...(jobPhases?{jobPhases}:{})}))))),{check:()=>checkResourceLeaseControl(control),signal:control.signal,report:say}),{signal:control.signal,report:say}));
   });
   },options.releaseWorkUnits ?? nativeReleaseWorkUnitsV1(plan),false,undefined,sourceRoot);
  });
}

/** 🚀️ Runs a product's whole release pipeline (`pipeline`, the `metadata.semio.release` of its release target) as one build driver in the compiler store of
 * the caller's build mode: one Cargo pass per component workspace restricted to `components` (every discovered component when omitted), the pipeline's
 * jobs with their owner policies, and the generation `SEMIO_NATIVE_BUILD_GENERATION` selects.
 * @see ../../../../../../../📜️script.ts
 * @see ../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/📦️site/📜️script.ts */
export async function buildReleasePipelineV1(repoRoot: string, declared: NativeBuildPipelineV1, options: Readonly<{ invocation:ScriptInvocation; components?: ReadonlySet<string>; facet:ComponentStageFacetV1; network: CargoDependencyNetworkV1; control: CompilerAdmissionControl }>): Promise<NativeBuildOutcomeV1> {
  requireIssuedResourceControlInvocationV1(options.control,options.invocation);
  const work=graphRealisedWorkV1(declared,options.components),pipeline=work.pipeline;
  if(work.idle)throw Error("Release pipeline leaves no work for the driver: every job and component pass is a graph task");
  const authority=readNativeCallerAuthorityV1(options.invocation.capabilities),mode=authority.original.buildMode;if(!sameCallerCheckoutV1(authority.original,repoRoot))throw Error("Actual component driver workspace required");
  const { plan, jobEnvironment } = nativeBuildPipelinePlanV1(repoRoot, pipeline, mode, work.components);
  const ordered=nativeBuildIndependentJobPlanV1(plan,availableParallelism());
  const emitter=mode==="release"?planEmitterJobV1(repoRoot,plan):undefined;
  const products=repositoryCachePartitionRootDataV1(repoRoot,"products"),leaseDirectory=machinePathV1(repoRoot,".cache/b/l/m/data");
  const releaseEmitter=emitter===undefined?undefined:createDescriptorEmitterReleaseJobV1(options.invocation,emitter.id,products,leaseDirectory,options.control);
  const run=async(control:CompilerAdmissionControl)=>{
   for(const job of ordered.before){
    await withRequestedIssuedResourceControlV1(control,0,async phase=>{
     const carried=releaseEmitter?.id===job.id?await releaseEmitter.attempt(phase,async request=>{
      if(!await descriptorEmitterReleaseReplyExistsV1(repoRoot,options.invocation,phase,request))return false;
      return withDescriptorEmitterV1(repoRoot,options.invocation,phase,emitter=>withDescriptorEmitterTaskV1(emitter,options.invocation,async()=>true),request);
     }):undefined;
     const environment=withoutJobserverEnvironmentV1({...job.environment,...jobEnvironment(job),...carried?.environment});
     delete environment.SEMIO_COMPILER_CAPACITY_HELD;
     delete environment.SEMIO_COMPILER_PARALLELISM;
     try{await runOwnedCommand(job.command[0]!,job.command.slice(1),job.cwd,job.id,0,{control:phase,signal:phase.signal,env:scriptResourceProcessEnvironmentV1(phase,environment),output:{maximumBytes:authority.transport.maximumBytes,maximumLines:authority.transport.maximumLines}});}
     catch(error){
      if(!carried||!(error instanceof OwnedCommandFailure)||error.outcome.status===null||await carried.settle(error.outcome.status)!==0)throw error;
      return;
     }
     await carried?.settle(0);
    });
   }
   return runRepositoryComponentDriverV1(repoRoot,mode,ordered.plan, { ...(options.facet==="browser"&&mode==="release"?{partialProvenance:true as const}:{}),...(ordered.independentJobs?{independentJobs:true as const}:{}), invocation:options.invocation,facet:options.facet,describeMode:mode==="release"?"verify":"local",network:options.network,control,environment:process.env,generation:nativeBuildGenerationKindV1(process.env),serialPassFallback:pipeline.serialPassFallback,releaseWorkUnits:nativeReleaseWorkUnitsV1(plan),jobEnvironment,...(releaseEmitter?{releaseEmitter}:{}) });
  };
  if(!releaseEmitter)return run(options.control);
  return withAcceptedPhysicalCleanupV1(options.control,{version:1,kind:"artifact-scratch",resource:"descriptor-emitter-release-handoff",reserveMilliseconds:5000},async(enrollment,control)=>{
   let value:NativeBuildOutcomeV1|undefined;
   const failures:unknown[]=[];
   try{await withRepositoryCacheStoreV1(repoRoot,"products",options.invocation,control,async(store,phase)=>{await store.recheck();await collectDescriptorEmitterReleaseHandoffsV1(store.root,leaseDirectory,phase);await store.recheck();});value=await run(control);}catch(error){failures.push(error);}
   try{
    await beginAcceptedPhysicalCleanupV1(enrollment);
    checkAcceptedPhysicalCleanupV1(enrollment);
    const requests=releaseEmitter.requests();
    const retired=await retireArtifactDirectoriesV1(requests.map(request=>descriptorEmitterReleaseArtifactRequestV1(products,request).path),{leaseDirectory,signal:readAcceptedPhysicalCleanupV1(enrollment).cleanupSignal});
    if(retired.held.length)throw Error("Release descriptor emitter handoff still has unjoined artifact custody");
   }catch(error){if(!failures.includes(error))failures.push(error);}finally{try{releaseEmitter.release();}catch(error){failures.push(error);}}
   if(failures.length>1)throw new AggregateError(failures,"Native release and descriptor emitter handoff retirement failed");
   if(failures.length)throw failures[0];
   return value!;
  });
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
 * @see ../../../../../🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🟦️.ts */
async function prepareComponentOwnersV1(repoRoot: string, plan: NativeBuildPlanV1|undefined, invocation: ScriptInvocation, environment: Readonly<Record<string, string | undefined>>, control: CompilerAdmissionControl, cargo:readonly Readonly<{manifest:string;arguments:readonly string[]}>[]=[]): Promise<void> {
  const storage = repositoryCargoPreparationStorageV1(repoRoot);
  await withRepositoryCargoPreparationV1(repoRoot,repoRoot,invocation,control,scriptInvocationEnvironment(invocation,environment),async(bounded,phase)=>{
    for (const pass of plan?.passes??[]) await prepareCargoWorkspaceInvocation(storage,repoRoot,componentOwnerPreparationArgumentsV1(pass),repoRoot,bounded,phase.leaseControl);
    for (const row of cargo) await prepareCargoWorkspaceInvocation(storage,repoRoot,["build","--manifest-path",row.manifest,...row.arguments],repoRoot,bounded,phase.leaseControl);
  });
}

/** 🌱️ Runs the normal selected owner preparations before a caller captures a source image. */
export async function prepareComponentCutCandidatesV1(repoRoot:string,pluginIds:ReadonlySet<string>,invocation:ScriptInvocation,control:CompilerAdmissionControl):Promise<void>{
  requireIssuedResourceControlInvocationV1(control,invocation);
  const authority=readNativeCallerAuthorityV1(invocation.capabilities),mode=authority.original.buildMode;
  if(!sameCallerCheckoutV1(authority.original,repoRoot)||!pluginIds.size)throw Error("Actual selected component preparation required");
  const plan=componentPassPlanV1(repoRoot,pluginIds,mode),environment=buildModeEnvironment(mode);
  await prepareComponentOwnersV1(repoRoot,plan,invocation,environment,control,componentDescriptorCargoOwnersV1(repoRoot,mode,true));
}

/** 🎯️ Builds exactly `pluginIds` — the closure one dev launch serves — through the one build driver over the warm stores: only the passes and packages of
 * those components, each streamed through its cached stages into the one plugin-modules root. A launch never pays for components it does not load.
 * @see ../../../🧑‍💻dev/♻️activation/🧰️preparation/🟦️.ts */
export async function buildComponentClosureV1(repoRoot: string, pluginIds: ReadonlySet<string>, options: Readonly<{invocation:ScriptInvocation;preparedCut?:PreparedComponentCutV1;retainedClaim?:RetainedComponentClaimV1;retainedFactoryClaim?:RetainedComponentFactoryClaimV1;retainedEmitter?:RetainedReleaseDescriptorEmitterV1;facet:ComponentStageFacetV1;network:CargoDependencyNetworkV1; control: CompilerAdmissionControl; emitterHeld?:true; serialCompilerGrowth?:true; emitterPin?:DescriptorEmitterPinV1; generation?:NativeBuildGenerationKindV1;snapshotSources?:true|string;consume?:NativeBuildDriverOptionsV1["consume"];maximumObservationBytes?:number;retainCompilationBytes?:number;log?: (line: string) => void }> & ComponentCargoLaneV1): Promise<NativeBuildOutcomeV1> {
  requireIssuedResourceControlInvocationV1(options.control,options.invocation);
  const authority=readNativeCallerAuthorityV1(options.invocation.capabilities),mode=authority.original.buildMode;if(!sameCallerCheckoutV1(authority.original,repoRoot))throw Error("Actual component driver workspace required");
  const cut=requireComponentSourceV1(options,options.invocation,options.control);
  const environment=buildModeEnvironment(mode),start=componentClosureStartV1({repoRoot,authoritySourceRoot:authority.sourceRoot,mode,facet:options.facet,retainedClaim:options.retainedClaim!==undefined||options.retainedFactoryClaim!==undefined,retainedFactoryClaim:options.retainedFactoryClaim!==undefined,retainedEmitter:options.retainedEmitter!==undefined,emitterHeld:options.emitterHeld===true,emitterPin:options.emitterPin!==undefined,...(cut===undefined?{}:{cutSourceRoot:cut.sourceRoot}),...(options.snapshotSources===undefined?{}:{snapshotSources:options.snapshotSources}),admitRetainedEmitter:()=>{if(options.retainedEmitter&&cut)requireRetainedReleaseDescriptorEmitterRequestV1(options.retainedEmitter,options.invocation,options.control,cut.sourceRoot);},managed:path=>checkoutSnapshotOfV1(path,repoRoot)&&lstatSync(path).isDirectory()});
  let sourceRoot=start.sourceRoot;
  if(start.prepareLive){
    const livePlan=componentPassPlanV1(repoRoot,pluginIds,mode);
    const owners=componentDescriptorCargoOwnersV1(repoRoot,mode,!options.emitterPin && !options.emitterHeld && !options.retainedEmitter);
    await prepareComponentOwnersV1(repoRoot,livePlan,options.invocation,environment,options.control,owners);
    if(start.capture){
      const {step,owner}=snapshotStepOwnerV1(environment);
      sourceRoot=await captureRepositoryComponentSnapshotV1(repoRoot,mode,{...options,environment},{onEvent:text=>(options.log??console.log)("[snapshot] "+text),...step!==undefined&&owner!==undefined?{step,owner}:{}},componentSnapshotLockSettlementV1(repoRoot,pluginIds,mode,livePlan,owners.map(row=>relative(repoRoot,row.manifest).split(sep).join("/"))));
    }
  }
  if(start.hold)await holdCheckoutSnapshotV1(repoRoot,basename(sourceRoot));
  const sourceProof=sourceRoot===repoRoot?undefined:{root:sourceRoot,...await requireCheckoutSnapshotRootV1(sourceRoot,repoRoot)};
  const planSource=componentClosurePlanSourceV1({repoRoot,sourceRoot,authority:cut!==undefined});
  const plan=planSource==="authority"?requireComponentSourcePlanV1(options,options.invocation,options.control,pluginIds)!:planSource==="snapshot"?componentSnapshotPlanV1(repoRoot,sourceRoot,pluginIds,mode):componentPassPlanV1(repoRoot,pluginIds,mode);
  const planned=componentClosureRunV1({repoRoot,authoritySourceRoot:authority.sourceRoot,mode,sourceRoot,...(options.snapshotSources===undefined?{}:{snapshotSources:options.snapshotSources}),retainedClaim:options.retainedClaim!==undefined||options.retainedFactoryClaim!==undefined,plan});
  const retainedUnits:RetainedLedgerV1={attempt:undefined};
  const room=createCompilerRoomBuildV1(),run=(control:CompilerAdmissionControl,minimumLaneFreeBytes=options.minimumLaneFreeBytes)=>runRepositoryComponentDriverV1(repoRoot,mode,plan, { room,retainedUnits,invocation:options.invocation,sourceTargets:planned.sourceTargets,...(!cut&&sourceProof?{sourceProof}:{}),retainedClaim:options.retainedClaim,retainedFactoryClaim:options.retainedFactoryClaim,retainedEmitter:options.retainedEmitter,facet:options.facet,describeMode:planned.describeMode,network: options.network, control, environment, generation:options.generation??"warm",serialCompilerGrowth:options.serialCompilerGrowth,snapshotSources:planned.snapshotSources,preparedCut:options.preparedCut,...(options.freshLane===true?{freshLane: options.freshLane}:{}),...(minimumLaneFreeBytes===undefined?{}:{minimumLaneFreeBytes}),...(options.emitterHeld?{emitterHeld:true as const}:{}),...(options.emitterPin?{emitterPin:options.emitterPin}:{}),...(options.consume?{consume:options.consume,maximumObservationBytes:options.maximumObservationBytes,retainCompilationBytes:options.retainCompilationBytes}:{}), ...(options.log ? { log: options.log } : {}) });
 return retryComponentBuildStorageV1(run,{control:options.control,recoverBacking:async()=>false});
}

/** 🧩️ Builds exactly one release pass as a graph task: the components of one Cargo workspace through the one build driver, each streamed through describe, transpile, `wasm-opt`, probe and module publication into the products store, which records the receipt the task declares. The generation is the one `SEMIO_NATIVE_BUILD_GENERATION` selects, as for the release driver, so a cold pass is requested the same way; the descriptor emitter, native transpiler and browser support are the outputs of the job tasks the pass target depends on. A pass that links fewer components than it names fails, so a drifted declaration never publishes a partial pass.
 * @see ../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🧬️schema/🔣️.json
 * @see ../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/📦️site/📦️release-jobs/🟦️.ts */
export async function buildComponentPassV1(repoRoot:string,pass:Readonly<{workspace:string;components:readonly string[]}>,options:Parameters<typeof buildComponentClosureV1>[2]):Promise<NativeBuildOutcomeV1>{
 const outcome=await buildComponentClosureV1(repoRoot,new Set(pass.components),{...options,generation:options.generation??nativeBuildGenerationKindV1(process.env)});
 if(outcome.failed.length||outcome.staged.length!==pass.components.length)throw Error(`Release pass ${pass.workspace} linked ${outcome.staged.length} of ${pass.components.length} components${outcome.failed.length?`, failed ${outcome.failed.map(row=>row.package).join(", ")}`:""}`);
 return outcome;
}

/** 🧭️ The components one playground variant loads: `boot` is the host closure a launch must serve before anything else (its app scope only), `full` is
 * every component the variant's session lists. */
export function playgroundComponentClosureV1(variant: string, scope: "boot" | "full", declared: readonly Readonly<{pluginId:string;dependencies:readonly string[]}>[] = []): ReadonlySet<string> {
  const row = runtimeCatalogBuildInventoryV1().playgrounds.find((target) => target.variant === variant);
  if (!row) throw new Error(`Unknown playground variant: ${variant}`);
  return new Set(runtimeComponentClosure(variantCatalogEntriesV1([...runtimeCatalogBuildInventoryV1().plugins, ...runtimeCatalogBuildInventoryV1().extensions], declared), playgroundClosureRootsV1(row, scope)) as readonly string[]);
}

/** 🎯️ The playground boot closure and one explicitly requested component closure. */
export function scopedPlaygroundComponentClosureV1(variant:string,component:string):ReadonlySet<string>{
  const inventory=runtimeCatalogBuildInventoryV1(),entries=[...inventory.plugins,...inventory.extensions];
  if(!entries.some(entry=>entry.pluginId===component))throw Error(`Unknown requested component: ${component}`);
  return new Set([...playgroundComponentClosureV1(variant,"boot"),...runtimeComponentClosure(entries,[{id:component}])]);
}

/** ✍️ `components describe <plugin-id…>|--all [--profile release|prototype]`: writes the committed semantic pairs from freshly built bytes. Shipped
 * bytes come from one build driver run over exactly the selected components, each described (writing a differing pair), receipted and materialized as it
 * links; iterate bytes are built and described one component at a time. */
export async function describeComponentsV1(repoRoot: string, invocation:ScriptInvocation, segments: readonly string[], control: CompilerAdmissionControl,network:CargoDependencyNetworkV1,onPublished?:ArtifactPublicationOptions["onPublished"]): Promise<void> {
  requireIssuedResourceControlInvocationV1(control,invocation);const authority=readNativeCallerAuthorityV1(invocation.capabilities),mode=authority.original.buildMode;
  const {facet,profile,selected,plan,emitterPin,minimumLaneFreeBytes,snapshotLockScoped,snapshotSources}=componentsDescribePlanV1({repoRoot,mode,sameCheckout:sameCallerCheckoutV1(authority.original,repoRoot),platform:process.platform,segments});
  const environment=buildModeEnvironment(mode),owners=componentDescriptorCargoOwnersV1(repoRoot,mode,typeof snapshotSources!=="string" && emitterPin===undefined);
  const outcome=await runComponentDescribeV1({version:1,facet},{
    support:async()=>{const {SupportScript}=await import("../../🌐️browser-bundle/🏗️materialization/🚀️commands/🟦️.ts");await new SupportScript(join(repoRoot,"🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️packages/🟦️typescript"),repoRoot,invocation).run([],onPublished);},
    ...(typeof snapshotSources === "string" ? {} : {prepare:()=>prepareComponentOwnersV1(repoRoot,plan,invocation,environment,control,owners)}),
    build:()=>runRepositoryComponentDriverV1(repoRoot,mode,plan,{invocation,facet,describeMode:"write",network,control,environment,generation:"warm",...(snapshotLockScoped&&selected?{snapshotSettle:componentSnapshotLockSettlementV1(repoRoot,selected,mode,plan,owners.map(row=>relative(repoRoot,row.manifest).split(sep).join("/")))}:{}),...(emitterPin===undefined?{}:{emitterPin}),...(minimumLaneFreeBytes===undefined?{}:{minimumLaneFreeBytes}),...(snapshotSources===undefined?{}:{snapshotSources})}),
  });
  console.log(componentsDescribeSummaryV1(outcome.staged.length,profile,outcome.report));
}
