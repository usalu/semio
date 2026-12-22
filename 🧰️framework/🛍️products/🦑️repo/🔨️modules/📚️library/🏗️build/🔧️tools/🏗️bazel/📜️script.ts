import {taskPlanningViewV1,type BuildTaskRequestV1} from "../../🧮️task-model/🟦️.ts";
import {withBuildOrchestrationTaskEnvironmentV1} from "../../📥️caller/📤️orchestration/🟦️.ts";
import{machinePathV1}from"../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import{isOpaqueSourcePathV1}from"../../📥️inputs/👻️opaque-source/🟨️.mjs";
import{sayBuildV1}from"../../📖️texts/🟦️.ts";
import {type BazelImplementationV1,type BazelRuntimeV1,type BazelTaskManifestV1,bazelBirthParametersAllowedV1,bazelCapturedImplementationV1,bazelTaskBaseEnvironmentV1,fileHash,initializeBazelControlTextV1,installBazelOrchestrationV1,issueBazelTaskEnvironmentV1,readBazelBirthFileV1,requireBazelImplementationV1,restoreBazelSnapshotV1,runBazelActionEntryV1,withBazelTaskCleanupV1} from "./🎬️executor/🟦️.ts";
import{createIssuedResourceControlV1,requireIssuedResourceControlInvocationV1,withRequestedIssuedResourceControlV1}from"../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {buildOrchestrationContextV1,buildOrchestrationDelegatesV1} from "../../📥️caller/📤️orchestration/🟨️.mjs";
import {startBazelRemoteCacheProxyV1} from "./🌐️remote-cache/🟦️.ts";
import {bazelWorkspaceReclaimV1,withBazelStorageV1,withExistingBazelStorageV1,requireBazelStorageV1,requireBazelSetupStorageV1,bazelCacheFlagsV1,bazelCacheLayoutV1,bazelModuleCatalogPathsV1,type BazelStorageV1,type BazelSetupStorageV1} from "./💾️storage/🟦️.ts";
import {availableParallelism,homedir,tmpdir,totalmem} from "node:os";
import {BAZEL_SESSION_POLICY_V1,bazelRepositoryContentsV1,bazelNestedServersV1,bazelServerOverrideV1,bazelSessionCommandV1,bazelSessionMessageV1,bazelSessionResourcesV1,bazelSessionStartupV1,bazelSessionWorkspaceV1,planBazelServersV1,withBazelSessionV1,type BazelServerPlanV1,type BazelSessionV1,type BazelSlotKindV1,type BazelSlotPortV1} from "./🧵️sessions/🟦️.ts";
import {bazelFreeBytesV1,bazelSlotPortV1,collectBazelPoolV1,collectBazelSessionsV1,readBazelServerPidV1,reapBazelServersV1,stopBazelServerV1,type BazelSlotDirectoriesV1} from "./🧵️sessions/🔌️port/🟦️.ts";
import {repositoryCachePartitionRootV1} from "../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🟦️.ts";
import {agentSessionAddressV1,currentAgentSessionV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🪪️agent-sessions/🟦️.ts";
import {createHash,randomUUID} from "node:crypto";
import {profileMarkV1,profilePhaseV1} from "../../⏱️profile/🟨️.mjs";

import {constants,existsSync} from "node:fs";
import {taskCoverageV1,taskCoverageReportV1,type TaskCoverageV1,type TaskCoverageReportV1} from "../../🏃️execution/🟦️.ts";
import targetCacheSchema from"../../🏃️execution/🧬️schema/💾️cache.json" with { type: "json" };
import {startToolV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧰️tools/🟦️.ts";
import componentSchema from"./🧬️schema/🔣️.json" with { type: "json" };const {ActionBirth:birthSchema,OutputSnapshot:snapshotSchema,ModuleSetup:moduleSchema,ImplementationPolicy:policySchema,Planner:plannerSchema,Implementation:implementationSchema,Manifest:manifestSchema,Runtime:runtimeSchema,CacheDecision:cacheDecisionSchema,UncachedReport:uncachedReportSchema}=componentSchema.definitions;
import {createServer,type Socket} from "node:net";
import {chmod,link,lstat,mkdir,open,readFile,readdir,readlink,realpath,rename,rm,stat,writeFile} from "node:fs/promises";
import {dirname,isAbsolute,join,relative,resolve,sep} from "node:path";
import { readBuildGraphV1, requireLiveBuildGraphV1, resolveBuildTargetV1 } from "../../🕸️graph/🟦️.ts"; import type { BuildGraphV1, BuildTargetV1 } from "../../🕸️graph/📋️model/🟦️.ts";
import type {BazelTaskPlanV1,BazelTaskV1} from "./📋️task-plan/🟦️.ts";
import {readTaskPlanHandoffV1,TaskPlanRefusalV1,taskPlanToBazelV1} from "../../🧭️invocation/🛰️plan/🧾️task-plan/🟦️.ts";
import {readReadinessDeclarationV1,resolveReadinessV1,watchReadinessV1,type ReadinessWatchV1} from "../../🟢️readiness/🟦️.ts";
import { buildExecutionArgumentsV1, issueBuildTaskEnvironmentV1 } from "../../📥️caller/🟦️.ts"; import type { NativeBuildCallerCapabilitiesV1 } from "../../📥️caller/📋️contract/🟦️.ts";
import {BAZEL_VERSION,prepareBazel} from "../../../⚡️caching/🚀️bootstrap/🛠️tools/🏗️bazel/📜️script.ts";
import {bazelCargoClassV1,bazelCargoToolchainDigestV1,BAZEL_CARGO_RULE_V1} from "./🦀️cargo/🟦️.ts";
import {bazelGoClassV1,bazelGoToolchainDigestV1} from "./🐹️go/🟦️.ts";
import {bazelNativeToolchainClassV1,bazelNativeToolchainDigestV1} from "./🧰️toolchains/🟦️.ts";
import {bazelBuildEventsFileV1,recordBazelBuildMetricsV1} from "./⚙️operations/🟦️.ts";
import {bazelEvidenceDirectoryV1,bazelEvidenceFlagsV1,writeBazelClosureEvidenceV1} from "./👁️evidence/🟦️.ts";
import {bazelFailureTailDirectoryV1,clearBazelFailureTailsV1,reportBazelFailureTailsV1,runBazelBatchWithChurnV1} from "./🪵️failure-tail/🟦️.ts";
import {BAZEL_HERMETIC_DEPENDENCIES,BAZEL_HERMETIC_MODULES_STARLARK,BAZEL_HERMETIC_RUNNER,BAZEL_HERMETIC_STARLARK,bazelBunStorePathV1,bazelHermeticModulesLabelV1,bazelHermeticModulesManifestV1,bazelHermeticPlanV1,type BazelHermeticPlanV1,bazelExecutionFlagsV1,bazelServiceFlagsV1,bazelExecutorCacheFlagsV1,bazelExecutionPlatformV1,bazelHermeticDecisionV1,bazelHermeticManifestV1,bazelRemoteExecutionV1,linkBazelToolchainsV1,prepareBazelBunV1,renderBazelExecutionBuildV1,type BazelExecutionPlanV1} from "./🏃️execution/🟦️.ts";
import {bazelPathClosureV1,bazelPlatformProfileV1,bazelPlatformRulesV1,type BazelPathClosureV1} from "./🌐️platform/🟦️.ts";
import {HERMETIC_SERVICES_V1,HERMETIC_TABLE_V1,hermeticServiceV1} from "../../🏃️execution/🔒️hermetic/🟦️.ts";
import {bazelOutputRootV1,bazelPathLawV1,linkBazelOutputRootV1} from "./📐️path-plan/🟦️.ts";
import {readNativeWindowsLongPathsEnabledV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/📁️directory/🪟️host/🟦️.ts";
import {bazelCommandPlanV1,bazelTaskReportOptionsV1} from "./🧭️commands/🟦️.ts";
import {bazelTestAttributesV1,bazelTestPlanV1,bazelTestWitnessV1,type BazelTestPlanV1} from "./🚦️test-classes/🟦️.ts";
import {bazelWitnessFilesOfPlanV1,bazelWitnessFilesV1,bazelWitnessPlanTextV1,readBazelWitnessPlanV1} from "./🚦️test-classes/🧾️witness/🟦️.ts";
import {bazelAffectedBuildV1,bazelAffectedExpressionV1,bazelAffectedProjectsFromOutputV1,bazelAffectedWorkspaceV1} from "./🎯️affected/🟦️.ts";
export {prepareBazel} from "../../../⚡️caching/🚀️bootstrap/🛠️tools/🏗️bazel/📜️script.ts";
import {acquireResourceLease,withResourceLeases,checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";

import {buildModesV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎚️mode/🟦️.ts";
import {captureOwnedCommandV1,runOwnedCommand} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";
import {advanceScriptInvocation,checkScriptInvocation,receiveScriptProcessInvocation,scriptInvocationEnvironment,readIssuedScriptProcessEnvelopeV1,type ScriptInvocation} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {validateJsonSchemaSubset} from "../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {selectedCargoResolutionDigests} from "../../📥️inputs/🔒️lock/📥️read/🟨️.mjs";
import {bazelClosureMarkerV1,bazelClosureMarkersForPlanV1,loadBazelClosuresV1,managedBazelClosureFetchV1,type BazelClosureFetchV1,type BazelClosureMarkerV1,type BazelClosuresV1} from "./🔗️closure/🟦️.ts";
import {bazelSourceSnapshotDirectoriesV1,bazelSourceSnapshotEntriesV1,bazelSourceSnapshotPlanFileV1,bazelSourceSnapshotPlanTextV1,captureBazelSourceSnapshotV1,readBazelSourceSnapshotPlanV1,readBazelSourceSnapshotV1,renderBazelSourceSnapshotV1} from "./📸️snapshot/🟦️.ts";
import {concurrentEditV1} from "../../../../../../../🔨️modules/📁️filesystem/🧾️observation/🔁️churn/🟦️.ts";
import {bazelActionClassV1,bazelScopeByIdV1,bazelScopeOfV1,bazelScopesFromEnvironmentV1} from "./🎬️scopes/🟦️.ts";
import {readWorldWitnessSwitchV1,renderWorldWitnessTextV1,worldEntryKindV1,worldWitnessEnvironmentV1,worldWitnessGitDigestV1,worldWitnessPreloadV1,worldWitnessV1,type WorldWitnessRecorderV1} from "../../🔭️witness/🟨️.mjs";
import {runBazelRuntimeCommandV1,type BazelCommandCapturerV1} from "./🌿️environment/🟦️.ts";
import {checkBazelRuntimeRowV1,measureBazelRuntimeRowV1} from "./🌿️environment/🔏️identity/🟦️.ts";
import {bazelActionEnvironmentV1,readBazelDeclaredEnvironmentV1,recordBazelDeclaredEnvironmentV1} from "./🌿️environment/🏃️action/🟦️.ts";
import {bazelPlanFilesV1,bazelPlanJobFreeV1,bazelPlanKeyV1,bazelPlanOutputsV1,checkBazelPlanReuseV1,compareBazelPlanOutputsV1,recordBazelPlanV1,removeBazelPlanRecordV1,takeBazelPlanCursorV1,type BazelPlanOutputV1,appendBazelPlanKeyPartsV1} from "./♻️plan-reuse/🟦️.ts";

const policy=componentSchema.definitions.Policy.const;
const inputExpansionPolicy=componentSchema.definitions.InputExpansionPolicy.const;
const bazelLimits=componentSchema.definitions.Limits.const,repositoryPathUnits=componentSchema.definitions.PathBudget.const.repositoryUnits;

import{attachBuildSourceClosureContentsV1,buildSourceClosureContentsV1,captureBuildSourceClosureV1,buildSourceClosureIdentityV1,buildSourceClosureTextV1,pinBuildSourceClosureV1,type BuildSourceScopeV1}from"../../📥️source/🔏️closure/🟦️.ts";
import{buildSourceClosureLoaderV1}from"../../📥️source/🔏️closure/🍞️bun/📜️file/🟦️.ts";
import{contentStoreDirectoryV1}from"../../🏛️sealed/🌳️state/🟦️.ts";
import sourceClosureSchema from "../../📥️source/🔏️closure/🧬️schema/🔣️.json" with {type:"json"};
import{buildSchedulingOverlayNameV1,splitBuildSourceClosureV1}from"../../📥️source/🔏️closure/🗓️scheduling/🟦️.ts";
import buildPolicy from "../../🔣️policy.json" with { type: "json" };
import {readWorkerPolicyV1,planWorkersV1,currentWorkerHostV1,workerActionKindV1,type WorkerActionKindV1} from "../../👷️workers/🟦️.ts";
import {bazelWorkerMnemonicV1,bazelWorkerSettingsV1} from "./👷️workers/🟦️.ts";
import {bazelGrantedWorkerHostV1,bazelHostPlanV1,bazelStartJobsV1,bazelHostResourceSettingsV1,bazelLiveHostJobsV1,bazelResourceSetsV1,createBazelActionWidthV1} from "./🌡️host-capacity/🟦️.ts";
import {BUILD_HOST_CAPACITY_POLICY_V1,createCapacityControlV1,upgradeBuildCapacityV1} from "../../🌡️host-capacity/🟦️.ts";
import {hostProfileV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🌡️host-capacity/🪞️profile/🟦️.ts";
import {attachHostCapacityProcessV1,hostCapacityDirectoryV1,readHostCapacityStatusV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🌡️host-capacity/🟦️.ts";
import {GlobV1} from "../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🌐️glob/🟦️.ts";
import {isMainModuleV1} from "../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🏁️main/🟦️.ts";
import {runtimeIdentityV1} from "../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🏷️identity/🟦️.ts";
import {resolveLanguageV1} from "../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🗣️language/🟦️.ts";
import {CATALOG_LANGUAGES_V1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/📖️catalog/🟦️.ts";
import {isRepoErrorV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/🚨️error/🟦️.ts";
import {bazelSourceUniverseV1,bazelUniversePrunesV1,type BazelSourceUniverseV1} from "./🌌️universe/🟦️.ts";
import {refuseBuildV1} from "../../📖️texts/🟦️.ts";
const workerPolicy=readWorkerPolicyV1(buildPolicy.workers);

export type BazelTaskRequestV1=BuildTaskRequestV1;
export type BazelUncachedReasonV1="continuous"|"declared"|"skipped"|"undeclared"|"unbounded"|"driver-owned"|"managed-output"|"side-effecting"|"live"|"aggregate"|"diagnostic"|"unclassified";
export interface BazelCacheDecisionV1{cache:boolean;reason?:BazelUncachedReasonV1}
export interface BazelUncachedReportV1{version:1;actions:number;cached:number;uncached:Record<string,number>;unbounded:{project:string;root:string;targets:{target:string;declared:"cache"|"class"}[]}[]}
export interface BazelActionWorkerV1{kind:"test"|"check"|"generate"|"build"|"script"|"service";mnemonic:string;multiplex:boolean}
export interface BazelActionV1{id:string;label:string;kind:"task"|"noop"|"launch"|"hermetic"|"test";restore:string[];cache:BazelCacheDecisionV1;worker?:BazelActionWorkerV1;exclusive?:true;hermeticClass?:string;service?:true;modules?:string;test?:BazelTestPlanV1}
const hash=(value:string|Uint8Array)=>createHash("sha256").update(value).digest("hex"),slash=(value:string)=>value.split(sep).join("/");
export const BAZEL_MODULE='module(name = "semio_tasks", version = "0.0.0")\n';
if(validateJsonSchemaSubset(policySchema,policy).length)throw new Error("Bazel implementation policy refused");
const actions=componentSchema.definitions.Actions.const,sourceLabel=new RegExp(actions.sources.label),aliasRule=actions.sources.alias,fingerprintPlanSchema=componentSchema.definitions.FingerprintPlan;
if(validateJsonSchemaSubset(componentSchema.definitions.ActionPolicy,actions).length)throw new Error("Bazel action policy refused");

/** 🛠️ Prepares Bazel's fixed embedded module catalog once for every cold task selection. */
export async function prepareBazelModulesV1(root:string,bazel:string,invocation:ScriptInvocation,storage:BazelSetupStorageV1,phaseControl:ResourceLeaseControl):Promise<{lock:string;repository:string}>{
 requireIssuedResourceControlInvocationV1(phaseControl,invocation);checkResourceLeaseControl(phaseControl);await requireBazelSetupStorageV1(root,storage);checkResourceLeaseControl(phaseControl);checkScriptInvocation(invocation);const environment=issueBuildTaskEnvironmentV1(root,invocation,{kind:"noop"},[],storage.dependencies.environment),offline=environment.CARGO_NET_OFFLINE==="true",identity=hash(JSON.stringify({version:1,bazel:BAZEL_VERSION,platform:process.platform,arch:process.arch,module:BAZEL_MODULE})),{directory,workspace,repository,lockPath,receiptPath,blobs}=bazelModuleCatalogPathsV1(storage.paths.modules,identity,process.platform);
 const read=async()=>{try{const receipt=JSON.parse(await readFile(receiptPath,"utf8"));if(validateJsonSchemaSubset(moduleSchema,receipt).length||receipt.identity!==identity)throw new Error("Invalid Bazel module setup receipt");const lock=await readFile(lockPath,"utf8");if(hash(lock)!==receipt.lockSha256)throw new Error("Bazel module lock checksum changed");for(const digest of receipt.blobs){checkScriptInvocation(invocation);if(await fileHash(join(blobs,digest,"file"),invocation.control.signal)!==digest)throw new Error("Bazel module repository checksum changed");}return{lock,repository};}catch(error){if(invocation.control.signal.aborted)throw error;return undefined;}};
 return withResourceLeases({directory:machinePathV1(root,".cache/b/l/m/data"),signal:phaseControl.signal,control:phaseControl,resources:[{resource:"bazel-modules-"+identity,mode:"exclusive"}]},async()=>{const ready=await read();if(ready)return ready;if(offline)throw new Error("Pinned Bazel module setup is not prepared for the original offline invocation");await mkdir(workspace,{recursive:true});await writeChanged(join(workspace,"MODULE.bazel"),BAZEL_MODULE);await writeChanged(join(workspace,"BUILD.bazel"),'load(":setup.bzl", "setup")\nsetup(name="setup")\n');await writeChanged(join(workspace,"setup.bzl"),'def _impl(ctx):\n    output=ctx.actions.declare_file("ready.txt")\n    ctx.actions.write(output,"ready")\n    return [DefaultInfo(files=depset([output]))]\nsetup=rule(implementation=_impl)\n');
  sayBuildV1("bazel.catalogPreparing");await withRequestedIssuedResourceControlV1(phaseControl,policy.moduleSetupMilliseconds,control=>runOwnedCommand(bazel,["--batch",`--output_base=${join(directory,"base")}`,`--install_base=${join(storage.paths.install,BAZEL_VERSION,process.platform+"-"+process.arch)}`,"--nosystem_rc","--nohome_rc","--noworkspace_rc","build","//:setup","--incompatible_autoload_externally=","--lockfile_mode=update",`--repository_cache=${repository}`,"--http_connector_attempts=2","--experimental_repository_downloader_retries=0"],workspace,"bazel:module-setup",0,{control,deadline:control,signal:control.signal,env:{...environment,...bazelPlatformRulesV1(process.platform).environment}}));
  const lock=await readFile(lockPath,"utf8"),files=(await readdir(blobs)).filter(value=>/^[a-f0-9]{64}$/u.test(value)).sort();await writeChanged(receiptPath,JSON.stringify({version:1,identity,lockSha256:hash(lock),blobs:files}));const prepared=await read();if(!prepared)throw new Error("Bazel fixed module setup validation failed");console.log(`[bazel] fixed module catalog ready blobs=${files.length}`);return prepared;
 });
}

/** 🔨️ Tells whether a name is a compiler mode: prototype and release are one invocation axis that every target admits, whether or not it declares them as configurations. */
function bazelBuildModeAxisV1(name:string|undefined):name is "prototype"|"release"{
 return name!==undefined&&(buildModesV1() as readonly string[]).includes(name);
}

/** 🎚️ Tells whether a target declares no configurations at all, so that the compiler mode is its only configuration; a target that declares some keeps Nx's rule that an undeclared one falls back to its default. */
function bazelModeOnlyV1(target:BuildTargetV1):boolean{
 return target.configurations===undefined||Object.keys(target.configurations).length===0;
}

/** 🧭️ Resolves task identity and its configuration without implementation-specific parsing; a declared configuration or a compiler mode selects the task's configuration. */
function taskIdentity(graph:BuildGraphV1,value:string,configuration?:string):{id:string;project:string;target:string;configuration?:string}{
 const parts=value.split(":"),project=parts[0]!,target=parts[1]!,definition=graph.projects[project]?.targets[target];
 if(parts.length<2||parts.length>3||!definition)throw new Error(`Unknown build task: ${value}`);
 const admitted=(name:string|undefined):name is string=>name!==undefined&&(bazelModeOnlyV1(definition)&&bazelBuildModeAxisV1(name)||definition.configurations!==undefined&&Object.hasOwn(definition.configurations,name));
 const requested=parts[2]??configuration,selected=admitted(requested)?requested:definition.defaultConfiguration as string|undefined,chosen=admitted(selected)?selected:undefined;
 if(parts[2]&&!admitted(parts[2]))throw new Error(`Unknown build configuration: ${value}\nUnbekannte Build-Konfiguration: ${value}`);
 return {project,target,...(chosen?{configuration:chosen}:{}),id:`${project}:${target}${chosen?":"+chosen:""}`};
}

/** 🪪️ Binds a task request to the mode of the original caller, so every planned task of every target carries the mode in its id, label and workspace. */
export function bazelAuthorizedRequestV1(request:BazelTaskRequestV1,invocation:ScriptInvocation):BazelTaskRequestV1{
 const mode=(readIssuedScriptProcessEnvelopeV1(invocation).capabilities as {buildMode?:string}).buildMode;
 return bazelBuildModeAxisV1(mode)?{...request,authority:mode}:request;
}

/** 🚦️ Refuses at plan time a task whose mode disagrees with the original caller or with the mode its target is fixed to. */
export function requireBazelModeAdmissionV1(id:string,configuration:string|undefined,target:BuildTargetV1,authority:string|undefined):void{
 if(!bazelBuildModeAxisV1(configuration))return;
 const fixed=(target.metadata as {semio?:{buildMode?:{fixed?:string}}}|undefined)?.semio?.buildMode?.fixed;
 if(authority!==undefined&&configuration!==authority)throw new Error(`Conflicting build modes: task ${id} selects ${configuration}, the original caller selects ${authority}\nWidersprüchliche Build-Modi: Task ${id} wählt ${configuration}, der ursprüngliche Aufrufer wählt ${authority}`);
 if(fixed!==undefined&&fixed!==configuration)throw new Error(`Conflicting build modes: task ${id} is fixed to ${fixed} but the invocation selects ${configuration}; select ${fixed} or another target\nWidersprüchliche Build-Modi: Task ${id} ist fest auf ${fixed}, die Auswahl ist aber ${configuration}; wähle ${fixed} oder ein anderes Target`);
}

/** 🎯️ Resolves a target for one configuration; a compiler mode of a target without configurations only exports the mode to the task environment. */
export function bazelTargetV1(target:BuildTargetV1,configuration?:string):BuildTargetV1{
 if(bazelBuildModeAxisV1(configuration)&&bazelModeOnlyV1(target))return {...target,execution:{...target.execution,env:{...target.execution.env,SEMIO_BUILD_MODE:configuration}}};
 return resolveBuildTargetV1(target,configuration);
}

/** 🧷 Refuses a declared task dependency whose project or target is absent from the graph, naming the depending task, the declaration and the missing half. */
export function requireBazelDependencyV1(graph:BuildGraphV1,owner:string,dependency:string):void{
 const[project,target]=dependency.split(":");
 if(!graph.projects[project!])throw new Error(`Unknown build task dependency: ${owner} depends on ${dependency}, but project ${project} is not in the build graph`);
 if(!graph.projects[project!]!.targets[target??""])throw new Error(`Unknown build task dependency: ${owner} depends on ${dependency}, but project ${project} defines no target ${target}`);
}

/** 🔎️ Lists every qualified task dependency, in base targets and configurations alike, that names an absent project or target, so owners fix them in one pass instead of one refusal at a time. */
export function bazelDanglingDependenciesV1(graph:BuildGraphV1):{task:string;dependency:string;missing:"project"|"target"}[]{
 const found=new Map<string,{task:string;dependency:string;missing:"project"|"target"}>();
 for(const[project,owner]of Object.entries(graph.projects))for(const[target,definition]of Object.entries(owner.targets))for(const row of [definition,...Object.values(definition.configurations??{})])for(const entry of (row as {dependsOn?:BuildTargetV1["dependsOn"]}).dependsOn??[]){
  const dependency=(typeof entry==="string"?entry:entry.target).replace(/^\^/u,"");if(!dependency.includes(":"))continue;
  const[name,goal]=dependency.split(":"),missing=!graph.projects[name!]?"project":!graph.projects[name!]!.targets[goal??""]?"target":undefined;
  if(missing)found.set(project+":"+target+"\0"+dependency,{task:project+":"+target,dependency,missing});
 }
 return [...found.values()].sort((left,right)=>left.task<right.task?-1:left.task>right.task?1:left.dependency<right.dependency?-1:left.dependency>right.dependency?1:0);
}

/** 🕸️ Projects exact portable dependency identities before Bazel sees any actions. */
export function planBazelTasksV1(graph:BuildGraphV1,request:BazelTaskRequestV1):BazelTaskPlanV1{
 graph=taskPlanningViewV1(graph,request);
 const tasks:Record<string,BazelTaskV1>={},visiting=new Set<string>(),selected:string[]=[],explicit=new Set(request.tasks.map(value=>taskIdentity(graph,value,request.configuration??request.authority).id)),projectDependencies=new Map<string,string[]>(),matchedTargets=new Map<string,string[]>(),targetNames=[...new Set(Object.values(graph.projects).flatMap(project=>Object.keys(project.targets)))];
 for(const edge of graph.dependencies)if(graph.projects[edge.target]){const dependencies=projectDependencies.get(edge.source)??[];dependencies.push(edge.target);projectDependencies.set(edge.source,dependencies);}
 const include=(value:string,args:string[],configuration?:string):string=>{
  const identity=taskIdentity(graph,value,configuration),{id,project,target}=identity,inherited=value.split(":")[2]??configuration??identity.configuration;
  if(visiting.has(id))throw new Error(`Build task dependency cycle: ${[...visiting,id].join(" -> ")}`);
  if(tasks[id])return id;
  requireBazelModeAdmissionV1(id,identity.configuration,graph.projects[project]!.targets[target]!,request.authority);
  if(explicit.has(id))args=request.args??[];
  visiting.add(id);const owner=graph.projects[project]!,definition=bazelTargetV1(owner.targets[target]!,identity.configuration),dependencies=new Set<string>();
  for(const dependency of definition.dependsOn??[]){
   const specification=typeof dependency==="string"?{target:dependency}:dependency,pattern=specification.target,fromDependencies=pattern.startsWith("^")||specification.projects==="dependencies"||specification.dependencies===true,operation=pattern.replace(/^\^/u,""),forwarded=specification.params==="forward"?args:[];
   const add=(value:string)=>{if(request.excludeDependencies&&!graph.projects[value.split(":")[0]!])return;requireBazelDependencyV1(graph,id,value);const dependency=taskIdentity(graph,value,inherited).id;if(dependency!==id&&(!request.excludeDependencies||explicit.has(dependency)))dependencies.add(include(value,forwarded,inherited));};
   if(operation.includes(":")){add(operation);continue;}
   const projects=specification.projects===undefined||specification.projects==="self"?[project]:typeof specification.projects==="string"?[specification.projects]:specification.projects;
   let operations=matchedTargets.get(operation);if(!operations){const matcher=new GlobV1(operation);operations=targetNames.filter(name=>matcher.match(name));matchedTargets.set(operation,operations);}
   for(const name of operations){
    if(fromDependencies){const seen=new Set<string>(),pending=[...projectDependencies.get(project)??[]];while(pending.length){const candidate=pending.pop()!;if(seen.has(candidate))continue;seen.add(candidate);if(graph.projects[candidate]!.targets[name])add(`${candidate}:${name}`);else pending.push(...projectDependencies.get(candidate)??[]);}}
    else for(const candidate of Object.keys(graph.projects).filter(name=>projects.some(pattern=>!pattern.startsWith("!")&&new GlobV1(pattern).match(name))&&!projects.some(pattern=>pattern.startsWith("!")&&new GlobV1(pattern.slice(1)).match(name))))if(graph.projects[candidate]!.targets[name])add(`${candidate}:${name}`);
   }
  }
  tasks[id]={...identity,label:`t_${hash(id).slice(0,16)}`,dependencies:[...dependencies].sort(),args:[...args],definition,root:owner.root};visiting.delete(id);return id;
 };
 for(const value of request.tasks)selected.push(include(value,request.args??[],request.configuration??request.authority));
 if(!selected.length)throw new Error("Bazel requires at least one selected build task");
 return {version:1,tasks,selected:[...new Set(selected)]};
}

/** 🧾️ The plan the Bazel executor runs: the task plan the native planner handed over from the sealed generation (verified, and only for tasks the graph still holds), otherwise the plan of {@link planBazelTasksV1}. */
export function bazelTaskPlanOfV1(graph:BuildGraphV1,request:BazelTaskRequestV1,environment:Readonly<Record<string,string|undefined>>=process.env):BazelTaskPlanV1{
 const handed=readTaskPlanHandoffV1(environment);
 if(handed===undefined||handed.tool!=="bazel")return planBazelTasksV1(graph,request);
 for(const [id,task] of Object.entries(handed.tasks))if(!graph.projects[task.project]?.targets[task.target])throw new TaskPlanRefusalV1("unknown-task",id);
 return taskPlanToBazelV1(handed,{definition:(project,target,configuration)=>bazelTargetV1(graph.projects[project]!.targets[target]!,configuration),label:id=>`t_${hash(id).slice(0,16)}`}) as BazelTaskPlanV1;
}

/** 🧵️ Hashes followed source content with finite directory admission and cycle identity. */
export async function bazelSourceIdentityV1(path:string,signal:AbortSignal):Promise<string>{
 const active=new Set<string>();let visited=0;
 const visit=async(path:string,depth:number):Promise<string>=>{
  signal.throwIfAborted();if(depth>bazelLimits.sourceIdentityDepth||++visited>bazelLimits.sourceIdentityEntries)throw new Error("Bazel source identity exceeds its bounded traversal");
  let info;try{info=await lstat(path);}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return hash("absent");throw error;}
  const digest=createHash("sha256");
  if(info.isSymbolicLink()){digest.update("link:"+await readlink(path)+"\0");try{info=await stat(path);}catch(error){if(["ENOENT","ELOOP"].includes((error as NodeJS.ErrnoException).code??""))return digest.update("unresolved").digest("hex");throw error;}}
  if(info.isFile())return digest.update("file:").update(await fileHash(path,signal)).digest("hex");
  if(!info.isDirectory())throw new Error(`Bazel source input requires an ordinary file or directory: ${path}`);
  const identity=`${info.dev}:${info.ino}`;if(active.has(identity))return digest.update("cycle:"+await realpath(path)).digest("hex");
  active.add(identity);try{digest.update("directory\0");for(const name of(await readdir(path)).sort())digest.update(name+"\0"+await visit(join(path,name),depth+1)+"\0");return digest.digest("hex");}finally{active.delete(identity);}
 };
 return visit(path,0);
}

/** 🌱️ Selects the smallest directory or literal-file roots needed by declared input patterns. */
export function bazelInputTraversalRootsV1(patterns:readonly string[]):string[]{
 const roots=[...new Set(patterns.map(pattern=>{const index=pattern.search(/[?*{[]/u),prefix=index<0?pattern:pattern.slice(0,index),root=slash(index<0?prefix:prefix.endsWith("/")?prefix:dirname(prefix)).replace(/^\.\//u,"").replace(/\/+$/u,"");return root==="."?"":root;}))].sort();
 if(roots[0]==="")return [""];const selected=new Set(roots);return roots.filter(root=>{for(let index=root.indexOf("/");index>=0;index=root.indexOf("/",index+1))if(selected.has(root.slice(0,index)))return false;return true;});
}

/** 🌳️ Enumerates selected inputs without opening unrelated directories when Git is unavailable. */
export async function bazelFilesystemSourceFilesV1(root:string,invocation:ScriptInvocation,patterns:readonly string[]):Promise<string[]>{
 const excluded=BAZEL_SOURCE_EXCLUDED_V1,pending=bazelInputTraversalRootsV1(patterns),files:string[]=[];
 while(pending.length){checkScriptInvocation(invocation);const directory=pending.pop()!;if(isOpaqueSourcePathV1(directory)||directory.split("/").some(part=>excluded.has(part)))continue;let info;try{info=await lstat(join(root,directory));}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")continue;throw error;}if(info.isSymbolicLink()||info.isFile()){files.push(directory);continue;}if(!info.isDirectory())continue;for(const entry of await readdir(join(root,directory),{withFileTypes:true})){const path=slash(join(directory,entry.name));if(isOpaqueSourcePathV1(path))continue;if(entry.isDirectory()&&!excluded.has(entry.name))pending.push(path);else if(entry.isFile()||entry.isSymbolicLink())files.push(path);}await invocation.control.yieldContinuation();}return [...new Set(files)].sort();
}

/** 🚫️ The directory names of build outputs and bookkeeping: the filesystem fallback never enters one; the witness of the git universe enters one exactly when git does not ignore it ({@link bazelIgnoredAmongV1}), because git's listing, not the name, decides what the planner admits (a nested `.🧬semio` a tool left in a package, a `target` below `🧫️fixtures` that `.gitignore` un-ignores). */
const BAZEL_SOURCE_EXCLUDED_V1:ReadonlySet<string>=new Set([".git",".🧬semio",".cache", ".r",".nx","node_modules","target","dist","build","coverage",".venv","__pycache__"]);
const BAZEL_GIT_ENVIRONMENT_V1=["GIT_DIR","GIT_WORK_TREE","GIT_INDEX_FILE","GIT_CONFIG_GLOBAL","GIT_CONFIG_SYSTEM","GIT_CONFIG_NOSYSTEM","GIT_EXCLUDE","GIT_CEILING_DIRECTORIES","GIT_DISCOVERY_ACROSS_FILESYSTEM","HOME","XDG_CONFIG_HOME"] as const;

/** 📋️ Reads the tracked-file listing of the given pathspecs: the answer the index gives and the half of the git universe that the filesystem does not show. */
async function bazelTrackedListingV1(root:string,pathspecs:readonly string[],signal:AbortSignal):Promise<Buffer>{
 const git=startToolV1("git",["-c","core.fsmonitor=false","ls-files","-c","-z",...(pathspecs.length?["--",...pathspecs]:[])],{cwd:root,stdio:["ignore","pipe","pipe"],windowsHide:true}),chunks:Buffer[]=[];let bytes=0;
 const cancel=()=>git.kill();signal.addEventListener("abort",cancel,{once:true});
 try{
  const code=await new Promise<number>((accept,reject)=>{git.stdout.on("data",chunk=>{bytes+=chunk.length;if(bytes>64*1024*1024){git.kill();reject(refuseBuildV1("refused","bazel.source-inventory-too-large",{limit:"64 MiB"}));}else chunks.push(chunk);});git.stderr.resume();git.once("error",reject);git.once("close",value=>accept(value??1));});
  signal.throwIfAborted();if(code!==0)throw refuseBuildV1("failed","bazel.git-ls-files-failed");return Buffer.concat(chunks);
 }finally{signal.removeEventListener("abort",cancel);}
}

const BAZEL_GIT_IGNORE_KEYS_V1:ReadonlySet<string>=new Set(["core.excludesfile","core.ignorecase","core.precomposeunicode","core.sparsecheckout","core.sparsecheckoutcone","core.worktree","core.bare"]);

/** 🙈️ Asks git one read-only question in a checkout and returns its exit code and output; git is the only authority on what it ignores. */
async function bazelGitAnswerV1(root:string,args:readonly string[],signal:AbortSignal):Promise<{code:number;out:string}>{
 const git=startToolV1("git",["-c","core.fsmonitor=false",...args],{cwd:root,stdio:["ignore","pipe","pipe"],windowsHide:true}),chunks:Buffer[]=[];let bytes=0;
 const cancel=()=>git.kill();signal.addEventListener("abort",cancel,{once:true});
 try{
  const code=await new Promise<number>((accept,reject)=>{git.stdout.on("data",chunk=>{bytes+=chunk.length;if(bytes>1024*1024){git.kill();reject(refuseBuildV1("refused","bazel.git-answer-too-large",{limit:"1 MiB"}));}else chunks.push(chunk);});git.stderr.resume();git.once("error",reject);git.once("close",value=>accept(value??1));});
  signal.throwIfAborted();return {code,out:Buffer.concat(chunks).toString()};
 }finally{signal.removeEventListener("abort",cancel);}
}

/** 📛️ The digest of everything outside the tree that decides what git ignores, read from git itself: the effective values of the ignore-relevant config keys across every scope, include and environment override, the file `core.excludesFile` names (default `$XDG_CONFIG_HOME/git/ignore`, else `~/.config/git/ignore`) and `.git/info/exclude` wherever git keeps it, both by git's own content hash, so a rewrite with the same content or an unrelated config key changes nothing; `!failed` where git cannot answer. */
export async function bazelIgnoreSourcesDigestV1(root:string,signal:AbortSignal):Promise<string>{
 try{
  const[list,named,exclude]=await Promise.all([bazelGitAnswerV1(root,["config","--list","-z"],signal),bazelGitAnswerV1(root,["config","--path","--get","core.excludesFile"],signal),bazelGitAnswerV1(root,["rev-parse","--git-path","info/exclude"],signal)]);
  if(list.code!==0||exclude.code!==0)return "!failed";
  const rows=list.out.split("\0").filter(row=>BAZEL_GIT_IGNORE_KEYS_V1.has(row.split("\n",1)[0]!.toLowerCase()));
  const configured=named.code===0&&named.out.trim()!=="",home=process.env.HOME||homedir(),base=process.env.XDG_CONFIG_HOME||join(home,".config");
  const sources=[configured?resolve(root,named.out.replace(/\r?\n$/u,"")):join(base,"git","ignore"),resolve(root,exclude.out.replace(/\r?\n$/u,""))];
  const contents=await Promise.all(sources.map(async path=>{const answer=await bazelGitAnswerV1(root,["hash-object","--no-filters","--",path],signal).catch(()=>({code:1,out:""}));return answer.code===0?answer.out.trim():"-";}));
  return hash(JSON.stringify([rows,sources,contents]));
 }catch(error){signal.throwIfAborted();return "!failed";}
}

/** 🕳️ The directories below the walked roots that git ignores as a whole (`ls-files --others --ignored --directory`): git never lists an untracked file below them, so their listings are no input of a plan; no roots ask nothing, and an answer git cannot give is the empty set, which only observes more. */
async function bazelIgnoredDirectoriesV1(root:string,roots:readonly string[],signal:AbortSignal):Promise<ReadonlySet<string>>{
 if(!roots.length)return new Set();
 const answer=await bazelGitAnswerV1(root,["ls-files","--others","--ignored","--exclude-standard","--directory","-z",...(roots.includes("")?[]:["--",...roots])],signal).catch(()=>({code:1,out:""}));signal.throwIfAborted();
 return new Set(answer.code===0?answer.out.split("\0").filter(path=>path.endsWith("/")).map(path=>path.slice(0,-1)):[]);
}

/** 🚶️ The directories among `paths` that git ignores as a whole (`check-ignore --no-index --stdin -z`): git lists no untracked file below one; an answer git cannot give ignores nothing, which only observes more.
 * @see https://git-scm.com/docs/git-check-ignore */
async function bazelIgnoredAmongV1(root:string,paths:readonly string[],signal:AbortSignal):Promise<ReadonlySet<string>>{
 const git=startToolV1("git",["-c","core.fsmonitor=false","check-ignore","--no-index","--stdin","-z"],{cwd:root,stdio:["pipe","pipe","pipe"],windowsHide:true}),chunks:Buffer[]=[];let bytes=0;
 const cancel=()=>git.kill();signal.addEventListener("abort",cancel,{once:true});
 try{
  const code=await new Promise<number>((accept,reject)=>{git.stdout.on("data",chunk=>{bytes+=chunk.length;if(bytes>16*1024*1024){git.kill();reject(refuseBuildV1("refused","bazel.git-answer-too-large",{limit:"16 MiB"}));}else chunks.push(chunk);});git.stderr.resume();git.once("error",reject);git.once("close",value=>accept(value??1));git.stdin.on("error",()=>undefined);git.stdin.end(paths.map(path=>path+"\0").join(""));});
  signal.throwIfAborted();return new Set(code===0?Buffer.concat(chunks).toString().split("\0").filter(Boolean):[]);
 }catch(error){signal.throwIfAborted();return new Set();}
 finally{signal.removeEventListener("abort",cancel);}
}

const BAZEL_UNADMITTED_PREFIXES_V1=[".🧬semio/",".git/"] as const,BAZEL_UNADMITTED_BYTES_V1=BAZEL_UNADMITTED_PREFIXES_V1.map(prefix=>Buffer.from(prefix));

/** 🚪️ Whether a path git lists is a source the planner admits: everything except the checkout's own bookkeeping (`.🧬semio/`, `.git/`), which no task can declare. */
export function bazelAdmittedSourceV1(path:string):boolean{return !isOpaqueSourcePathV1(path)&&!BAZEL_UNADMITTED_PREFIXES_V1.some(prefix=>path.startsWith(prefix));}

/** ✂️ The admitted entries of a NUL-terminated listing, in git's order and bytes: what the planner can see of it ({@link bazelAdmittedSourceV1}). */
export function bazelAdmittedListingV1(listing:Buffer):Buffer{
 const kept:Buffer[]=[];
 for(let at=0;at<listing.length;){let end=listing.indexOf(0,at);if(end<0)end=listing.length-1;const entry=listing.subarray(at,end+1);if(!isOpaqueSourcePathV1(entry.subarray(0,entry.length-1).toString("utf8"))&&!BAZEL_UNADMITTED_BYTES_V1.some(prefix=>entry.length>prefix.length&&entry.subarray(0,prefix.length).equals(prefix)))kept.push(entry);at=end+1;}
 return Buffer.concat(kept);
}

/** 🧾️ The digest of the admitted part of the tracked listing, or `!failed` where git cannot answer (no repository), which the filesystem fallback of the planner then observes itself; an entry the planner never admits (a ticket file staged below `.🧬semio/`) leaves it unchanged. */
export async function bazelTrackedDigestV1(root:string,pathspecs:readonly string[],signal:AbortSignal):Promise<string>{
 try{return worldWitnessGitDigestV1(bazelAdmittedListingV1(await bazelTrackedListingV1(root,pathspecs,signal)));}catch(error){signal.throwIfAborted();return "!failed";}
}

/** 🔭️ Makes the git universe observable before it is asked for: every directory below the traversal roots in which git could list an untracked file (their identities say whether a file appeared or vanished; a directory with an excluded name is entered exactly when git does not ignore it, a `.git` directory and the unadmitted bookkeeping never), every ignore file git consults, the git environment and the tracked listing; it runs before the planner's own `git ls-files -co`, so a change in between shows up as a difference and never as a silently stale universe. A root-anchored pattern adds a walk of the whole checkout that skips the directory names its task excludes completely (`🌌️universe`); without such names the universe is unbounded and the plan is not reused. A directory git ignores as a whole (a project's generated store such as `.🧾️store`) is not entered: no untracked file below it can join the listing, the rules that ignore it are observed (`i` and every `.gitignore` on the way) and its appearing or vanishing changes its parent's listing, while tracked files below it stay in the tracked listing; so a build writing its own outputs there leaves the plan reusable.
 * @see ./🌌️universe/🟦️.ts */
async function observeBazelSourceUniverseV1(witness:WorldWitnessRecorderV1,root:string,universe:BazelSourceUniverseV1,pathspecs:readonly string[],invocation:ScriptInvocation):Promise<void>{
 const{roots:prefixes,whole}=universe;
 if(whole==="unbounded"){witness.taint("the source universe is the whole repository");return;}
 for(const name of BAZEL_GIT_ENVIRONMENT_V1)void process.env[name];
 witness.observe("i","excludes",await witness.allow("git",()=>bazelIgnoreSourcesDigestV1(root,invocation.control.signal)));
 const ignored=await witness.allow("git",()=>bazelIgnoredDirectoriesV1(root,prefixes,invocation.control.signal)),pending:string[]=[],seen=new Set<string>(),held=new Set<string>();
 const enter=(path:string,excluded:boolean)=>{if(!bazelAdmittedSourceV1(path+"/")||path.split("/").includes(".git"))return;if(excluded)held.add(path);else pending.push(path);};
 for(const prefix of prefixes){
  for(let directory=dirname(prefix);;directory=dirname(directory)){await lstat(join(root,directory==="."?"":directory,".gitignore")).catch(()=>undefined);if(directory==="."||directory==="/")break;}
  enter(prefix,prefix.split("/").some(part=>BAZEL_SOURCE_EXCLUDED_V1.has(part)));
 }
 const walk=async(skip:(name:string)=>boolean)=>{const lane=async()=>{
  while(pending.length){
   checkScriptInvocation(invocation);const directory=pending.pop()!;if(seen.has(directory))continue;seen.add(directory);
   if(ignored.has(directory))continue;
   let entries;try{entries=await readdir(join(root,directory),{withFileTypes:true});}catch{continue;}
   for(const entry of entries){
    if(entry.name===".gitignore")await lstat(join(root,directory,entry.name)).catch(()=>undefined);
    if(entry.isDirectory()&&!skip(entry.name))enter(slash(join(directory,entry.name)),BAZEL_SOURCE_EXCLUDED_V1.has(entry.name));
   }
   await invocation.control.yieldContinuation();
  }
 };await Promise.all(Array.from({length:16},lane));while(held.size){const asked=[...held].filter(path=>!seen.has(path)&&!ignored.has(path));held.clear();const shut=asked.length?await witness.allow("git",()=>bazelIgnoredAmongV1(root,asked,invocation.control.signal)):new Set<string>();for(const path of asked)if(!shut.has(path))pending.push(path);await Promise.all(Array.from({length:16},lane));}};
 await walk(()=>false);
 if(whole){await lstat(join(root,".gitignore")).catch(()=>undefined);pending.push("");await walk(name=>bazelUniversePrunesV1(whole,name));}
 witness.observe("g",JSON.stringify(pathspecs),await witness.allow("git",()=>bazelTrackedDigestV1(root,pathspecs,invocation.control.signal)));
}

/** 📚️ Enumerates admitted source names through Git or a selected portable filesystem walk. */
async function sourceFiles(root:string,invocation:ScriptInvocation,patterns:string[],universe:BazelSourceUniverseV1):Promise<string[]>{
 checkScriptInvocation(invocation);
 if(!patterns.length)return [];
 const prefixes=bazelInputTraversalRootsV1(patterns),pathspecs=prefixes.includes("")?[]:prefixes,witness=worldWitnessV1();
 if(witness)await observeBazelSourceUniverseV1(witness,root,universe,pathspecs,invocation);
 const spawnGit=()=>startToolV1("git",["-c","core.fsmonitor=false","ls-files","-co","--exclude-standard","-z",...(pathspecs.length?["--",...pathspecs]:[])],{cwd:root,stdio:["ignore","pipe","pipe"],windowsHide:true}),git=witness?witness.allow("git",spawnGit):spawnGit(),chunks:Buffer[]=[];let bytes=0;
 const cancel=()=>git.kill();invocation.control.signal.addEventListener("abort",cancel,{once:true});
 try{
  const result=await new Promise<number>((accept,reject)=>{git.stdout.on("data",chunk=>{bytes+=chunk.length;if(bytes>64*1024*1024){git.kill();reject(refuseBuildV1("refused","bazel.source-inventory-too-large",{limit:"64 MiB"}));}else chunks.push(chunk);});git.stderr.resume();git.once("error",reject);git.once("close",code=>accept(code??1));});
  checkScriptInvocation(invocation);if(result===0)return [...new Set(Buffer.concat(chunks).toString().split("\0").filter(Boolean))].filter(bazelAdmittedSourceV1).sort();
 }catch(error){if((error as NodeJS.ErrnoException).code!=="ENOENT")throw error;}
 finally{invocation.control.signal.removeEventListener("abort",cancel);}
 return bazelFilesystemSourceFilesV1(root,invocation,patterns);
}

/** 🌐️ Expands exact project-owned Source groups before either declarations or fingerprints select files; `^name` and `dependencies: true` reach the transitive dependency closure of the project, as Nx hashes them. */
export function bazelTaskInputsV1(graph:BuildGraphV1,task:BazelTaskV1,exactClosures?:BazelClosuresV1|"ignore"):unknown[]{
 const active=new Set<string>();let entries=0;
 const groups=(project:string):Record<string,unknown[]>=>{if(!graph.projects[project])throw Error("Unknown build input project: "+project+" (task "+task.id+")");return{default:["{projectRoot}/**/*"],...graph.namedInputs,...graph.projects[project]!.namedInputs as Record<string,unknown[]>|undefined};};
 const adjacency=new Map<string,string[]>(),closures=new Map<string,string[]>();for(const edge of graph.dependencies)if(graph.projects[edge.target]){const row=adjacency.get(edge.source)??[];if(!row.includes(edge.target))row.push(edge.target);adjacency.set(edge.source,row);}
 const dependencies=(project:string):string[]=>{let known=closures.get(project);if(!known){known=[];const seen=new Set([project]),pending=[project];for(let position=0;position<pending.length;position++)for(const target of adjacency.get(pending[position]!)??[])if(!seen.has(target)){seen.add(target);known.push(target);pending.push(target);}closures.set(project,known);}return known;};
 const named=(name:string,project:string,depth:number):unknown[]=>{const values=groups(project)[name],key=project+":"+name;if(!Array.isArray(values))throw Error("Unknown build input group: "+key);if(active.has(key))throw Error("Build input group cycle: "+key);active.add(key);try{return expand(values,project,depth+1);}finally{active.delete(key);}};
 const expand=(inputs:readonly unknown[],project:string,depth=0):unknown[]=>{if(depth>inputExpansionPolicy.maximumDepth)throw Error("Build input expansion bound exceeded");const declared=groups(project);return inputs.flatMap(input=>{
  if(++entries>inputExpansionPolicy.maximumEntries)throw Error("Build input expansion bound exceeded");
  if(typeof input==="string"){
   if(input.startsWith("^")){const name=input.slice(1);return dependencies(project).flatMap(owner=>name.startsWith("{projectRoot}")||name.startsWith("{workspaceRoot}")?expand([name],owner,depth+1):named(name,owner,depth));}
   if(Object.hasOwn(declared,input))return named(input,project,depth);
   const projectRoot=graph.projects[project]!.root==="."?"":graph.projects[project]!.root;return[input.replaceAll("{projectRoot}",projectRoot).replaceAll("{workspaceRoot}/","").replaceAll("{workspaceRoot}","").replace(/^\.\//u,"").replace(/^\/+/u,"")];
  }
  const closure=bazelClosureMarkerV1(input);if(closure){if(exactClosures==="ignore")return[];if(!exactClosures)throw Error(`Bazel build input closure ${closure.kind} ${closure.key} requires its loaded manifest`);return closure.kind==="lock"?[...exactClosures.files(closure),input]:[...exactClosures.files(closure)];}
  if(input&&typeof input==="object"&&"input"in input){const row=input as{input:string;projects?:string|string[];dependencies?:boolean};if(validateJsonSchemaSubset(componentSchema.definitions.NamedInputReference,row).length)throw Error("Closed build named input required");const owners=row.dependencies?dependencies(project):row.projects===undefined?[project]:typeof row.projects==="string"?[row.projects]:row.projects;if(!owners.length&&row.projects!==undefined||owners.some(owner=>typeof owner!=="string"||!owner))throw Error("Closed build named input required");return owners.flatMap(owner=>named(row.input,owner,depth));}
  return[input];
 });};
 return expand(task.definition.inputs??["{projectRoot}/**/*"],task.project);
}

/** 🧬️ Reads the closed cache decision the inference plugin attaches to a target; an invalid one is refused. */
export function bazelTargetCacheClassV1(task:BazelTaskV1):string|undefined{
 const row=(task.definition as {metadata?:{semio?:{cache?:unknown}}}).metadata?.semio?.cache;
 if(row===undefined)return undefined;
 if(validateJsonSchemaSubset(targetCacheSchema,row,targetCacheSchema).length)throw new Error(`Closed repository cache decision required: ${task.id}`);
 return (row as {class:string}).class;
}

/** 🏷️ Decides whether an action joins Bazel's action cache and records why it stays out; it fails closed: the plugin's cache class forbids replay for every class but deterministic, an explicit `cache: true` against such a class is a conflict, and only a deterministic or explicit `cache: true` with declared outputs is cacheable (a pure ordering task is always cacheable). */
export function bazelCacheDecisionV1(task:BazelTaskV1,skipCache:boolean):BazelCacheDecisionV1{
 const klass=bazelTargetCacheClassV1(task),forbidden=klass!==undefined&&klass!=="deterministic",noop=task.definition.execution.kind==="noop";
 if(forbidden&&!noop&&task.definition.cache===true)throw new Error(`Conflicting cache declaration: ${task.id} declares cache with class ${klass}`);
 const decision:BazelCacheDecisionV1=task.definition.continuous?{cache:false,reason:"continuous"}:skipCache?{cache:false,reason:"skipped"}:noop?{cache:true}:forbidden?{cache:false,reason:klass as BazelUncachedReasonV1}:task.definition.cache===false?{cache:false,reason:"declared"}:task.definition.cache!==true&&klass!=="deterministic"?{cache:false,reason:"undeclared"}:!Array.isArray(task.definition.outputs)?{cache:false,reason:"unbounded"}:{cache:true};
 if(validateJsonSchemaSubset(cacheDecisionSchema,decision).length)throw new Error(`Closed Bazel cache decision required: ${task.id}`);
 return decision;
}

/** 📣 Reports why actions stay out of Bazel's action cache and which targets declare cache without outputs: `unbounded` lists them per owning project so manifest owners add real outputs or an explicit empty `outputs` array for a pure check. */
export function bazelUncachedReportV1(plan:BazelTaskPlanV1,emitted:ReadonlyMap<string,BazelActionV1>):BazelUncachedReportV1{
 const uncached:Record<string,number>={},owners=new Map<string,{project:string;root:string;targets:{target:string;declared:"cache"|"class"}[]}>();let cached=0;
 for(const action of emitted.values()){
  if(action.cache.cache){cached++;continue;}
  const reason=action.cache.reason!;uncached[reason]=(uncached[reason]??0)+1;
  if(reason!=="unbounded")continue;
  const task=plan.tasks[action.id]!,owner=owners.get(task.project)??{project:task.project,root:task.root,targets:[]};owners.set(task.project,owner);owner.targets.push({target:task.target+(task.configuration?":"+task.configuration:""),declared:task.definition.cache===true?"cache":"class"});
 }
 const order=(left:string,right:string)=>left<right?-1:left>right?1:0,report:BazelUncachedReportV1={version:1,actions:emitted.size,cached,uncached:Object.fromEntries(Object.entries(uncached).sort(([left],[right])=>order(left,right))),unbounded:[...owners.values()].sort((left,right)=>order(left.project,right.project)).map(owner=>({...owner,targets:owner.targets.sort((left,right)=>order(left.target,right.target))}))};
 if(validateJsonSchemaSubset(uncachedReportSchema,report).length)throw new Error("Closed Bazel uncached report required");
 return report;
}

/** 👷️ Classifies a task into its neutral action kind and names the Bazel mnemonic and multiplexing its worker pool is keyed by; only the authored policy decides, never the host. */
export function bazelActionWorkerV1(task:BazelTaskV1):BazelActionWorkerV1{
 const kind=workerActionKindV1(workerPolicy,task.target,task.definition.continuous===true);
 return {kind,mnemonic:bazelWorkerMnemonicV1(kind),multiplex:workerPolicy.kinds[kind].multiplex};
}

/** 🧮️ Counts the planned actions of each neutral worker kind, so the worker plan serves the kinds this invocation actually runs. */
export function bazelWorkerDemandV1(emitted:ReadonlyMap<string,BazelActionV1>,plan:BazelTaskPlanV1):Partial<Record<WorkerActionKindV1,number>>{
 const demand:Partial<Record<WorkerActionKindV1,number>>={};for(const[id,action]of emitted){if(action.kind==="noop")continue;const kind=bazelActionWorkerV1(plan.tasks[id]!).kind;demand[kind]=(demand[kind]??0)+1;}return demand;
}

/** ⛓️ Resolves each emitted action to the dependency outputs it consumes; pure ordering tasks vanish behind their producers and unselected ones are never emitted. With `hermetic`, a cacheable task carrying the neutral hermetic declaration becomes a `hermetic` action that a sandbox or a remote executor may run. */
export function bazelActionsV1(graph:BuildGraphV1,plan:BazelTaskPlanV1,skipCache:boolean,execution:{hermetic:boolean;demoted?:ReadonlySet<string>}={hermetic:false}):Map<string,BazelActionV1>{
 const byLabel=(left:BazelTaskV1,right:BazelTaskV1)=>left.label<right.label?-1:left.label>right.label?1:0,producers=new Map<string,BazelTaskV1[]>(),emitted=new Map<string,BazelActionV1>();
 const direct=(task:BazelTaskV1):BazelTaskV1[]=>{
  const known=producers.get(task.id);if(known)return known;
  const seen=new Set<string>(),found:BazelTaskV1[]=[],visit=(owner:BazelTaskV1)=>{for(const id of owner.dependencies){const dependency=plan.tasks[id]!;if(dependency.definition.continuous||seen.has(id))continue;seen.add(id);if(dependency.definition.execution.kind==="noop")visit(dependency);else found.push(dependency);}};
  visit(task);found.sort(byLabel);producers.set(task.id,found);return found;
 };
 const closure=(task:BazelTaskV1):BazelTaskV1[]=>{const found=new Map<string,BazelTaskV1>(),pending=[...direct(task)];while(pending.length){const next=pending.pop()!;if(found.has(next.id))continue;found.set(next.id,next);pending.push(...direct(next));}return [...found.values()].sort(byLabel);};
 const transitive=(task:BazelTaskV1)=>bazelTaskInputsV1(graph,task,"ignore").some(input=>typeof input==="object"&&input!==null&&"dependentTasksOutputFiles" in input&&(input as {transitive?:unknown}).transitive===true);
 for(const task of Object.values(plan.tasks)){
  const continuous=task.definition.continuous===true,pure=!continuous&&task.definition.execution.kind==="noop";
  if(pure&&!plan.selected.includes(task.id))continue;
  const kind=continuous?"launch":pure?"noop":"task",restore=kind!=="noop"&&transitive(task)?closure(task):direct(task),cache=bazelCacheDecisionV1(task,skipCache),decision=kind==="task"&&execution.hermetic&&!execution.demoted?.has(task.id)?bazelHermeticDecisionV1(task,cache,()=>bazelTaskInputsV1(graph,task,"ignore")):undefined,hermetic=decision?.hermetic===true;
  const worker=kind==="task"&&!hermetic?bazelActionWorkerV1(task):undefined;
  emitted.set(task.id,{id:task.id,label:task.label,kind:hermetic?"hermetic":kind,restore:restore.map(row=>row.label),cache,...(worker?{worker}:{}),...(decision?.hermetic===true&&decision.class!==undefined?{hermeticClass:decision.class,...(hermeticServiceV1(decision.class)&&(task.definition.outputs??[]).length===0?{service:true as const}:{})}:{}),...(kind==="task"&&!hermetic&&bazelCargoClassV1(task)?{exclusive:true as const}:{})});
 }
 const consumed=new Set([...emitted.values()].flatMap(action=>action.restore));
 const runfiles=!bazelPlatformRulesV1(process.platform).command.includes("--noenable_runfiles");
 for(const action of emitted.values())if(runfiles&&action.kind==="task"&&!action.exclusive&&plan.selected.includes(action.id)&&!consumed.has(action.label)&&bazelTaskCoverageV1(plan.tasks[action.id]!,action.cache).disposition==="test"){action.kind="test";action.test=bazelTestPlanV1({project:plan.tasks[action.id]!.project,target:plan.tasks[action.id]!.target,files:0});delete action.worker;}
 return emitted;
}

/** 🔧️ Classifies one planned task by tool family and neutral disposition from its manifest and cache decision; `script` is the optional entry script text that tells vitest from the Bun runner. */
export function bazelTaskCoverageV1(task:BazelTaskV1,decision:BazelCacheDecisionV1,script?:string):TaskCoverageV1{
 const execution=task.definition.execution as {kind:string;command?:string;commands?:readonly (string|{command:string})[]},row=execution.commands?.[0],first=execution.command??(typeof row==="string"?row:row?.command),outputs=task.definition.outputs;
 return taskCoverageV1({project:task.project,target:task.target,root:task.root,kind:execution.kind==="noop"?"noop":"command",...(first!==undefined?{command:first}:{}),...(script!==undefined?{script}:{}),...(Array.isArray(outputs)?{outputs}:{}),cache:decision.cache?{cache:true}:{cache:false,reason:decision.reason!}});
}

/** 📊️ Counts a planned selection by tool family and by how Bazel executes it: a task that runs as a Bazel test counts as `test`, a cached task named test that another action consumes counts as `action`. */
export function bazelCoverageReportV1(plan:BazelTaskPlanV1,emitted:ReadonlyMap<string,BazelActionV1>,scripts?:ReadonlyMap<string,string>):TaskCoverageReportV1{
 return taskCoverageReportV1([...emitted.values()].map(action=>{const row=bazelTaskCoverageV1(plan.tasks[action.id]!,action.cache,scripts?.get(action.id));return action.kind==="test"||row.disposition!=="test"?row:{...row,disposition:"action" as const};}));
}

/** 📥️ Compiles one input pattern once, keeps a broad owner for unfamiliar syntax and exposes the literal prefix every matching path starts with. */
function inputMatcher(pattern:string,broad=true):{prefix:string;match:(path:string)=>boolean}{
 const normalized=pattern.replace(/^\//u,""),extended=normalized.search(/[+@?!*]\(/u),prefix=(extended<0?normalized:normalized.slice(0,extended).replace(/[^/]*$/u,"")).split(/[?*{[\\]/u)[0]??"";
 if(extended<0)try{const glob=new GlobV1(normalized);return{prefix,match:path=>path.startsWith(prefix)&&glob.match(path)};}catch{}
 return{prefix,match:path=>broad&&path.startsWith(prefix)};
}

/** 🔑️ One cacheable unit of a task's source selection: an include pattern minus exactly the exclusions that can overlap it, so every task and project that names the same pattern shares one cover. */
export interface BazelSourceKeyV1{include:string;excludes:readonly string[]}

/** 🧮️ A sorted workspace inventory whose distinct patterns each select by a binary-searched prefix range and are cached: `keys` splits a task's inputs into shareable units, `select` resolves one unit, `selectAll` resolves a whole task. */
export interface BazelSourceIndexV1{readonly files:readonly string[];keys(inputs:readonly unknown[]):{keys:BazelSourceKeyV1[];extra:string[]};select(key:BazelSourceKeyV1):Uint32Array;selectAll(inputs:readonly unknown[]):{marks:Uint8Array;extra:string[]};}

/** 📇️ Indexes an inventory once. An exclusion can only remove files an include pattern matches when their literal prefixes are prefixes of one another, so a unit carries just those exclusions and equals the task-wide selection exactly; literal inputs and bundled manifests outside the inventory are reported as `extra`. */
export function bazelSourceIndexV1(inventory:readonly string[]):BazelSourceIndexV1{
 const files=[...new Set(inventory)].sort(),position=new Map(files.map((path,index)=>[path,index])),patterns=new Map<string,{prefix:string;match:(path:string)=>boolean;indices:Uint32Array}>(),selected=new Map<string,Uint32Array>(),literal=(value:string)=>!/[?*{[]/u.test(value);
 const lower=(prefix:string)=>{let low=0,high=files.length;while(low<high){const middle=(low+high)>>>1;if(files[middle]!<prefix)low=middle+1;else high=middle;}return low;};
 const compiled=(pattern:string,broad:boolean)=>{
  const key=(broad?"+":"-")+pattern;let row=patterns.get(key);
  if(!row){const{prefix,match}=inputMatcher(pattern,broad),found:number[]=[];for(let index=lower(prefix);index<files.length&&files[index]!.startsWith(prefix);index++)if(match(files[index]!))found.push(index);row={prefix,match,indices:Uint32Array.from(found)};patterns.set(key,row);}
  return row;
 };
 const keys=(inputs:readonly unknown[])=>{
  const strings=inputs.filter((value):value is string=>typeof value==="string"),included=[...new Set(strings.filter(value=>!value.startsWith("!")))],excluders=[...new Set(strings.filter(value=>value.startsWith("!")).map(value=>value.slice(1)))].map(pattern=>({pattern,...compiled(pattern,false)})),extra=new Set<string>();
  const units:BazelSourceKeyV1[]=included.filter(include=>compiled(include,true).indices.length||literal(include)&&position.has(include)).map(include=>{const{prefix}=compiled(include,true);return{include,excludes:excluders.filter(row=>row.indices.length&&(row.prefix.startsWith(prefix)||prefix.startsWith(row.prefix))).map(row=>row.pattern).sort()};});
  for(const value of included)if(literal(value)&&!position.has(value)&&!excluders.some(row=>row.match(value)))extra.add(value);
  for(const value of inputs.some(input=>typeof input==="object"&&input!==null&&"externalDependencies" in input)?actions.sources.bundled:[])if(position.has(value))units.push({include:value,excludes:[]});else extra.add(value);
  return{keys:[...new Map(units.map(unit=>[JSON.stringify(unit),unit])).values()],extra:[...extra].sort()};
 };
 const select=(unit:BazelSourceKeyV1):Uint32Array=>{
  const text=JSON.stringify(unit);let known=selected.get(text);
  if(!known){const excluders=unit.excludes.map(pattern=>compiled(pattern,false)),found=new Set<number>();for(const index of compiled(unit.include,true).indices)if(!excluders.some(row=>row.match(files[index]!)))found.add(index);const at=literal(unit.include)?position.get(unit.include):undefined;if(at!==undefined&&!excluders.some(row=>row.match(unit.include)))found.add(at);known=Uint32Array.from([...found].sort((left,right)=>left-right));selected.set(text,known);}
  return known;
 };
 return{files,keys,select,selectAll(inputs){const{keys:units,extra}=keys(inputs),marks=new Uint8Array(files.length);for(const unit of units)for(const index of select(unit))marks[index]=1;return{marks,extra};}};
}

/** 🧿 Selects the workspace paths that declared input patterns, literal inputs and bundled dependency manifests name. */
export function bazelTaskSourcePathsV1(inputs:readonly unknown[],files:readonly string[]):string[]{
 const index=bazelSourceIndexV1(files),{marks,extra}=index.selectAll(inputs);
 return [...new Set([...index.files.filter((_path,position)=>marks[position]),...extra])].sort();
}

/** 🚧️ Splits selected paths into files Bazel can declare by label and paths whose identity the fingerprint must hash instead. It asks only for entry kinds, so under the witness the class of a file depends on which entries exist and what they are, never on bytes: a content edit keeps the plan. */
export async function bazelSourceClassesV1(root:string,paths:readonly string[],classes:Map<string,Promise<"file"|"hash"|"absent">>,boundaries:Map<string,Promise<boolean>>,invocation:ScriptInvocation):Promise<{files:string[];hashed:string[]}>{
 const unreadable=(path:string,kind:string)=>refuseBuildV1("failed","bazel.source-entry-unreadable",{kind,path});
 const boundary=(directory:string)=>{let known=boundaries.get(directory);if(!known){known=(async()=>{for(const name of actions.sources.boundaries){const kind=await worldEntryKindV1(join(root,directory,name));if(!kind.startsWith("!"))return true;if(kind!=="!ENOENT"&&kind!=="!ENOTDIR")throw unreadable(join(directory,name),kind);}return false;})();boundaries.set(directory,known);}return known;};
 const classify=async(path:string):Promise<"file"|"hash"|"absent">=>{
  let kind=await worldEntryKindV1(join(root,path));if(kind==="!ENOENT"||kind==="!ENOTDIR")return "absent";if(kind.startsWith("!"))throw unreadable(path,kind);
  if(kind==="link"){kind=await worldEntryKindV1(join(root,path),true);if(kind==="!ENOENT"||kind==="!ELOOP"||kind==="!ENOTDIR")return "hash";if(kind.startsWith("!"))throw unreadable(path,kind);}
  const parts=path.split("/");if(kind!=="file"||!sourceLabel.test(path)||parts.some(part=>part===""||part==="."||part===".."))return "hash";
  for(let depth=0;depth<parts.length;depth++)if(await boundary(parts.slice(0,depth).join("/")))return "hash";
  return "file";
 };
 const pending=paths.filter(path=>!classes.has(path));
 for(let offset=0;offset<pending.length;offset+=bazelLimits.classifyBatch){checkScriptInvocation(invocation);const batch=pending.slice(offset,offset+bazelLimits.classifyBatch);for(const path of batch)classes.set(path,classify(path));await Promise.all(batch.map(path=>classes.get(path)));}
 const files:string[]=[],hashed:string[]=[];for(const path of paths){const kind=await classes.get(path)!;if(kind==="file")files.push(path);else if(kind==="hash")hashed.push(path);}
 return {files,hashed};
}

/** 🔤️ Names a checkout file by the in-package Bazel label that reaches it through the source link, emoji and other non-ASCII names are valid Bazel target-name bytes, only package names must be ASCII. It keeps the repository layout and serves hermetic actions, which execute inside it; every other action names its sources through `bazelSourceAliasLabelV1`. */
export function bazelSourceLabelV1(path:string):string{return actions.sources.link+"/"+path;}

/** 🔖 Names a checkout directory by the first hex digits of the SHA-256 of its slash-separated repository path, so an aliased source label is short, deterministic and independent of the checkout location and the operating system. */
export function bazelSourceAliasV1(directory:string,length:number=aliasRule.hexLength):string{
 if(!Number.isInteger(length)||length<1||length>64)throw new Error("Bazel source alias length of 1 to 64 hex digits required");
 return hash(directory).slice(0,length);
}

/** 📂️ Names a checkout file by its short in-package label `a/<alias of its directory>/<name>`, which every host path limit admits however deep the repository path is; the real path stays in the checkout and in the workspace's `sources.json`. */
export function bazelSourceAliasLabelV1(path:string,length:number=aliasRule.hexLength):string{const cut=path.lastIndexOf("/");return aliasRule.link+"/"+bazelSourceAliasV1(cut<0?"":path.slice(0,cut),length)+"/"+path.slice(cut+1);}

/** 🗂️ One generated filegroup: nested groups and the individual files it lists. */
export interface BazelSourceGroupV1{groups:readonly string[];files:readonly string[];view?:"alias"}

/** 📔️ Covers selections of declarable files with per-directory filegroups. A directory whose every file is selected is one group (a project root is one group), a partly selected directory lists its selected files and recurses, and single-child chains collapse, so each file is listed once in its directory group however many tasks select it. `universe` is the sorted list of declarable files. `cover` turns a dense selection over it into the groups and loose files that expand to exactly that selection, `merge` unites covers, and `compose` names a cover as one shared group (`k` for a pattern unit shared by many tasks, `i` for a task), or returns the lone group a cover already is. */
export function bazelSourceCoverV1(universe:readonly string[],view:"alias"|"real"="real"):{groups:Map<string,BazelSourceGroupV1>;cover(selected:ArrayLike<number>):BazelSourceGroupV1;merge(covers:readonly BazelSourceGroupV1[]):BazelSourceGroupV1;compose(cover:BazelSourceGroupV1,kind:"i"|"k"):string|undefined}{
 type Directory={path:string;low:number;high:number;files:number[];children:string[];rep?:Directory};
 const directories=new Map<string,Directory>(),groups=new Map<string,BazelSourceGroupV1>(),prefix=new Int32Array(universe.length+1),tag=view==="alias"?{view:"alias" as const}:{},order=(left:string,right:string)=>left<right?-1:left>right?1:0;
 const ensure=(path:string,index:number):Directory=>{let row=directories.get(path);if(!row){row={path,low:index,high:index+1,files:[],children:[]};directories.set(path,row);if(path){const cut=path.lastIndexOf("/");ensure(cut<0?"":path.slice(0,cut),index).children.push(path);}}return row;};
 universe.forEach((file,index)=>{const cut=file.lastIndexOf("/");let path=cut<0?"":file.slice(0,cut);ensure(path,index).files.push(index);for(;;){directories.get(path)!.high=index+1;if(!path)break;const up=path.lastIndexOf("/");path=up<0?"":path.slice(0,up);}});
 for(const row of directories.values())row.children.sort(order);
 const representative=(row:Directory):Directory=>row.rep??=!row.files.length&&row.children.length===1?representative(directories.get(row.children[0]!)!):row;
 const define=(row:Directory):string=>{
  const owner=representative(row),name=(view==="alias"?"a_":"d_")+hash(owner.path).slice(0,16);
  if(!groups.has(name))groups.set(name,{groups:owner.children.map(child=>define(directories.get(child)!)),files:owner.files.map(index=>universe[index]!),...tag});
  return name;
 };
 const sorted=(values:Iterable<string>)=>[...new Set(values)].sort(order);
 return{groups,
  cover(selected){
   for(let index=0;index<universe.length;index++)prefix[index+1]=prefix[index]!+(selected[index]?1:0);
   const names:string[]=[],files:string[]=[],visit=(row:Directory)=>{
    const count=prefix[row.high]!-prefix[row.low]!;if(!count)return;
    if(count===row.high-row.low){names.push(define(row));return;}
    for(const index of row.files)if(selected[index])files.push(universe[index]!);
    for(const child of row.children)visit(directories.get(child)!);
   };
   if(universe.length)visit(directories.get("")!);
   return{groups:sorted(names),files:sorted(files),...tag};
  },
  merge(covers){return{groups:sorted(covers.flatMap(cover=>cover.groups)),files:sorted(covers.flatMap(cover=>cover.files)),...tag};},
  compose(cover,kind){
   if(!cover.groups.length&&!cover.files.length)return undefined;
   if(cover.groups.length===1&&!cover.files.length)return cover.groups[0]!;
   const name=kind+"_"+hash((view==="alias"?"a\u0002":"")+cover.groups.join("\0")+"\u0001"+cover.files.join("\0")).slice(0,16);groups.set(name,{...cover,...tag});return name;
  }};
}

/** 📑 Renders the BUILD file whose declarations alone define every action, its inputs and its cache policy. */
export function renderBazelBuildV1(input:{actions:readonly (BazelActionV1&{sources?:string;orchestrated?:true;implementation?:{file:string;identity:string}})[];groups:ReadonlyMap<string,BazelSourceGroupV1>;bun:string;sourceIdentity:string;adapterIdentity?:string;extension:string;execution?:string;remote?:boolean;trees?:readonly string[]}):string{
 if(input.actions.some(action=>action.orchestrated)&&!input.adapterIdentity)throw new Error("Orchestrated Bazel actions require the adapter identity\nOrchestrierte Bazel-Aktionen benötigen die Adapter-Identität");
 const quote=(value:string)=>JSON.stringify(value),list=(values:readonly string[])=>values.length?"[\n"+values.map(value=>"        "+quote(value)+",").join("\n")+"\n    ]":"[]",labels=(values:readonly string[])=>list(values.map(value=>":"+value)),order=(left:string,right:string)=>left<right?-1:left>right?1:0;
 const symbols=["repo_launch","repo_noop","repo_task",...(input.actions.some(action=>action.kind==="test")?["repo_test"]:[]),...(input.actions.some(action=>action.kind==="hermetic")?["repo_hermetic_task"]:[]),...(input.trees?.length?["repo_hermetic_modules"]:[]),...(input.execution===undefined?[]:["repo_bun_toolchain"])].sort(order),lines=[`load(":tasks.bzl", ${symbols.map(quote).join(", ")})`,""];
 if(input.execution!==undefined)lines.push(input.execution);
 for(const label of input.trees??[])lines.push("repo_hermetic_modules(",`    name = ${quote(label)},`,`    manifest = ${quote(label+".json")},`,`    runner = ${quote("hermetic-modules.mjs")},`,")","");
 for(const[name,sources]of [...input.groups].sort(([left],[right])=>order(left,right)))lines.push("filegroup(",`    name = ${quote(name)},`,`    srcs = ${list([...sources.groups.map(group=>":"+group),...sources.files.map(path=>sources.view==="alias"?bazelSourceAliasLabelV1(path):bazelSourceLabelV1(path))])},`,")","");
 for(const action of [...input.actions].sort((left,right)=>order(left.label,right.label))){
  const attributes:[string,string][]=[["name",quote(action.label)]];
    if(action.kind==="noop")attributes.push(["deps",labels(action.restore)]);
  else if(action.kind==="hermetic"){
   attributes.push(["manifest",quote(action.label+".json")]);
   if(action.sources)attributes.push(["srcs",list([":"+action.sources])]);
   attributes.push(["deps",labels(action.restore)],["runner",quote("hermetic-runner.mjs")],["identity",quote(action.id)]);
   if(action.modules)attributes.push(["modules",quote(":"+action.modules)]);
   if(action.service)attributes.push(["worker","True"],["mnemonic",quote(HERMETIC_SERVICES_V1.mnemonic)]);
   if(input.remote)attributes.push(["exec_compatible_with",'[":exec_pool_remote"]']);
  }else{
   const file=action.orchestrated?"adapter.json":action.implementation?.file??"implementation.json",identity=action.orchestrated?input.adapterIdentity!:action.implementation?.identity??input.sourceIdentity,launch=action.kind==="launch",reason=launch?actions.kinds.launcher.reason:action.kind==="test"?actions.kinds.test.reason:actions.kinds.task.reason;
   attributes.push(["manifest",quote(action.label+".json")]);
   if(!launch)attributes.push(["fingerprint",quote(action.label+actions.fingerprints.value)]);
   if(action.sources)attributes.push(action.test?.witness?["witnesses",list([":w_"+action.sources+bazelWitnessFilesV1.suffix])]:["srcs",list([":"+action.sources])]);
   attributes.push(["deps",labels(action.restore)],["runner",quote("📜️script.ts")],["source",quote(file)],["source_identity",quote(identity)],["runtime",quote(input.bun)]);
   if(launch)attributes.push(["extension",quote(input.extension)]);else{attributes.push(["identity",quote(action.id)]);if(action.worker)attributes.push(["mnemonic",quote(action.worker.mnemonic)],["multiplex",action.worker.multiplex?"True":"False"]);}
   if(action.kind==="test")attributes.push(["extension",quote(input.extension)],["args",list(["📜️script.ts",file,identity,"birth-test",action.label+".json",...action.restore.map(label=>label+".snapshot")])]);
   if(action.kind==="test"){if(!action.test)throw new Error("A Bazel test action requires its test class: "+action.id);attributes.push(...bazelTestAttributesV1(action.test).map(([key,value])=>[key,value] as [string,string]));}
   if(action.exclusive)attributes.push(["exclusive","True"]);attributes.push(["cache",action.cache.cache?"True":"False"]);
   if(action.cache.reason)attributes.push(["uncached_reason",quote(action.cache.reason)]);
   attributes.push(["host_state",quote(reason)]);
  }
  lines.push(`${action.kind==="noop"?"repo_noop":action.kind==="launch"?"repo_launch":action.kind==="hermetic"?"repo_hermetic_task":action.kind==="test"?"repo_test":"repo_task"}(`,...attributes.map(([key,value])=>`    ${key} = ${value},`),")","");
 }
 return lines.join("\n");
}

/** 🗝️ Builds the content-stable task manifest: it names the task and the implementation identity but no namespace, workspace or runtime path. */
export function bazelManifestV1(task:BazelTaskV1,implementation:Pick<BazelImplementationV1,"sha256"|"loaderSha256">,orchestration?:object):BazelTaskManifestV1{
 const manifest:BazelTaskManifestV1={version:1,task,implementation:{version:1,sha256:implementation.sha256,loaderSha256:implementation.loaderSha256},...(orchestration?{orchestration}:{})};
 if(validateJsonSchemaSubset(manifestSchema,manifest).length)throw new Error(`Closed Bazel task manifest required: ${task.id}`);
 return manifest;
}

/** 🪢 Publishes the live runtime beside the immutable implementation, outside every action key: only the declared allowlist of the action environment channel, never an ambient desktop, agent, session or credential variable. */
async function writeBazelRuntimeV1(workspace:string,root:string,environment:NodeJS.ProcessEnv,declared:ReadonlySet<string>):Promise<void>{
 const value:BazelRuntimeV1={version:1,workspace:root,environment:bazelActionEnvironmentV1(environment,declared)};
 if(validateJsonSchemaSubset(runtimeSchema,value).length)throw new Error("Closed Bazel runtime channel required");
 const path=join(workspace,"runtime.json");await writeFile(path,JSON.stringify(value),{mode:0o600});await chmod(path,0o600);
}

/** 🛂️ Renders the platform profile of the selected output base, prints its warnings and refuses before Bazel starts when this host cannot run it. */
/** 📏️ Reads the planner's own bounded path measurement from its immutable session workspace. */
async function readBazelPathsV1(workspace:string):Promise<BazelPathClosureV1>{
 const value=JSON.parse((await readBazelBirthFileV1(join(workspace,"paths.json"),plannerSchema.definitions.Policy.const.maximumDataBytes,()=>{})).toString("utf8")) as {version?:unknown;closure?:Record<string,{units?:unknown;bytes?:unknown}>};
 const size=(row:{units?:unknown;bytes?:unknown}|undefined)=>{if(!row||!Number.isSafeInteger(row.units)||!Number.isSafeInteger(row.bytes)||(row.units as number)<0||(row.bytes as number)<0)throw new Error("Closed Bazel path measurement required");return Object.freeze({units:row.units as number,bytes:row.bytes as number});};
 if(value.version!==1||!value.closure)throw new Error("Closed Bazel path measurement required");
 return Object.freeze({alias:size(value.closure.alias),real:size(value.closure.real)});
}
function requireBazelPlatformProfileV1(cache:{readonly startup:readonly string[]},closure:BazelPathClosureV1){
 const profile=bazelPlatformProfileV1({platform:process.platform,arch:process.arch,container:process.platform==="linux"&&process.env.DEVCONTAINER==="true",outputBase:cache.startup.find(flag=>flag.startsWith("--output_base="))!.slice("--output_base=".length),bun:process.execPath,longPaths:process.platform==="win32"?(readNativeWindowsLongPathsEnabledV1()?"enabled":"disabled"):"unprobed",closure});
 for(const warning of profile.warnings)console.warn(`[bazel] warning: ${warning}`);
 if(profile.refusals.length)throw new Error(`Bazel platform profile refused:\n${profile.refusals.join("\n")}`);
 return profile;
}

/** 🧊️ Identifies the full bounded captured executable closure. */
export async function bazelImplementationIdentityV1(root:string,entry:string,invocation:ScriptInvocation):Promise<string>{return buildSourceClosureIdentityV1(await captureBuildSourceClosureV1(root,entry,invocation));}

/** 🦀️ The resolution identity of every crate a plan locks, keyed by its closure marker: the locked dependency slice, what the crate and the crates it compiles with inherit from their workspaces, the pinned toolchain and the Cargo configuration; the same digest the nx hasher computes, read once under one batch. */
export async function bazelCargoResolutionsV1(root:string,markers:readonly BazelClosureMarkerV1[],closures:BazelClosuresV1,control:ResourceLeaseControl):Promise<ReadonlyMap<string,string>>{
 const locks=markers.filter(row=>row.kind==="lock"),manifests=[...new Set(locks.map(row=>closures.files(row)[0]!))];
 if(!manifests.length)return new Map();
 const digests=await selectedCargoResolutionDigests(root,manifests,control);
 return new Map(locks.map(row=>[row.key,digests.get(closures.files(row)[0]!)!]));
}

/** 🏃️ Runs the command of one runtime input; under the witness the spawn is allowed and the digest of its output is observed, so that a later run can ask the same question again. */
function bazelRuntimeStdoutV1(root:string,runtime:string,original:NodeJS.ProcessEnv,phaseControl:ResourceLeaseControl,capture?:BazelCommandCapturerV1):Promise<string>{
 const run=()=>runBazelRuntimeCommandV1(root,runtime,original,phaseControl,...(capture?[capture]:[])),witness=worldWitnessV1();
 if(!witness)return run();
 return witness.allow("runtime",async()=>{const{stdout,subject}=await measureBazelRuntimeRowV1({root,runtime,environment:original,run});witness.observe("x",subject,hash(JSON.stringify(stdout)));return stdout;});
}

/** 📖️ The head of a task fingerprint, what the planner decides and Bazel cannot read from declared files: host identity, implementation, declared environment and runtime commands (each command runs once per distinct text and build mode, like Nx's runtime hasher); the identities of the paths without a declarable label follow in {@link bazelTaskFingerprintV1}. `host` names the environment the task environment is issued from and the runtime command capturer; both default to the live process. */
export async function bazelTaskFingerprintHeadV1(root:string,graph:BuildGraphV1,task:BazelTaskV1,memo:Map<string,Promise<string>>,invocation:ScriptInvocation,phaseControl:ResourceLeaseControl,cached:boolean,implementation:string,exactClosures:BazelClosuresV1|undefined,resolutions:ReadonlyMap<string,string>,host:Readonly<{environment:NodeJS.ProcessEnv;capture?:BazelCommandCapturerV1}>={environment:process.env}):Promise<string>{
 const inputs=cached&&task.definition.execution.kind!=="noop"?bazelTaskInputsV1(graph,task,exactClosures):[],digest=createHash("sha256");
 const original=issueBazelTaskEnvironmentV1(root,invocation,task,bazelTaskBaseEnvironmentV1(root,task,host.environment));digest.update(JSON.stringify({platform:process.platform,arch:process.arch,bun:runtimeIdentityV1().version,mode:original.SEMIO_BUILD_MODE}));digest.update(implementation);if(bazelCargoClassV1(task)){const key="\0toolchain";let known=memo.get(key);if(!known){known=bazelCargoToolchainDigestV1(root,original);memo.set(key,known);}digest.update(await known);}if(bazelGoClassV1(task)){const key="\0go";let known=memo.get(key);if(!known){known=bazelGoToolchainDigestV1({...host.environment,...original});memo.set(key,known);}digest.update(await known);}{const kind=bazelNativeToolchainClassV1(task);if(kind!==undefined){const key="\0native\0"+kind+"\0"+task.root;let known=memo.get(key);if(!known){known=Promise.resolve(bazelNativeToolchainDigestV1(kind,{...host.environment,...original},task.root));memo.set(key,known);}digest.update(await known);}}
 for(const input of inputs){if(typeof input!=="object"||!input)continue;const row=input as Record<string,unknown>;if(typeof row.runtime==="string"){const key="\0runtime\0"+row.runtime+"\0"+original.SEMIO_BUILD_MODE;let stdout=memo.get(key);if(!stdout){stdout=bazelRuntimeStdoutV1(root,row.runtime,original,phaseControl,host.capture);memo.set(key,stdout);}digest.update(JSON.stringify({runtime:row.runtime,stdout:await stdout}));}else if(typeof row.env==="string"){const lock=bazelClosureMarkerV1(row);if(lock?.kind==="lock"){const resolution=resolutions.get(lock.key);if(resolution===undefined)throw new Error("Bazel Cargo resolution identity required: "+lock.key);digest.update(JSON.stringify({resolution}));}else digest.update(JSON.stringify({env:row.env,value:original[row.env]??null}));}}
 return digest.digest("hex");
}

/** 🪙️ The fingerprint of one task: its head followed by the identity of every hashed path in path order; the publisher computes it after every plan, so it follows the bytes while the plan follows the file set. */
export async function bazelTaskFingerprintV1(root:string,head:string,files:readonly string[],memo:Map<string,Promise<string>>,signal:AbortSignal):Promise<string>{
 const digest=createHash("sha256").update(head);
 for(const path of [...files].sort()){signal.throwIfAborted();let identity=memo.get(path);if(!identity){identity=bazelSourceIdentityV1(join(root,path),signal);memo.set(path,identity);}digest.update(path+"\0"+await identity+"\0");}
 return digest.digest("hex");
}

/** 🔄️ Publishes what a plan leaves to its publisher, after a fresh plan and after a reused one: captures the planned sources into the workspace (an unchanged file keeps its copy), writes every input witness of the witness plan from the capture manifest (rewritten only when its digest moved) and writes `<label>.input` from every fingerprint plan by hashing its paths now (an uncached task gets a fresh value every time), so a content edit refreshes copies and fingerprints while the plan stays reusable. A planned file that vanished is a concurrent edit: the plan record is removed so that the retry plans again. */
export async function refreshBazelWorkspaceSourcesV1(root:string,workspace:string,labels:readonly string[],invocation:ScriptInvocation,pool?:string,verbose=false):Promise<{captured:number;reused:number;fingerprints:number}>{
 const planned=await readBazelSourceSnapshotPlanV1(workspace),snapshot=await profilePhaseV1("bazel.source-snapshot",()=>captureBazelSourceSnapshotV1({root,directory:workspace,...pool===undefined?{}:{pool},files:planned.files,real:new Set(planned.real),views:{alias:aliasRule.link,real:actions.sources.link},alias:directory=>bazelSourceAliasV1(directory),check:()=>checkScriptInvocation(invocation),progress:async()=>{await advanceScriptInvocation(invocation,"bazel:source-snapshot","running");await invocation.control.yieldContinuation();checkScriptInvocation(invocation);}}));
 if(verbose||snapshot.vanished.length)console.log(renderBazelSourceSnapshotV1(snapshot,resolveLanguageV1(CATALOG_LANGUAGES_V1,[],process.env).language));
 if(snapshot.vanished.length){await removeBazelPlanRecordV1(workspace);throw concurrentEditV1("vanished",snapshot.vanished[0]!,undefined,"snapshot");}
 const witnessPlan=await readBazelWitnessPlanV1(workspace);
 if(witnessPlan)await profilePhaseV1("bazel.witness-refresh",async()=>{for(const[name,text]of bazelWitnessFilesOfPlanV1(witnessPlan,await readBazelSourceSnapshotV1(workspace)))await writeChanged(join(workspace,name),text);});
 const memo=new Map<string,Promise<string>>();let fingerprints=0;
 await profilePhaseV1("bazel.fingerprint-refresh",async()=>{for(const label of [...new Set(labels)].sort()){
  checkScriptInvocation(invocation);let text:string;try{text=await readFile(join(workspace,label+actions.fingerprints.plan),"utf8");}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")continue;throw error;}
  const plan=JSON.parse(text) as {head:string;cached:boolean;files:string[]};if(validateJsonSchemaSubset(fingerprintPlanSchema,plan).length)throw refuseBuildV1("invalid","bazel.fingerprint-plan-invalid",{label});
  await writeChanged(join(workspace,label+actions.fingerprints.value),plan.cached?await bazelTaskFingerprintV1(root,plan.head,plan.files,memo,invocation.control.signal):hash(randomUUID()));fingerprints++;
 }});
 return {captured:snapshot.captured,reused:snapshot.reused,fingerprints};
}

/** ✍️ Keeps unchanged graph inputs stable for Bazel's own incremental analysis. */
async function writeChanged(path:string,contents:string):Promise<void>{
 try{if(await readFile(path,"utf8")===contents)return;}catch(error){if((error as NodeJS.ErrnoException).code!=="ENOENT")throw error;}
 await mkdir(dirname(path),{recursive:true});const temporary=path+`.${process.pid}.tmp`;await writeFile(temporary,contents);await rename(temporary,path);
}

/** 📝️ Publishes bounded readonly inputs without following a previous leaf or replacing primary failures. */
async function writeBazelImmutableInputV1(path:string,contents:string,maximumBytes:number,original:ScriptInvocation):Promise<void>{
 checkScriptInvocation(original);if(path.length>repositoryPathUnits||Buffer.byteLength(contents)>maximumBytes)throw new Error("Finite immutable Bazel input required");let before:import("node:fs").BigIntStats|undefined;try{before=await lstat(path,{bigint:true});checkScriptInvocation(original);if(!before.isFile()||before.isSymbolicLink()||before.nlink!==1n)throw new Error("Owned immutable Bazel input required");const prior=await readBazelBirthFileV1(path,maximumBytes,()=>checkScriptInvocation(original));if(prior.equals(Buffer.from(contents)))return;}catch(error){checkScriptInvocation(original);if((error as NodeJS.ErrnoException).code!=="ENOENT")throw error;}const temporary=path+"."+randomUUID().slice(0,8)+".tmp";if(temporary.length>repositoryPathUnits)throw new Error("Immutable Bazel input path exceeds "+repositoryPathUnits+" characters");const file=await open(temporary,"wx",0o400);await withBazelTaskCleanupV1(async()=>{await withBazelTaskCleanupV1(async()=>{const bytes=Buffer.from(contents);for(let offset=0;offset<bytes.length;){checkScriptInvocation(original);const count=Math.min(bazelLimits.writeChunkBytes,bytes.length-offset);let written=0;while(written<count){const row=await file.write(bytes,offset+written,count-written,offset+written);checkScriptInvocation(original);if(!row.bytesWritten)throw new Error("Bazel immutable input write made no progress");written+=row.bytesWritten;}offset+=count;}await file.sync();checkScriptInvocation(original);},()=>file.close());if(before){const expected=before,previous=await open(path,constants.O_RDONLY|(constants.O_NOFOLLOW??0));await withBazelTaskCleanupV1(async()=>{const facts=await previous.stat({bigint:true});checkScriptInvocation(original);if(!facts.isFile()||facts.dev!==expected.dev||facts.ino!==expected.ino||facts.nlink!==1n)throw new Error("Immutable Bazel input changed before replacement");await previous.chmod(0o600);checkScriptInvocation(original);},()=>previous.close());}checkScriptInvocation(original);await rename(temporary,path);checkScriptInvocation(original);},async()=>{try{await rm(temporary);}catch(error){if((error as NodeJS.ErrnoException).code!=="ENOENT")throw error;}});
}

/** 📁️ Both captured executable closures of a workspace: the narrow implementation that every ordinary action runs, and the adapter that plans and runs the orchestrated tasks. */
export interface BazelImplementationsV1{implementation:BazelImplementationV1;adapter:BazelImplementationV1;scopes:Readonly<Record<string,BazelImplementationV1>>}

/** 📤️ The implementation of a generated workspace with its planned tasks; the adapter is named whenever the planner generated it. */
export type BazelPublicationV1={workspace:string;plan:BazelTaskPlanV1;implementation:BazelImplementationV1;adapter?:BazelImplementationV1;scopes?:Readonly<Record<string,BazelImplementationV1>>};

/** 🔬️ What the implementation captures: its whole closure; an action class whose runtime trace proved a narrow scope (`./🎬️scopes`) runs from the snapshot of that scope instead. */
const bazelImplementationScopeV1:BuildSourceScopeV1={kind:"closure"};

/** 🆔️ Names the entry module of the narrow implementation, relative to the checkout. */
export function bazelImplementationEntryV1(root:string):string{return slash(relative(root,join(dirname(import.meta.filename),"🎬️executor","🟦️.ts")));}

/** 🗺️ Tells whether a task orchestrates children and therefore runs in the adapter, which alone carries the planner. */
export function bazelTaskOrchestratedV1(graph:BuildGraphV1,task:BazelTaskV1):boolean{
 const delegation=(graph.projects[task.project]?.targets[task.target]?.metadata as {semio?:{execution?:{kind?:string;children?:unknown}}}|undefined)?.semio?.execution;
 return buildOrchestrationDelegatesV1(delegation);
}

/** 🎬️ Assigns every ordinary action of a plan the id of the proven scope of its class (the parent that publishes the scopes counts hermetic actions as tasks too, because a hermetic task whose path budget fails runs on the host as a task); an action of a class without a proven scope keeps the full executor closure and has no entry, and `SEMIO_BUILD_IMPLEMENTATION_SCOPE=closure` assigns nothing at all. */
export function bazelScopeAssignmentsV1(graph:BuildGraphV1,plan:BazelTaskPlanV1,actions:ReadonlyMap<string,BazelActionV1>,environment:Readonly<Record<string,string|undefined>>=process.env,hermeticAsTask=false):ReadonlyMap<string,string>{
 const assigned=new Map<string,string>();if(environment.SEMIO_BUILD_IMPLEMENTATION_SCOPE==="closure")return assigned;
 const rows=bazelScopesFromEnvironmentV1(environment);
 for(const[id,action]of actions){if(action.kind==="noop"||action.kind==="hermetic"&&!hermeticAsTask)continue;const task=plan.tasks[id]!;if(bazelTaskOrchestratedV1(graph,task))continue;const row=bazelScopeOfV1(bazelActionClassV1(task,action.kind==="hermetic"?"task":action.kind,workerActionKindV1(workerPolicy,task.target,task.definition.continuous===true)),rows);if(row)assigned.set(id,row.id);}
 return assigned;
}

/** ⚒️ Picks the captured implementation an ordinary action runs: the snapshot of its proven scope, or the full executor closure when it has none or the scope could not be captured (a declared root or leaf that an edit moved away). */
function bazelScopedImplementationV1(implementation:BazelImplementationV1,scopes:Readonly<Record<string,BazelImplementationV1>>,id:string|undefined):BazelImplementationV1{
 return id===undefined?implementation:scopes[id]??implementation;
}

/** 🔌️ Refuses an orchestrated task when its workspace was generated without the adapter. */
function requireBazelAdapterV1(adapter:BazelImplementationV1|undefined):BazelImplementationV1{
 if(!adapter)throw new Error("Orchestrated Bazel tasks require the adapter implementation\nOrchestrierte Bazel-Tasks benötigen die Adapter-Implementierung");
 return adapter;
}

/** 🪞️ Captures one implementation and splits it by the scheduling domains its scope opted into: the keyed part carries the whole identity, the overlay holds the scheduling files that no action key covers; a capture without domains is its own keyed part. */
export async function captureBazelImplementationV1(root:string,entry:string,original:ScriptInvocation,scope?:BuildSourceScopeV1,scheduling:readonly string[]=[]){
 const captured=await captureBuildSourceClosureV1(root,entry,original,scope),contents=buildSourceClosureContentsV1(captured)!,split=scheduling.length?splitBuildSourceClosureV1(captured,scheduling):{keyed:captured,overlay:undefined};
 attachBuildSourceClosureContentsV1(split.keyed,contents);if(split.overlay)attachBuildSourceClosureContentsV1(split.overlay,contents);
 return split;
}

/** 📦️ Publishes both finite immutable executable input sets while the workspace writer is held; a scope with scheduling domains also publishes the unkeyed overlay beside its snapshot, and a scope without one removes a stale overlay. */
export async function publishBazelImplementationV1(root:string,workspace:string,original:ScriptInvocation,scopeIds:readonly string[]=[]):Promise<BazelImplementationsV1>{
 const publish=async(entry:string,file:string,scope?:BuildSourceScopeV1,scheduling:readonly string[]=[])=>{const {keyed,overlay}=await captureBazelImplementationV1(root,entry,original,scope,scheduling),snapshot=buildSourceClosureTextV1(keyed),pinned=(pinBuildSourceClosureV1(keyed,contentStoreDirectoryV1(root),"bazel-"+file),overlay?pinBuildSourceClosureV1(overlay,contentStoreDirectoryV1(root),"bazel-"+buildSchedulingOverlayNameV1(file)):undefined),value:BazelImplementationV1={version:1,snapshot:join(workspace,file),runner:join(workspace,"📜️script.ts"),sha256:snapshot.sha256,loaderSha256:hash(buildSourceClosureLoaderV1)};void pinned;requireBazelImplementationV1(value,value);await writeBazelImmutableInputV1(value.snapshot,snapshot.text,sourceClosureSchema.definitions.Policy.const.maximumSnapshotBytes,original);const overlayPath=join(workspace,buildSchedulingOverlayNameV1(file));if(overlay)await writeBazelImmutableInputV1(overlayPath,JSON.stringify(overlay),bazelLimits.immutableInputBytes,original);else await rm(overlayPath,{force:true});return value;};
 const adapter=await publish(slash(relative(root,import.meta.filename)),"adapter.json"),implementation=await publish(bazelImplementationEntryV1(root),"implementation.json",bazelImplementationScopeV1);
 const scopes:Record<string,BazelImplementationV1>={},rows=bazelScopesFromEnvironmentV1(process.env);for(const id of [...scopeIds].sort())try{const row=bazelScopeByIdV1(id,rows);scopes[id]=await publish(bazelImplementationEntryV1(root),`implementation.${id}.json`,row.scope,row.scheduling);}catch(error){if(!(isRepoErrorV1(error)&&error.key==="build.closure.source-not-admitted")&&(error as NodeJS.ErrnoException)?.code!=="ENOENT")throw error;console.warn(`[bazel] implementation scope ${id} is out of date (${String((error as Error).message).slice(0,bazelLimits.scopeReasonCharacters)}), its actions keep the full executor closure\n[bazel] Implementierungs-Scope ${id} ist veraltet, seine Aktionen behalten den vollen Executor-Abschluss`);}
 await writeBazelImmutableInputV1(adapter.runner,buildSourceClosureLoaderV1,bazelLimits.immutableInputBytes,original);
 return {implementation,adapter,scopes};
}

const STARLARK_RULES=bazelResourceSetsV1(BUILD_HOST_CAPACITY_POLICY_V1.kinds)+`def _requirements(ctx, worker = False):
    requirements = {"no-remote-exec": "1"}
    if worker:
        requirements["supports-workers"] = "1"
        requirements["requires-worker-protocol"] = "json"
        requirements["supports-worker-cancellation"] = "1"
        if ctx.attr.multiplex:
            requirements["supports-multiplex-workers"] = "1"
    if ctx.attr.host_state:
        requirements["no-sandbox"] = "1"
    if not ctx.attr.cache:
        if not ctx.attr.uncached_reason:
            fail("An uncached action requires a reason: " + ctx.label.name)
        requirements["no-cache"] = "1"
    return requirements

def _task_impl(ctx):
    output = ctx.actions.declare_directory(ctx.label.name + ".snapshot")
    snapshots = [dep[DefaultInfo].files.to_list()[0] for dep in ctx.attr.deps]
    request = ctx.actions.args()
    request.use_param_file("@%s", use_always = True)
    request.set_param_file_format("multiline")
    request.add(ctx.file.manifest.path)
    request.add(output.path)
    request.add_all([snapshot.path for snapshot in snapshots])
    ctx.actions.run(executable = ctx.attr.runtime, arguments = [ctx.file.runner.path, ctx.file.source.path, ctx.attr.source_identity, "work-action", request], inputs = depset([ctx.file.manifest, ctx.file.fingerprint] + snapshots, transitive = [src[DefaultInfo].files for src in ctx.attr.srcs]), tools = [ctx.file.runner, ctx.file.source], outputs = [output], mnemonic = ctx.attr.mnemonic, progress_message = ctx.attr.identity, execution_requirements = _requirements(ctx, True), use_default_shell_env = True, env = {"BUN_RUNTIME_TRANSPILER_CACHE_PATH": "0"}, resource_set = cargo_resources if ctx.attr.exclusive else _RESOURCE_SETS.get(ctx.attr.mnemonic))
    return [DefaultInfo(files = depset([output]))]

repo_task = rule(implementation = _task_impl, attrs = {"manifest": attr.label(allow_single_file = True), "fingerprint": attr.label(allow_single_file = True), "srcs": attr.label_list(allow_files = True), "deps": attr.label_list(), "runner": attr.label(allow_single_file = True), "source": attr.label(allow_single_file = True), "source_identity": attr.string(mandatory = True), "runtime": attr.string(mandatory = True), "identity": attr.string(mandatory = True), "mnemonic": attr.string(mandatory = True), "multiplex": attr.bool(default = False), "cache": attr.bool(default = False), "uncached_reason": attr.string(), "host_state": attr.string(), "exclusive": attr.bool(default = False)})

def _test_impl(ctx):
    launcher = ctx.actions.declare_file(ctx.label.name + ctx.attr.extension)
    ctx.actions.run(executable = ctx.attr.runtime, arguments = [ctx.file.runner.path, ctx.file.source.path, ctx.attr.source_identity, "birth-launcher", ctx.file.manifest.path, launcher.path], inputs = [ctx.file.manifest, ctx.file.runner, ctx.file.source], outputs = [launcher], mnemonic = "RepoTestLauncher", execution_requirements = _requirements(ctx), use_default_shell_env = True, env = {"BUN_RUNTIME_TRANSPILER_CACHE_PATH": "0"})
    dependencies = [dep[DefaultInfo].files.to_list()[0] for dep in ctx.attr.deps]
    witnesses = [witness[DefaultInfo].files for witness in ctx.attr.witnesses]
    runfiles = ctx.runfiles(files = dependencies + [ctx.file.manifest, ctx.file.fingerprint, ctx.file.runner, ctx.file.source], transitive_files = depset(transitive = [src[DefaultInfo].files for src in ctx.attr.srcs] + witnesses))
    return [DefaultInfo(executable = launcher, runfiles = runfiles), testing.ExecutionInfo(_requirements(ctx))]

repo_test = rule(implementation = _test_impl, test = True, attrs = {"manifest": attr.label(allow_single_file = True), "fingerprint": attr.label(allow_single_file = True), "srcs": attr.label_list(allow_files = True), "witnesses": attr.label_list(allow_files = True), "deps": attr.label_list(), "runner": attr.label(allow_single_file = True), "source": attr.label(allow_single_file = True), "source_identity": attr.string(mandatory = True), "runtime": attr.string(mandatory = True), "identity": attr.string(mandatory = True), "extension": attr.string(default = ""), "cache": attr.bool(default = False), "uncached_reason": attr.string(), "host_state": attr.string()})

def _noop_impl(ctx):
    marker = ctx.actions.declare_file(ctx.label.name + ".noop")
    ctx.actions.write(marker, "")
    return [DefaultInfo(files = depset([marker], transitive = [dep[DefaultInfo].files for dep in ctx.attr.deps]))]

repo_noop = rule(implementation = _noop_impl, attrs = {"deps": attr.label_list()})

def _launch_impl(ctx):
    launcher = ctx.actions.declare_file(ctx.label.name + ctx.attr.extension)
    ctx.actions.run(executable = ctx.attr.runtime, arguments = [ctx.file.runner.path, ctx.file.source.path, ctx.attr.source_identity, "birth-launcher", ctx.file.manifest.path, launcher.path], inputs = [ctx.file.manifest, ctx.file.runner, ctx.file.source], outputs = [launcher], mnemonic = "RepoLauncher", execution_requirements = _requirements(ctx), env = {"BUN_RUNTIME_TRANSPILER_CACHE_PATH": "0"})
    dependencies = [dep[DefaultInfo].files.to_list()[0] for dep in ctx.attr.deps]
    return [DefaultInfo(executable = launcher, runfiles = ctx.runfiles(files = dependencies + [ctx.file.manifest, ctx.file.runner, ctx.file.source]))]

repo_launch = rule(implementation = _launch_impl, executable = True, attrs = {"manifest": attr.label(allow_single_file = True), "deps": attr.label_list(), "runtime": attr.string(mandatory = True), "runner": attr.label(allow_single_file = True), "source": attr.label(allow_single_file = True), "source_identity": attr.string(mandatory = True), "extension": attr.string(default = ""), "cache": attr.bool(default = False), "uncached_reason": attr.string(), "host_state": attr.string()})
`;

/** ⚙️ Resolves the provisioned bun executables the hermetic actions of a plan run under, or nothing when the plan has none; a missing executable fails closed before Bazel starts. */
export function bazelExecutionPlanV1(toolsRoot:string,emitted:ReadonlyMap<string,BazelActionV1>,environment:Readonly<Record<string,string|undefined>>,host=bazelExecutionPlatformV1(process.platform,process.arch)):BazelExecutionPlanV1|undefined{
 if(![...emitted.values()].some(action=>action.kind==="hermetic"))return undefined;
 const remote=bazelRemoteExecutionV1(environment,host),ids=[...new Set([host.id,...(remote?[remote.platform]:[])])];
 return{host:host.id,...(remote?{remote:{platform:remote.platform,properties:remote.properties}}:{}),tools:Object.fromEntries(ids.map(id=>{const path=bazelBunStorePathV1(toolsRoot,id);if(!existsSync(path))throw new Error(`Pinned Bun ${id} is not prepared for hermetic actions`);return [id,path];}))};
}

/** 📨️ Carries finite task data to the captured planner without granting authority through JSON. */
/** 🔗️ The digest of the graph a plan is made from: the one the kernel pinned for this run, or the digest of the graph itself. */
const bazelGraphDigestsV1=new WeakMap<object,string>();
function bazelGraphDigestV1(graph:BuildGraphV1):string{
 const declared=process.env.SEMIO_BUILD_GRAPH_DIGEST;if(declared!==undefined&&/^[a-f0-9]{64}$/u.test(declared))return declared;
 let known=bazelGraphDigestsV1.get(graph);if(!known){known=hash(JSON.stringify(graph));bazelGraphDigestsV1.set(graph,known);}return known;
}

/** ♻️ What a plan reuse decision hands back: the finished publication of an earlier identical plan, or the facts the planner run needs to leave a record behind. */
export interface BazelPlanReuseV1{result?:BazelPublicationV1&Pick<BazelImplementationsV1,"adapter">;record?:{key:string;ignore:ReadonlySet<string>;preload:string;out:string;cursor?:string;proven?:readonly BazelPlanOutputV1[]}}

/** ⚖️ Decides whether the planner has to run: the key of everything the plan is a function of must be the same as the key of the last plan in this slot, the planner's witness of the world must still hold, and the workspace must be as the planner left it; then the earlier publication is returned and the planner child never starts. `SEMIO_REPO_PLAN_REUSE=off` always plans, `verify` always plans and reports when the earlier plan would have differed. */
export async function prepareBazelPlanReuseV1(root:string,graph:BuildGraphV1,request:BazelTaskRequestV1,planned:BazelTaskPlanV1,invocation:ScriptInvocation,phaseControl:ResourceLeaseControl,workspace:string,scopeIds:readonly string[],emitted:ReadonlyMap<string,BazelActionV1>,identity:string|undefined=(import.meta as {semioCapturedImplementationIdentity?:string}).semioCapturedImplementationIdentity):Promise<BazelPlanReuseV1>{
 const mode=readWorldWitnessSwitchV1(process.env),language=resolveLanguageV1(CATALOG_LANGUAGES_V1,[],process.env).language,say=(table:"Messages"|"Reasons",name:string,values:Record<string,string|number>={})=>console.log(renderWorldWitnessTextV1(table,language,name,values));
 if(mode==="off"||identity===undefined){await removeBazelPlanRecordV1(workspace);return {};}
 const preload=worldWitnessPreloadV1(),ignore=new Set([...Object.values(planned.tasks).map(task=>task.label+actions.fingerprints.value),...bazelSourceSnapshotEntriesV1({alias:aliasRule.link,real:actions.sources.link})]);
 const keyParts={version:1,root,workspace,request:bazelPlanJobFreeV1(request),graph:bazelGraphDigestV1(graph),executor:identity,scopes:{ids:scopeIds,rows:hash(JSON.stringify(bazelScopesFromEnvironmentV1(process.env)))},capabilities:bazelPlanJobFreeV1(readIssuedScriptProcessEnvelopeV1(invocation).capabilities),runtime:{execPath:process.execPath,bun:runtimeIdentityV1().version,platform:process.platform,arch:process.arch},preload:hash(preload)},key=bazelPlanKeyV1(keyParts);appendBazelPlanKeyPartsV1(process.env.SEMIO_REPO_PLAN_KEY_PARTS,key,keyParts);
 const started=performance.now(),ports={
  git:async(subject:string,expected:string)=>(await bazelTrackedDigestV1(root,JSON.parse(subject) as string[],phaseControl.signal))===expected,
  ignore:async(_subject:string,expected:string)=>(await bazelIgnoreSourcesDigestV1(root,phaseControl.signal))===expected,
  runtime:async(subject:string,expected:string)=>{
   const task=Object.values(planned.tasks)[0];if(!task)return false;
   const original=issueBazelTaskEnvironmentV1(root,invocation,task,bazelTaskBaseEnvironmentV1(root,task,process.env));
   return checkBazelRuntimeRowV1({root,subject,expected,environment:original,run:runtime=>runBazelRuntimeCommandV1(root,runtime,original,phaseControl),digest:stdout=>hash(JSON.stringify(stdout))});
  },
 };
 const verdict=await profilePhaseV1("bazel.reuse",()=>checkBazelPlanReuseV1({workspace,key,ignore,signal:phaseControl.signal,root,ports,environment:scriptInvocationEnvironment(invocation,process.env),progress:()=>advanceScriptInvocation(invocation,"bazel:plan-reuse","running")}));
 if(verdict.reuse&&mode==="on"){
  const seconds=((performance.now()-started)/1000).toFixed(1);profileMarkV1("bazel.plan","reused");
  say("Messages","reused",{observations:verdict.checked,age:Math.round((Date.now()-verdict.receipt.recordedAtMs)/1000),seconds});
  const scopes=verdict.receipt.scopes;
  return {result:{workspace,plan:planned,implementation:verdict.receipt.implementation,adapter:verdict.receipt.adapter,...(Object.keys(scopes).length?{scopes}:{})}};
 }
 await removeBazelPlanRecordV1(workspace);profileMarkV1("bazel.plan","planned");
 if(!verdict.reuse&&verdict.reason!=="absent")say("Messages","replanned",{reason:renderWorldWitnessTextV1("Reasons",language,verdict.reason==="world"?"world":verdict.reason,{kind:verdict.kind??"",subject:verdict.subject??""})});
 await writeChanged(join(workspace,bazelPlanFilesV1.preload),preload);
 const cursor=await takeBazelPlanCursorV1(root,phaseControl.signal);
 return {record:{key,ignore,preload:join(workspace,bazelPlanFilesV1.preload),out:join(workspace,bazelPlanFilesV1.witness),...(cursor===undefined?{}:{cursor}),...(verdict.reuse&&mode==="verify"?{proven:verdict.receipt.outputs}:{})}};
}
function plannedLabelV1(plan:BazelTaskPlanV1,id:string):string{return plan.tasks[id]!.label;}

export async function publishBazelGraphV1(root:string,graph:BuildGraphV1,request:BazelTaskRequestV1,invocation:ScriptInvocation,storage:BazelStorageV1,phaseControl:ResourceLeaseControl,slot:string):Promise<BazelPublicationV1&Pick<BazelImplementationsV1,"adapter">>{
 requireIssuedResourceControlInvocationV1(phaseControl,invocation);checkResourceLeaseControl(phaseControl);await requireBazelStorageV1(root,storage);checkResourceLeaseControl(phaseControl);checkScriptInvocation(invocation);const planned=bazelTaskPlanOfV1(graph,request),namespace=hash(JSON.stringify({selected:planned.selected,args:request.args,configuration:request.configuration})).slice(0,16),workspace=bazelSessionWorkspaceV1(storage.paths.workspace,slot,namespace);await mkdir(workspace,{recursive:true,mode:0o700});const emitted=bazelActionsV1(graph,planned,request.skipCache===true,{hermetic:true}),scopeIds=[...new Set(bazelScopeAssignmentsV1(graph,planned,emitted,process.env,true).values())],reuse=await prepareBazelPlanReuseV1(root,graph,request,planned,invocation,phaseControl,workspace,scopeIds,emitted).catch((error:unknown):BazelPlanReuseV1=>{if(phaseControl.signal.aborted)throw error;sayBuildV1("bazel.plan-reuse-unavailable",{reason:String((error as Error)?.message??error).slice(0,bazelLimits.planReasonCharacters)},"warn");return {};});const refresh=()=>refreshBazelWorkspaceSourcesV1(root,workspace,Object.values(planned.tasks).map(task=>task.label),invocation,storage.paths.pool,request.verbose===true);if(reuse.result){await refresh();return reuse.result;}await profilePhaseV1("capacity.upgrade",()=>upgradeBuildCapacityV1(phaseControl));const {adapter,implementation,scopes}=await profilePhaseV1("bazel.implementation",()=>publishBazelImplementationV1(root,workspace,invocation,scopeIds)),input=join(workspace,"planner-input.json"),output=join(workspace,"planner-output.json"),value=JSON.parse(JSON.stringify({version:1,root,workspace,graph,request,adapter,implementation,scopes}));if(validateJsonSchemaSubset(plannerSchema,value).length)throw new Error("Closed captured Bazel planner data required");const encoded=JSON.stringify(value);if(Buffer.byteLength(encoded)>plannerSchema.definitions.Policy.const.maximumDataBytes)throw new Error("Bazel planner data exceeds its finite bound");return withBazelTaskCleanupV1(async()=>{await writeBazelImmutableInputV1(input,encoded,plannerSchema.definitions.Policy.const.maximumDataBytes,invocation);checkScriptInvocation(invocation);const inputIdentity=hash(encoded);await advanceScriptInvocation(invocation,"bazel:captured-planner","running");const runPlanner=(witnessed:boolean)=>runOwnedCommand(process.execPath,[...(witnessed?["--preload",reuse.record!.preload]:[]),adapter.runner,adapter.snapshot,adapter.sha256,"planner",input,inputIdentity,output],root,"bazel:captured-planner",0,{deadline:phaseControl,env:{...scriptInvocationEnvironment(invocation,process.env),...(witnessed?worldWitnessEnvironmentV1({out:reuse.record!.out,root,workspace,writable:[tmpdir()]}):{})},signal:phaseControl.signal,onProgress:()=>advanceScriptInvocation(invocation,"bazel:captured-planner","running")});
await profilePhaseV1("bazel.planner",async()=>{if(!reuse.record){await runPlanner(false);return;}try{await runPlanner(true);}catch(error){if(phaseControl.signal.aborted)throw error;sayBuildV1("bazel.plannerRetry",{reason:String((error as Error)?.message??error).slice(0,bazelLimits.planReasonCharacters)},"warn");reuse.record=undefined;await rm(output,{force:true});await runPlanner(false);}});const bytes=await readBazelBirthFileV1(output,plannerSchema.definitions.Policy.const.maximumDataBytes,()=>checkScriptInvocation(invocation)),result=JSON.parse(bytes.toString("utf8"));if(validateJsonSchemaSubset(plannerSchema.definitions.Result,result).length||result.workspace!==workspace||JSON.stringify(result.implementation)!==JSON.stringify(implementation)||JSON.stringify(result.adapter)!==JSON.stringify(adapter)||JSON.stringify(result.scopes??{})!==JSON.stringify(scopes)||result.plan.selected.some((id:string)=>!result.plan.tasks[id]))throw new Error("Closed captured Bazel planner result required");checkScriptInvocation(invocation);await refresh();if(reuse.record)try{const outcome=await recordBazelPlanV1({workspace,key:reuse.record.key,implementation,adapter,scopes,ignore:reuse.record.ignore,signal:phaseControl.signal,nowMs:Date.now(),root,...(reuse.record.cursor===undefined?{}:{cursor:reuse.record.cursor})}),language=resolveLanguageV1(CATALOG_LANGUAGES_V1,[],process.env).language;if(!outcome.recorded)console.log(renderWorldWitnessTextV1("Messages",language,"withheld",{reason:renderWorldWitnessTextV1("Reasons",language,outcome.reason,{detail:outcome.detail})}));else if(reuse.record.proven){const moved=compareBazelPlanOutputsV1(reuse.record.proven.filter(row=>!reuse.record!.ignore.has(row.name)),(await bazelPlanOutputsV1(workspace,reuse.record.ignore,true,phaseControl.signal)));if(moved.length)console.error(renderWorldWitnessTextV1("Messages",language,"verifyFailed",{names:moved.join(", ")}));}}catch(error){if(phaseControl.signal.aborted)throw error;sayBuildV1("bazel.plan-record-failed",{reason:String((error as Error)?.message??error).slice(0,bazelLimits.planReasonCharacters)},"warn");}return result;},async()=>{const outcomes=await Promise.allSettled([input,output].map(path=>rm(path,{force:true})));const failed=outcomes.find((row):row is PromiseRejectedResult=>row.status==="rejected");if(failed)throw failed.reason;});
}

/** 🏗️ Publishes native Bazel actions from the captured semantic implementation. */
async function publishCapturedBazelGraphV1(root:string,graph:BuildGraphV1,request:BazelTaskRequestV1,invocation:ScriptInvocation,storage:BazelStorageV1,phaseControl:ResourceLeaseControl,adapter:BazelImplementationV1,implementation:BazelImplementationV1,recheck:()=>void,workspace:string,scopes:Readonly<Record<string,BazelImplementationV1>>={}):Promise<BazelPublicationV1>{
 requireIssuedResourceControlInvocationV1(phaseControl,invocation);checkResourceLeaseControl(phaseControl);await requireBazelStorageV1(root,storage);checkResourceLeaseControl(phaseControl);checkScriptInvocation(invocation);
 const plan=bazelTaskPlanOfV1(graph,request);
 return generateBazelWorkspaceV1(root,graph,request,plan,workspace,invocation,phaseControl,implementation,recheck,undefined,bazelExecutionPlanV1(storage.tools.root,bazelActionsV1(graph,plan,request.skipCache===true,{hermetic:true}),process.env),storage.paths.pool,adapter,scopes,"defer");
}

/** 🪡 Writes the complete Bazel package for a planned selection into a workspace directory: manifests, fingerprint plans, the capture plan, rules and BUILD, independent of storage and of any Bazel server; `capture` then publishes copies and fingerprints itself, `defer` leaves them to {@link refreshBazelWorkspaceSourcesV1} in the publishing process, so the planner never reads source bytes. */
export async function generateBazelWorkspaceV1(root:string,graph:BuildGraphV1,request:BazelTaskRequestV1,plan:BazelTaskPlanV1,workspace:string,invocation:ScriptInvocation,phaseControl:ResourceLeaseControl,implementation:BazelImplementationV1,recheck:()=>void,closureFetch?:BazelClosureFetchV1,execution?:BazelExecutionPlanV1,pool?:string,adapter?:BazelImplementationV1,scopes:Readonly<Record<string,BazelImplementationV1>>={},publish:"capture"|"defer"="capture"):Promise<BazelPublicationV1>{
 const candidates=bazelActionsV1(graph,plan,request.skipCache===true,{hermetic:true}),hasHermetic=[...candidates.values()].some(action=>action.kind==="hermetic"),markers=bazelClosureMarkersForPlanV1(graph,Object.values(plan.tasks)),exactClosures=await profilePhaseV1("bazel.closures",()=>loadBazelClosuresV1(markers,closureFetch??managedBazelClosureFetchV1(root,phaseControl,invocation))),resolutions=await profilePhaseV1("bazel.resolutions",()=>bazelCargoResolutionsV1(root,markers,exactClosures,phaseControl)),declared=[...candidates.values()].filter(action=>(action.kind==="task"||action.kind==="hermetic"||action.kind==="test")&&action.cache.cache),inputs=new Map(declared.map(action=>{const values=bazelTaskInputsV1(graph,plan.tasks[action.id]!,exactClosures);return [action.id,action.hermeticClass===undefined?values:[...values,...HERMETIC_TABLE_V1.runtime.inputs]] as [string,unknown[]];})),bundled=(values:unknown[])=>values.some(input=>typeof input==="object"&&input!==null&&"externalDependencies" in input)?actions.sources.bundled:[];
 const groups=[...inputs.values()].map(values=>[...values.filter((value):value is string=>typeof value==="string"),...bundled(values)]);
 const files=await profilePhaseV1("bazel.source-files",()=>sourceFiles(root,invocation,[...new Set(groups.flatMap(group=>group.filter(value=>!value.startsWith("!"))))],bazelSourceUniverseV1(groups)));
 if(hasHermetic&&!execution)throw new Error("Hermetic Bazel actions require an execution plan with provisioned toolchains");
 await mkdir(workspace,{recursive:true,mode:0o700});await chmod(workspace,0o700);if(dirname(implementation.snapshot)!==workspace||adapter!==undefined&&dirname(adapter.snapshot)!==workspace||Object.values(scopes).some(row=>dirname(row.snapshot)!==workspace))throw new Error("Captured Bazel planner workspace changed");recheck();await writeChanged(join(workspace,"MODULE.bazel"),BAZEL_MODULE);await writeChanged(join(workspace,"tasks.bzl"),bazelStarlarkRulesV1(hasHermetic));
 if(hasHermetic){await writeChanged(join(workspace,"hermetic-runner.mjs"),BAZEL_HERMETIC_RUNNER);await writeChanged(join(workspace,"hermetic-modules.mjs"),BAZEL_HERMETIC_DEPENDENCIES);}
 const index=bazelSourceIndexV1(files),union=new Uint8Array(index.files.length),literals=new Set<string>(),units=new Map<string,BazelSourceKeyV1>(),keyed=new Map<string,ReturnType<typeof index.keys>>(),classes=new Map<string,Promise<"file"|"hash"|"absent">>(),boundaries=new Map<string,Promise<boolean>>(),memo=new Map<string,Promise<string>>(),sources=new Map<string,string>(),hashed=new Map<string,string[]>();
 const witnessed=new Set<string>();
 for(const action of candidates.values())if(action.kind==="test"){const{marks,extra}=index.selectAll(inputs.get(action.id)!);let count=extra.length;for(const mark of marks)count+=mark;if(bazelTestWitnessV1(count))witnessed.add(action.id);}
 const hermeticPlans=new Map<string,BazelHermeticPlanV1>(),demoted=new Set<string>();
 for(const action of candidates.values())if(action.kind==="hermetic"&&action.hermeticClass!==undefined){checkScriptInvocation(invocation);const{marks,extra}=index.selectAll(inputs.get(action.id)!),derived=bazelHermeticPlanV1({root,task:plan.tasks[action.id]!,class:action.hermeticClass,values:inputs.get(action.id)!,declared:[...index.files.filter((_path,position)=>marks[position]),...extra].sort(),environment:process.env,check:()=>checkScriptInvocation(invocation)}),sources=[...index.files.filter((_path,position)=>marks[position]),...extra],law=bazelPathLawV1({platform:process.platform as "darwin",arch:process.arch as "arm64",longPaths:process.platform==="win32"?(readNativeWindowsLongPathsEnabledV1()?"enabled":"disabled"):"unprobed",...(bazelOutputRootV1(process.platform,root)?{outputBase:bazelOutputRootV1(process.platform,root)!.base("s0")}:{}),checkout:root},[{id:action.id,kind:"hermetic",sources}],path=>bazelSourceAliasLabelV1(path));if(derived&&law.fits)hermeticPlans.set(action.id,derived);else{demoted.add(action.id);if(derived)console.warn(`[bazel] hermetic task kept on the host, its longest path is ${law.rows[0]?.worst?.units} units (${law.rows[0]?.worst?.name}) beyond ${law.limit}: ${action.id}`);}}
 const emitted=bazelActionsV1(graph,plan,request.skipCache===true,{hermetic:true,demoted});
 for(const action of declared){checkScriptInvocation(invocation);const values=inputs.get(action.id)!,text=JSON.stringify(values);if(!keyed.has(text)){const row=index.keys(values);keyed.set(text,row);for(const unit of row.keys)units.set(JSON.stringify(unit),unit);for(const path of row.extra)literals.add(path);}}
 for(const unit of units.values())for(const position of index.select(unit))union[position]=1;
 const classified=await profilePhaseV1("bazel.source-classes",()=>bazelSourceClassesV1(root,[...index.files.filter((_path,position)=>union[position]),...[...literals].sort()],classes,boundaries,invocation)),declarable=new Set(classified.files),flagged=new Set(classified.hashed),universe=index.files.filter(path=>declarable.has(path)),compact=new Int32Array(index.files.length).fill(-1);
 await writeChanged(join(workspace,bazelSourceSnapshotPlanFileV1),bazelSourceSnapshotPlanTextV1(classified.files,declared.filter(action=>action.kind==="hermetic").flatMap(action=>{const{marks,extra}=index.selectAll(inputs.get(action.id)!);return [...index.files.filter((_path,position)=>marks[position]),...extra];}).filter(path=>declarable.has(path))));
 for(let position=0,next=0;position<index.files.length;position++)if(declarable.has(index.files[position]!))compact[position]=next++;
 const views=new Map<"alias"|"real",{tree:ReturnType<typeof bazelSourceCoverV1>;shared:Map<string,{cover:BazelSourceGroupV1;hashed:string[]}>;composed:Map<string,{source?:string;hashed:string[]}>}>(),view=(name:"alias"|"real")=>{let known=views.get(name);if(!known){known={tree:bazelSourceCoverV1(universe,name),shared:new Map(),composed:new Map()};views.set(name,known);}return known;};
 const unitCover=(unit:BazelSourceKeyV1,{tree,shared}:ReturnType<typeof view>)=>{const text=JSON.stringify(unit);let row=shared.get(text);if(!row){const chosen=new Uint8Array(universe.length),hashing:string[]=[];for(const position of index.select(unit)){const path=index.files[position]!;if(compact[position]!>=0)chosen[compact[position]!]=1;else if(flagged.has(path))hashing.push(path);}const cover=tree.cover(chosen);row={cover:cover.groups.length+cover.files.length>2?{groups:[tree.compose(cover,"k")!],files:[]}:cover,hashed:hashing};shared.set(text,row);}return row;};
 for(const action of declared){
  checkScriptInvocation(invocation);const scope=view("alias"),{tree,composed}=scope,text=JSON.stringify(inputs.get(action.id)!);let row=composed.get(text);
  if(!row){const{keys:units,extra}=keyed.get(text)!,parts=units.map(unit=>unitCover(unit,scope));row={source:tree.compose(tree.merge([...parts.map(part=>part.cover),{groups:[],files:extra.filter(path=>declarable.has(path))}]),"i"),hashed:[...new Set([...parts.flatMap(part=>part.hashed),...extra.filter(path=>flagged.has(path))])].sort()};composed.set(text,row);}
  if(action.kind==="hermetic"&&row.hashed.length)throw new Error(`Hermetic task input cannot be declared as a file: ${action.id}: ${row.hashed[0]}`);
  if(row.source)sources.set(action.id,row.source);hashed.set(action.id,row.hashed);
 }
 await writeChanged(join(workspace,bazelWitnessFilesV1.plan),bazelWitnessPlanTextV1(new Map([...sources].filter(([id])=>witnessed.has(id)).map(([id,source])=>{const{marks,extra}=index.selectAll(inputs.get(id)!);return["w_"+source,[...index.files.filter((path,position)=>marks[position]&&declarable.has(path)),...extra.filter(path=>declarable.has(path))]] as [string,string[]];}))));
 const aliases=bazelSourceSnapshotDirectoriesV1(classified.files,directory=>bazelSourceAliasV1(directory));
 await writeChanged(join(workspace,"sources.json"),JSON.stringify({version:1,link:aliasRule.link,hexLength:aliasRule.hexLength,directories:Object.fromEntries([...aliases].sort(([left],[right])=>left<right?-1:left>right?1:0))}));
 await writeChanged(join(workspace,"paths.json"),JSON.stringify({version:1,closure:bazelPathClosureV1(universe.map(path=>bazelSourceAliasLabelV1(path)),[])}));
 const assigned=bazelScopeAssignmentsV1(graph,plan,emitted),orchestrated=new Set<string>();let authorized:Set<string>|undefined;const trees=new Map<string,{version:1;stores:string[];ids:string[]}>(),modules=new Map<string,string>();
 for(const action of emitted.values()){
  if(action.kind==="noop")continue;
  if(action.kind==="hermetic"){checkScriptInvocation(invocation);const task=plan.tasks[action.id]!,derived=hermeticPlans.get(action.id),{marks,extra}=index.selectAll(inputs.get(action.id)!),paths=[...index.files.filter((_path,position)=>marks[position]&&declarable.has(index.files[position]!)),...extra.filter(path=>declarable.has(path))].sort(),label=derived&&derived.dependencies.ids.length?bazelHermeticModulesLabelV1(derived.dependencies):undefined;if(derived&&label){if(!trees.has(label))trees.set(label,bazelHermeticModulesManifestV1(derived.dependencies));modules.set(action.id,label);}await writeChanged(join(workspace,task.label+".json"),JSON.stringify(bazelHermeticManifestV1(task,buildExecutionArgumentsV1({...task.definition.execution,forwardAllArgs:true},task.args),{inputs:paths,aliases:Object.fromEntries([...new Set(paths.map(path=>path.includes("/")?path.slice(0,path.lastIndexOf("/")):""))].sort().map(directory=>[directory,aliasRule.link+"/"+bazelSourceAliasV1(directory)])),...(action.hermeticClass!==undefined&&derived?{class:action.hermeticClass,inputEnv:derived.inputEnv,providers:derived.providers,rows:derived.dependencies.rows,...(derived.service?{service:derived.service}:{})}:{})})));continue;}
  checkScriptInvocation(invocation);const task=plan.tasks[action.id]!;const orchestration=bazelTaskOrchestratedV1(graph,task)?buildOrchestrationContextV1(graph.projects,{project:task.project,target:task.target,...(task.configuration?{configuration:task.configuration}:{})}):undefined;
  if(orchestration){orchestrated.add(action.id);if(!authorized){const caller=readIssuedScriptProcessEnvelopeV1(invocation).capabilities as any,{resolveBuildInvocationV1,parseBuildInvocationV1}=await import("../../🧭️invocation/🟦️.ts"),{selectBuildTasksV1}=await import("../../🧭️selection/🟦️.ts");if(caller.tool!=="bazel"||caller.selection?.[0]!=="repo")throw new Error("Original Bazel orchestration selection required");const selected=parseBuildInvocationV1(caller.selection.slice(1),{...process.env,SEMIO_BUILD_TOOL:caller.tool,SEMIO_BUILD_MODE:caller.buildMode}),resolved=resolveBuildInvocationV1(root,selected.args,{...process.env,SEMIO_BUILD_MODE:caller.buildMode}),request=await selectBuildTasksV1(root,graph,resolved.args,invocation);authorized=new Set(Object.keys(bazelTaskPlanOfV1(graph,request).tasks));}if(!authorized.has(task.id))throw new Error("Original Bazel orchestration task is unreachable");}
  const chosen=orchestration?requireBazelAdapterV1(adapter):bazelScopedImplementationV1(implementation,scopes,assigned.get(action.id));await writeChanged(join(workspace,task.label+".json"),JSON.stringify(bazelManifestV1(task,chosen,orchestration)));
  if(action.kind==="task"||action.kind==="test"){const head=await profilePhaseV1("bazel.fingerprint",()=>bazelTaskFingerprintHeadV1(root,graph,task,memo,invocation,phaseControl,action.cache.cache,chosen.sha256+chosen.loaderSha256,exactClosures,resolutions));await writeChanged(join(workspace,task.label+actions.fingerprints.plan),JSON.stringify({version:1,head,cached:action.cache.cache,files:[...(hashed.get(action.id)??[])].sort()}));}
 }
 for(const[label,manifest]of trees)await writeChanged(join(workspace,label+".json"),JSON.stringify(manifest));
 const executionBuild=hasHermetic?(await linkBazelToolchainsV1(workspace,execution!.tools),renderBazelExecutionBuildV1(execution!)):undefined;
 profileMarkV1("bazel.render");recheck();checkScriptInvocation(invocation);await writeChanged(join(workspace,"BUILD.bazel"),renderBazelBuildV1({actions:[...emitted.values()].map(action=>({...action,...(sources.has(action.id)?{sources:sources.get(action.id)}:{}),...(orchestrated.has(action.id)?{orchestrated:true as const}:{}),...(assigned.has(action.id)&&!orchestrated.has(action.id)&&scopes[assigned.get(action.id)!]!==undefined?{implementation:{file:`implementation.${assigned.get(action.id)}.json`,identity:scopes[assigned.get(action.id)!]!.sha256}}:{}),...(modules.has(action.id)?{modules:modules.get(action.id)}:{}),...(action.test&&witnessed.has(action.id)?{test:{...action.test,witness:true}}:{})})),groups:new Map([...views.values()].flatMap(scope=>[...scope.tree.groups])),trees:[...trees.keys()].sort(),bun:process.execPath,sourceIdentity:implementation.sha256,...(adapter?{adapterIdentity:adapter.sha256}:{}),extension:bazelPlatformRulesV1(process.platform).launcherExtension,...(executionBuild===undefined?{}:{execution:executionBuild,remote:execution!.remote!==undefined})}));profileMarkV1("bazel.rendered");await writeBazelRuntimeV1(workspace,root,scriptInvocationEnvironment(invocation,process.env),await recordBazelDeclaredEnvironmentV1(workspace,graph,plan));if(publish==="capture")await refreshBazelWorkspaceSourcesV1(root,workspace,Object.values(plan.tasks).map(task=>task.label),invocation,pool,request.verbose===true);return {workspace,plan,implementation,...(adapter?{adapter}:{}),...(Object.keys(scopes).length?{scopes}:{})};
}

async function bazelCancellationControl(invocation:ScriptInvocation,signal:AbortSignal,births:ReadonlyMap<string,{digest:string;parameters:Readonly<Record<string,readonly (readonly string[])[]>>}>):Promise<{url:string;invocationEnvironment:Readonly<Record<string,string|undefined>>;commandSignal:AbortSignal;stop:()=>Promise<void>}>{
 const invocationEnvironment=scriptInvocationEnvironment(invocation,{}),wire=invocationEnvironment.SEMIO_SCRIPT_PROCESS_INVOCATION;
 if(wire===undefined)throw new Error("Issued Bazel action invocation required");
 const token=randomUUID(),width=createBazelActionWidthV1<Socket>(()=>bazelLiveHostJobsV1(process.env),BUILD_HOST_CAPACITY_POLICY_V1.wait.pollMilliseconds),pendingBirths=new Set<Promise<void>>(),active=new Map<string,{socket:Socket;role:"birth"|"execution"}>(),connections=new Set<Socket>(),commands=new AbortController();let closed=false,stopping:Promise<void>|undefined,drained:(()=>void)|undefined;
 const server=createServer(socket=>{initializeBazelControlTextV1(socket);connections.add(socket);socket.once("close",()=>{connections.delete(socket);width.leave(socket);});socket.on("error",()=>{});let pending="",id:string|undefined,authorized=false,role:"birth"|"execution"="execution";socket.on("data",chunk=>{pending+=chunk.toString();if(Buffer.byteLength(pending)>policy.maximumControlMessageBytes){socket.destroy();return;}let end:number;while((end=pending.indexOf("\n"))>=0){let message;try{message=JSON.parse(pending.slice(0,end));}catch{socket.destroy();return;}pending=pending.slice(end+1);if(!message||typeof message!=="object"||message.version!==1||message.token!==token){socket.destroy();return;}if(message.event==="join"&&!id&&!closed){id=randomUUID();const joined=async()=>{if(message.birth!==undefined){if(validateJsonSchemaSubset(birthSchema,message.birth).length)throw new Error("Closed Bazel action birth required");const grant=births.get(message.birth.task);if(!grant||grant.digest!==message.birth.manifestSha256||!bazelBirthParametersAllowedV1(grant.parameters[message.birth.kind],message.birth.parameters))throw new Error("Original Bazel action manifest is not admitted");await advanceScriptInvocation(invocation,"bazel:action-birth","running");checkScriptInvocation(invocation);if(closed)throw new Error("Bazel action birth closed");socket.write(JSON.stringify({version:1,event:birthSchema.definitions.Protocol.const.waitingEvent})+"\n");await upgradeBuildCapacityV1(signal);await width.enter(socket,signal);}else await upgradeBuildCapacityV1(signal);const response=JSON.stringify({version:1,event:"joined",id,...(message.birth!==undefined?{wire}:{})})+"\n";if(Buffer.byteLength(response)>policy.maximumControlMessageBytes)throw new Error("Bazel action birth response exceeds finite control boundary");role=message.birth===undefined?"execution":"birth";authorized=true;socket.write(response);};const pending=joined();pendingBirths.add(pending);void pending.then(()=>pendingBirths.delete(pending),error=>{pendingBirths.delete(pending);socket.destroy(error instanceof Error?error:Error("Bazel action birth refused"));});}else if(message.event==="start"&&authorized&&id===message.id&&!closed&&!active.has(id!)){active.set(id!,{socket,role});socket.write('{"version":1,"event":"started"}\n');}else if(message.event==="closed"&&id===message.id){active.delete(id!);socket.end('{"version":1,"event":"acknowledged"}\n',()=>{if(!active.size)drained?.();});}else{socket.destroy();return;}}});});
 await new Promise<void>((accept,refuse)=>{server.once("error",refuse);server.listen(0,"127.0.0.1",()=>{server.off("error",refuse);accept();});});const address=server.address();if(!address||typeof address==="string")throw new Error("Bazel action control address required");
 const stop=()=>stopping??=(async()=>{closed=true;for(const{socket,role}of active.values())if(role===birthSchema.definitions.Protocol.const.cooperativeCancellationRole&&!socket.destroyed)socket.write('{"version":1,"event":"cancelled"}\n');try{if(active.size)await new Promise<void>((accept,refuse)=>{const timer=setTimeout(()=>refuse(Error("Bazel action termination acknowledgement deadline exhausted")),policy.terminationReceiptMilliseconds);drained=()=>{clearTimeout(timer);accept();};if(!active.size)drained();});}finally{commands.abort(signal.reason??Error("Bazel task closure completed"));for(const socket of connections)socket.destroy();await Promise.allSettled([...pendingBirths]);await new Promise<void>((accept,refuse)=>server.close(error=>error?refuse(error):accept()));signal.removeEventListener("abort",cancel);}})();
 const cancel=()=>{void stop().catch(()=>{});};signal.addEventListener("abort",cancel,{once:true});if(signal.aborted)cancel();return{url:`tcp://127.0.0.1:${address.port}/${token}`,invocationEnvironment,commandSignal:commands.signal,stop};
}

/** 🎛️ Runs Bazel with owned cancellation and restores cache hits into the workspace. */
export async function runBazelTasksV1(root:string,graph:BuildGraphV1,request:BazelTaskRequestV1,invocation:ScriptInvocation,phaseControl:ResourceLeaseControl,onStarted?:()=>void|Promise<void>,planned?:()=>void|Promise<void>):Promise<number>{request=bazelAuthorizedRequestV1(request,invocation);requireLiveBuildGraphV1(graph);requireIssuedResourceControlInvocationV1(phaseControl,invocation);checkResourceLeaseControl(phaseControl);return withBazelSlotV1(root,bazelSelectionV1(graph,request),phaseControl,hold=>withBazelStorageV1(root,invocation,phaseControl,(storage,actualPhase)=>runBazelTasksInStorageV1(root,graph,request,invocation,storage,actualPhase,hold,onStarted,planned)));}

/** 🚀 Names the startup options of one Bazel server: idle bound, shared install base, heap, rc isolation, the cache contract's own output base and the platform profile. */
function bazelStartupOptionsV1(root:string,storage:BazelStorageV1,cache:ReturnType<typeof bazelCacheFlagsV1>,profile:ReturnType<typeof requireBazelPlatformProfileV1>,servers:BazelServerPlanV1):string[]{
 return [...bazelSessionStartupV1(servers,policy.serverIdleSeconds),`--install_base=${join(storage.paths.install,BAZEL_VERSION,process.platform+"-"+process.arch)}`,"--nosystem_rc","--nohome_rc",`--bazelrc=${join(root,".bazelrc")}`,...cache.startup,...profile.startup];
}

/** ⏸️ What a session holds while it works: its slot, the server plan, and the port and directories that name the slot's files. */
type BazelSlotHoldV1=Readonly<{session:BazelSessionV1;servers:BazelServerPlanV1;directories:BazelSlotDirectoriesV1;port:BazelSlotPortV1}>;

/** ⌨️ Names a selection by the key of its generated package and by its class: a selection that launches long-running tasks (watch, serve, dev) is a service and holds a service slot for its lifetime, every other selection holds a build slot only while it builds. */
function bazelSelectionV1(graph:BuildGraphV1,request:BazelTaskRequestV1):Readonly<{key:string;kind:BazelSlotKindV1}>{const plan=bazelTaskPlanOfV1(graph,request);return {key:hash(JSON.stringify({selected:plan.selected,args:request.args,configuration:request.configuration})).slice(0,16),kind:Object.values(plan.tasks).some(task=>task.definition.continuous)?"service":"build"};}

/** 🖥️ The server plan of this host: memory above the capacity floor, cores and the explicit overrides; the host is the one the capacity gate samples (its memory is already bounded by a container's limit) when the caller has read it. */
function bazelBaseServersV1(host?:Readonly<{cores:number;memoryMegabytes:number}>):BazelServerPlanV1{
 const memory=BUILD_HOST_CAPACITY_POLICY_V1.memory;
 return bazelServerOverrideV1(planBazelServersV1(host??(declared=>({cores:declared.cores,memoryMegabytes:declared.totalMegabytes}))(hostProfileV1(process.env,{totalMegabytes:Math.floor(totalmem()/1048576),cores:availableParallelism(),declared:false})),{floorBasisPoints:memory.floorBasisPoints,floorMinimumMegabytes:memory.floorMinimumMegabytes,floorMaximumMegabytes:memory.floorMaximumMegabytes}),process.env);
}
/** 🪆️ The base plan widened for a session nested in a Bazel action. */
function bazelHostServersV1(host?:Readonly<{cores:number;memoryMegabytes:number}>):BazelServerPlanV1{return bazelNestedServersV1(bazelBaseServersV1(host),(process.env.SEMIO_BAZEL_SELECTION_CHAIN??"")!=="");}
/** 📎️ Attaches the server of a slot to the capacity grant of this invocation, so the grant's observed memory (and the peak the gate learns) includes the server, which is not a descendant of the run that uses it. */
async function attachBazelServerV1(cache:Readonly<{startup:readonly string[]}>):Promise<void>{
 const base=cache.startup.find(flag=>flag.startsWith("--output_base="))?.slice("--output_base=".length),pid=base===undefined?undefined:await readBazelServerPidV1(base);
 if(pid!==undefined)attachHostCapacityProcessV1(process.env,pid);
}

/** 🗃️ Holds one session slot outside every storage scope, so a session that waits for a slot holds no store lease: the slot's output base, server heap and package directory belong to the body alone while concurrent invocations hold other slots, and waiting sessions queue fairly with progress. */
async function withBazelSlotV1<T>(root:string,selection:Readonly<{key:string;kind:BazelSlotKindV1}>,phaseControl:ResourceLeaseControl,body:(hold:BazelSlotHoldV1)=>Promise<T>):Promise<T>{
 const sampled=await bazelHostSampleV1(),host=sampled?{cores:sampled.cores,memoryMegabytes:sampled.totalMegabytes}:undefined,servers=bazelHostServersV1(host),layout=bazelCacheLayoutV1({tools:repositoryCachePartitionRootV1(root,"tools"),dependencies:repositoryCachePartitionRootV1(root,"dependencies"),products:repositoryCachePartitionRootV1(root,"products")}),directories={leases:machinePathV1(root,".cache/b/l/m/data"),server:layout.server,workspaces:layout.workspace,pool:layout.pool},port=bazelSlotPortV1(directories,{control:phaseControl,imageFree:()=>bazelFreeBytesV1(directories.workspaces),spare:async()=>(await bazelCapacityStatusV1()).evaluation.headroomMegabytes,floorSpare:async()=>{const status=await bazelCapacityStatusV1();return status.host.availableMegabytes-status.evaluation.floorMegabytes;}});
 const agent=currentAgentSessionV1({environment:process.env}),language=resolveLanguageV1(CATALOG_LANGUAGES_V1,[],process.env).language;
 return withBazelSessionV1(port,servers,{key:selection.key,kind:selection.kind,growth:process.env.SEMIO_BAZEL_SERVERS===undefined,signal:phaseControl.signal,language,preference:agent.resources.bazel.preference,owner:{session:agentSessionAddressV1(agent),agent:agent.agent.id}},async session=>{
  await reapBazelServersV1(directories,port,servers,phaseControl.signal,base=>stopBazelServerV1(base,phaseControl.signal),{budget:bazelBaseServersV1(host).slots,progress:line=>console.log(line),language}).catch(error=>{if(!phaseControl.signal.aborted)sayBuildV1("bazel.idleServersNotReaped",{reason:(error as Error).message},"warn");});
  return body({session,servers,directories,port});
 });
}
/** 🌡️ Reads the capacity gate without joining its queue: the host sample, the ledger and what the next request would get. */
async function bazelCapacityStatusV1(){const probe=createCapacityControlV1();try{return await readHostCapacityStatusV1({directory:hostCapacityDirectoryV1(process.env),policy:BUILD_HOST_CAPACITY_POLICY_V1,control:probe.control});}finally{probe.dispose();}}
/** 🪟️ The host sample of the capacity gate (cores and memory as the gate sees them), or undefined when the gate cannot be read. */
async function bazelHostSampleV1(){const probe=createCapacityControlV1();try{return (await readHostCapacityStatusV1({directory:hostCapacityDirectoryV1(process.env),policy:BUILD_HOST_CAPACITY_POLICY_V1,control:probe.control})).host;}catch{return undefined;}finally{probe.dispose();}}

/** 🧹️ Collects what the slots left behind while the session holds its own slot: old packages, output bases of retired slots and the hashed output bases of the time before slots, each server stopped before its output base goes. */
async function collectBazelGarbageV1(hold:BazelSlotHoldV1,phaseControl:ResourceLeaseControl):Promise<void>{
 await collectBazelSessionsV1(hold.directories,hold.port,hold.servers,phaseControl.signal,base=>stopBazelServerV1(base,phaseControl.signal),{holding:hold.session.slot,keep:hold.session.key,progress:line=>console.log(line),freeBytes:()=>bazelFreeBytesV1(hold.directories.workspaces)??Infinity,reclaim:bazelWorkspaceReclaimV1(),language:resolveLanguageV1(CATALOG_LANGUAGES_V1,[],process.env).language}).catch(error=>{if(!phaseControl.signal.aborted)console.warn(`[bazel] session garbage not collected: ${(error as Error).message}`);});
}

/** 🖼️ Collects the session garbage of the products image without holding a slot, for `repo cache gc --area=bazel-workspaces` and the pressure rule: lease-aware per slot (a claimed slot is skipped), measured and pressure-driven below the soft threshold, with progress lines in the requested language. */
export async function collectBazelCacheV1(root:string,invocation:ScriptInvocation,phaseControl:ResourceLeaseControl,options:Readonly<{dryRun:boolean;language:"en"|"de";signal:AbortSignal;area?:string}>):Promise<string>{
 const lines:string[]=[],leases=machinePathV1(root,".cache/b/l/m/data");
 if(options.area==="bazel-pool")return await withExistingBazelStorageV1(root,invocation,phaseControl,async storage=>{const pooled=await collectBazelPoolV1(storage.paths.pool,options.signal,{now:Date.now(),maximumAgeMs:BAZEL_SESSION_POLICY_V1.pool.maximumAgeHours*3600000,dryRun:options.dryRun});return bazelSessionMessageV1(options.dryRun?"pool-would-remove":"pool-removed",{entries:pooled.entries,megabytes:Math.floor(pooled.bytes/1048576)},options.language);})??bazelSessionMessageV1("images-absent",{},options.language);
 if(lastCacheCollectionV1&&lastCacheCollectionV1.dryRun===options.dryRun&&Date.now()-lastCacheCollectionV1.at<bazelLimits.cacheCollectionThrottleMilliseconds)return bazelSessionMessageV1("collected-before",{},options.language);
 return await withExistingBazelStorageV1(root,invocation,phaseControl,async(storage,actualPhase)=>{
  const lease=await acquireResourceLease({directory:leases,resource:"bazel-session-collector",mode:"exclusive",signal:options.signal,control:actualPhase,timeoutMs:0}).catch(error=>{if(/timed out/iu.test(String((error as Error).message)))return undefined;throw error;});
 if(!lease)return bazelSessionMessageV1("collector-busy",{},options.language);
  try{
  const directories={leases,server:storage.paths.server,workspaces:storage.paths.workspace,pool:storage.paths.pool},garbage=await collectBazelSessionsV1(directories,bazelSlotPortV1(directories,{control:actualPhase}),bazelHostServersV1(),options.signal,base=>stopBazelServerV1(base,options.signal),{dryRun:options.dryRun,progress:line=>lines.push(line),freeBytes:()=>bazelFreeBytesV1(directories.workspaces)??Infinity,reclaim:bazelWorkspaceReclaimV1(),language:options.language});
  lines.push(bazelSessionMessageV1(options.dryRun?"summary-dry":"summary",{packages:garbage.packages.length,bases:garbage.outputBases.length,temporaries:garbage.temporaries.length},options.language));
  }finally{lease.release();}
 lastCacheCollectionV1={at:Date.now(),dryRun:options.dryRun};
  return lines.join("\n");
 })??bazelSessionMessageV1("images-absent",{},options.language);
}
let lastCacheCollectionV1:{at:number;dryRun:boolean}|undefined;

/** ➡️ Answers `affected` with Bazel itself: one generated package of project and changed-file nodes, one `rdeps` query over it, served by its own persistent server; the touching files come from the shared neutral rule. */
export async function bazelAffectedProjectsV1(root:string,graph:BuildGraphV1,touches:ReadonlyMap<string,readonly string[]>,invocation:ScriptInvocation,phaseControl:ResourceLeaseControl):Promise<string[]>{
 requireIssuedResourceControlInvocationV1(phaseControl,invocation);checkResourceLeaseControl(phaseControl);
 if(!touches.size)return [];
 const key=hash(bazelAffectedWorkspaceV1().directory).slice(0,16);
 return withBazelSlotV1(root,{key,kind:"build"},phaseControl,hold=>withBazelStorageV1(root,invocation,phaseControl,async(storage,actualPhase)=>{
  await requireBazelStorageV1(root,storage);checkResourceLeaseControl(actualPhase);checkScriptInvocation(invocation);
  const fixed=bazelAffectedWorkspaceV1(),original=issueBuildTaskEnvironmentV1(root,invocation,{kind:"noop"},[],process.env),bazel=await prepareBazel(root,storage.tools,actualPhase,event=>{if(event.phase!=="downloading")sayBuildV1((event.phase==="ready"?"bazel.prepare.ready":event.phase==="verifying"?"bazel.prepare.verifying":"bazel.prepare.waiting"),{total:event.total});},original.CARGO_NET_OFFLINE==="true");
  const workspace=bazelSessionWorkspaceV1(storage.paths.workspace,hold.session.slot,key);
  return (async()=>{
   await mkdir(workspace,{recursive:true,mode:0o700});await writeChanged(join(workspace,"MODULE.bazel"),fixed.module);await writeChanged(join(workspace,"BUILD.bazel"),bazelAffectedBuildV1(graph,touches));
   const cache=bazelCacheFlagsV1(storage.paths,hold.session.slot,{environment:process.env,checkout:root}),profile=requireBazelPlatformProfileV1(cache,bazelPathClosureV1([],[])),short=bazelOutputRootV1(process.platform,root),link=short?linkBazelOutputRootV1(short.root,storage.paths.server):undefined,startup=bazelStartupOptionsV1(root,storage,cache,profile,hold.servers),environment={...storage.products.environment,...profile.environment};
   await advanceScriptInvocation(invocation,"bazel:affected","running");
   const output=await captureOwnedCommandV1(bazel,[...startup,"query",...fixed.options,bazelAffectedExpressionV1(touches)],workspace,{signal:actualPhase.signal,control:actualPhase,env:environment});
   return bazelAffectedProjectsFromOutputV1(graph,output);
  })();
 }));
}

/** 📜 The exact `tasks.bzl` text of a generated workspace: task, witness and Cargo rules, and the hermetic rules when the workspace holds a hermetic action. The planner writes it; tests and tools render and inspect the same text. */
export function bazelStarlarkRulesV1(hermetic:boolean=false):string{return STARLARK_RULES+"\n"+BAZEL_CARGO_RULE_V1+(hermetic?BAZEL_HERMETIC_STARLARK+BAZEL_HERMETIC_MODULES_STARLARK:"");}

/** 🧱️ Runs every generated Bazel writer and original child under retained fixed backing. */
async function runBazelTasksInStorageV1(root:string,graph:BuildGraphV1,request:BazelTaskRequestV1,invocation:ScriptInvocation,storage:BazelStorageV1,phaseControl:ResourceLeaseControl,hold:BazelSlotHoldV1,onStarted?:()=>void|Promise<void>,planned?:()=>void|Promise<void>):Promise<number>{
 await requireBazelStorageV1(root,storage);checkResourceLeaseControl(phaseControl);
 checkScriptInvocation(invocation);const signal=phaseControl.signal,original=issueBuildTaskEnvironmentV1(root,invocation,{kind:"noop"},[],process.env),bazel=await profilePhaseV1("bazel.prepare",()=>prepareBazel(root,storage.tools,phaseControl,event=>{if(event.phase!=="downloading")sayBuildV1((event.phase==="ready"?"bazel.prepare.ready":event.phase==="verifying"?"bazel.prepare.verifying":"bazel.prepare.waiting"),{total:event.total});},original.CARGO_NET_OFFLINE==="true")),modules=await profilePhaseV1("bazel.modules",()=>prepareBazelModulesV1(root,bazel,invocation,storage,phaseControl));
 const wanted=bazelActionsV1(graph,bazelTaskPlanOfV1(graph,request),request.skipCache===true,{hermetic:true}),hermetic=[...wanted.values()].some(action=>action.kind==="hermetic"),remote=hermetic?bazelRemoteExecutionV1(process.env):undefined;
 if(hermetic)for(const id of new Set([bazelExecutionPlatformV1(process.platform,process.arch).id,...(remote?[remote.platform]:[])]))await prepareBazelBunV1(root,storage.tools,id,phaseControl,{offline:original.CARGO_NET_OFFLINE==="true",progress:event=>{if(event.phase!=="downloading")sayBuildV1(event.phase==="ready"?"bazel.prepareBun.ready":event.phase==="verifying"?"bazel.prepareBun.verifying":"bazel.prepareBun.waiting",{platform:id,total:event.total});}});
 const namespace=hash(JSON.stringify({selected:bazelTaskPlanOfV1(graph,request).selected,args:request.args,configuration:request.configuration})).slice(0,16),chain=(process.env.SEMIO_BAZEL_SELECTION_CHAIN??"").split(":").filter(Boolean);if(chain.includes(namespace))throw new Error("Recursive Bazel task selection refused");
 await collectBazelGarbageV1(hold,phaseControl);
 const {session,servers}=hold;
 return (async()=>{
  const proxy=await startBazelRemoteCacheProxyV1(process.env,{skip:request.skipRemoteCache===true});try{
  const {workspace,plan,implementation,adapter,scopes}=await profilePhaseV1("bazel.publish",()=>publishBazelGraphV1(root,graph,request,invocation,storage,phaseControl,session.slot)),emitted=bazelActionsV1(graph,plan,request.skipCache===true,{hermetic:true}),hostPlan=bazelHostPlanV1(process.env),workers=planWorkersV1(workerPolicy,bazelGrantedWorkerHostV1(hostPlan,currentWorkerHostV1()),{demand:bazelWorkerDemandV1(emitted,plan),...(bazelStartJobsV1(request.parallel,hostPlan)?{jobs:bazelStartJobsV1(request.parallel,hostPlan)!}:{}),...(request.workers===undefined?{}:{workers:request.workers})}),settings=bazelWorkerSettingsV1(workers),cache=bazelCacheFlagsV1(storage.paths,session.slot,{environment:process.env,skipCache:request.skipCache,skipRemoteCache:request.skipRemoteCache,checkout:root,...(proxy.url===undefined?{}:{proxy:proxy.url})}),profile=requireBazelPlatformProfileV1(cache,await readBazelPathsV1(workspace)),startup=bazelStartupOptionsV1(root,storage,cache,profile,servers),options=["--lockfile_mode=off","--incompatible_strict_action_env",...cache.command,...settings.flags,...(hostPlan?bazelHostResourceSettingsV1(hostPlan).flags:bazelSessionResourcesV1(servers)),...bazelSessionCommandV1(bazelRepositoryContentsV1(storage.paths.outputs))];
  const continuous=Object.values(plan.tasks).filter(task=>task.definition.continuous),orchestrated=new Set(continuous.filter(task=>bazelTaskOrchestratedV1(graph,task)).map(task=>task.id)),assignments=continuous.length?bazelScopeAssignmentsV1(graph,plan,emitted):undefined;
  await planned?.();
  if(cache.helper){await mkdir(dirname(cache.helper.path),{recursive:true});await writeChanged(cache.helper.path,cache.helper.content);await chmod(cache.helper.path,cache.helper.mode);}
  let jobs=workers.localJobs;if(hermetic){const execution=bazelExecutionFlagsV1({host:{platform:process.platform,arch:process.arch},hermetic,jobs:workers.localJobs,environment:process.env});options.push(...execution.command,...bazelServiceFlagsV1({host:{platform:process.platform},workers:workers.enabled,remote:execution.remote}));if(execution.remote&&remote){options.splice(0,options.length,...bazelExecutorCacheFlagsV1(options,remote.endpoint));jobs=execution.jobs;}}
  await writeChanged(join(workspace,"MODULE.bazel.lock"),modules.lock);options[0]="--lockfile_mode=error";options.push(...profile.command,"--incompatible_autoload_externally=",`--repository_cache=${modules.repository}`,"--repository_disable_download");const environment={...storage.products.environment,SEMIO_BAZEL_SELECTION_CHAIN:[...chain,namespace].join(":"),SEMIO_BAZEL_WORKER_PLAN:JSON.stringify(workers),...profile.environment};const declared=await readBazelDeclaredEnvironmentV1(workspace);await writeBazelRuntimeV1(workspace,root,scriptInvocationEnvironment(invocation,environment),declared);const client=()=>({...environment,...cache.environment});
  if(request.bail!==true)options.push("--keep_going");if(request.verbose)options.push("--subcommands");
  const rendering=request.outputStyle?{outputStyle:request.outputStyle,output:(readIssuedScriptProcessEnvelopeV1(invocation).capabilities as NativeBuildCallerCapabilitiesV1).native.transport,control:phaseControl}:{};
  const bin=resolve((await profilePhaseV1("bazel.info",()=>captureOwnedCommandV1(bazel,[...startup,"info","bazel-bin",...options.filter(option=>!settings.flags.includes(option))],workspace,{signal,control:phaseControl,env:client()}))).trim().split("\n").at(-1)!);
  await attachBazelServerV1(cache);
  const controller=new AbortController(),cancel=()=>controller.abort(signal.reason),services:{task:BazelTaskV1;completion:Promise<void>}[]=[];let building:Promise<void>|undefined,rejectFailure!:(error:unknown)=>void;const failed=new Promise<never>((_resolve,reject)=>{rejectFailure=reject;});void failed.catch(()=>{});const fail=(error:unknown)=>{if(!controller.signal.aborted){rejectFailure(error);controller.abort(error);}};signal.addEventListener("abort",cancel,{once:true});if(signal.aborted)cancel();
  if(!bin.includes(sep+"execroot"+sep))throw new Error("Original Bazel execution root required");const births=new Map<string,{digest:string;parameters:Readonly<Record<string,readonly (readonly string[])[]>>}>();for(const action of emitted.values()){if(action.kind==="noop"||action.kind==="hermetic")continue;checkScriptInvocation(invocation);const task=plan.tasks[action.id]!,source=await readFile(join(workspace,task.label+".json")),extension=bazelPlatformRulesV1(process.platform).launcherExtension;births.set(task.id,{digest:hash(source),parameters:action.kind==="launch"?{launcher:[[join(bin,task.label+extension)]],launch:[action.restore.map(label=>join(bin,label+".snapshot"))]}:{...(action.kind==="test"?{launcher:[[join(bin,task.label+extension)]],test:[action.restore.map(label=>join(bin,task.label+".runfiles","_main",label+".snapshot"))]}:{action:[[join(bin,task.label+".snapshot"),...action.restore.map(label=>join(bin,label+".snapshot"))]]})}});}const control=await bazelCancellationControl(invocation,controller.signal,births);Object.assign(environment,{SEMIO_BAZEL_CONTROL_URL:control.url});
  const failures=bazelFailureTailDirectoryV1(workspace);
  await withBazelTaskCleanupV1(async()=>{
   await writeBazelRuntimeV1(workspace,root,{...environment,...control.invocationEnvironment},declared);await clearBazelFailureTailsV1(failures);
   for(const task of continuous){
    const chosen=orchestrated.has(task.id)?requireBazelAdapterV1(adapter):bazelScopedImplementationV1(implementation,scopes??{},assignments!.get(task.id));
    let accept!:()=>void,refuse!:(error:unknown)=>void,observed=false;const ready=new Promise<void>((resolve,reject)=>{accept=resolve;refuse=reject;}),required=typeof task.definition.execution.readyWhen==="string"?[task.definition.execution.readyWhen]:Array.isArray(task.definition.execution.readyWhen)?task.definition.execution.readyWhen as string[]:[],seen=new Set<string>(),dependency=Object.values(plan.tasks).some(consumer=>consumer.dependencies.includes(task.id));
    const declaration=required.length?undefined:readReadinessDeclarationV1(task.definition.metadata,task.id),watch:ReadinessWatchV1|undefined=declaration?watchReadinessV1(resolveReadinessV1(declaration,{...process.env,...task.definition.execution.env},task.id),controller.signal):undefined;
    if(watch)void watch.ready.then(address=>{if(!observed){observed=true;sayBuildV1("bazel.taskReady",{task:task.id,address:String(address)});accept();}});
    const completion=runOwnedCommand(bazel,[...startup,"run",...options,"//:"+task.label,"--",chosen.runner,chosen.snapshot,chosen.sha256,"birth-launch",join(workspace,task.label+".json"),...emitted.get(task.id)!.restore.map(label=>join(bin,label+".snapshot"))],workspace,task.id,0,{deadline:phaseControl,...rendering,signal:control.commandSignal,env:client(),onLine:line=>{if(watch){watch.observe(line+"\n");return;}for(const marker of required)if(line.includes(marker))seen.add(marker);if(required.length?seen.size===required.length:line.includes(`[bazel] task-started ${task.id}`)){observed=true;accept();}}});
    completion.then(()=>{watch?.stop();if(!controller.signal.aborted&&(!observed||dependency)){const error=Error(`Continuous task exited ${observed?"while required by selected tasks":"before readiness"}: ${task.id}`);refuse(error);fail(error);}},error=>{watch?.stop();refuse(error);fail(error);});services.push({task,completion});await Promise.race([ready,failed]);
   }
   const evidence=bazelEvidenceDirectoryV1(process.env);
   const batch=bazelCommandPlanV1({mode:"execute",base:[...options.filter(option=>!option.startsWith("--jobs=")&&option!=="--keep_going"&&option!=="--subcommands"),...bazelTaskReportOptionsV1(process.env)],jobs,bail:request.bail===true,verbose:request.verbose===true,skipCache:request.skipCache===true,events:bazelBuildEventsFileV1(storage.paths,session.slot),tasks:plan.selected.map(id=>({label:"//:"+plan.tasks[id]!.label,kind:emitted.get(id)!.kind}))}).steps[0];
   if(batch){building=runBazelBatchWithChurnV1(failures,()=>profilePhaseV1("bazel.invoke",()=>runOwnedCommand(bazel,[...startup,batch.verb,...batch.options,...bazelEvidenceFlagsV1(evidence),...batch.targets],workspace,"bazel:"+batch.verb,0,{deadline:phaseControl,...rendering,signal:control.commandSignal,env:client()})),{signal:control.commandSignal}).catch(async error=>{await reportBazelFailureTailsV1(failures,resolveLanguageV1(CATALOG_LANGUAGES_V1,[],process.env).language,text=>{process.stderr.write(text);}).catch(()=>0);throw error;}).finally(()=>recordBazelBuildMetricsV1(root,storage.paths,session.slot,phaseControl));await Promise.race([building,failed]);}
   if(evidence!==undefined&&batch)await writeBazelClosureEvidenceV1(evidence,{plan,query:expression=>captureOwnedCommandV1(bazel,[...startup,"cquery",...options.filter(option=>!settings.flags.includes(option)),"--output=label",expression],workspace,{signal,control:phaseControl,env:client()})});
   for(const id of plan.selected){const action=emitted.get(id)!;if(action.kind==="task"||action.kind==="hermetic")await restoreBazelSnapshotV1(root,join(bin,action.label+".snapshot"),invocation,phaseControl);}
   await Promise.race([Promise.resolve(onStarted?.()),failed]);
   await Promise.race([Promise.all(services.filter(service=>plan.selected.includes(service.task.id)).map(service=>service.completion)),failed]);
  },async()=>{controller.abort(Error("Bazel selected task closure completed"));await withBazelTaskCleanupV1(()=>control.stop(),async()=>{await Promise.allSettled([...services.map(service=>service.completion),...(building?[building]:[])]);signal.removeEventListener("abort",cancel);});});
  return 0;
  }finally{await proxy.stop();}
 })();
}

/** ✅️ Executes only the checksum-bound captured backend inside the actual child birth. */
export async function runCapturedBuildSourceV1(argv:string[],proof?:{version:1;snapshot:string;sha256:string;loaderSha256?:string;recheck?:()=>void}):Promise<void>{
 const adapter=bazelCapturedImplementationV1(proof),recheck=proof!.recheck;if(argv[0]==="planner"){if(typeof recheck!=="function")throw new Error("Captured planner Source recheck required");await receiveScriptProcessInvocation(process.env,async original=>{const[input,digest,output]=argv.slice(1);if(!input||!output||!isAbsolute(input)||!isAbsolute(output)||dirname(input)!==dirname(adapter.snapshot)||dirname(output)!==dirname(input))throw new Error("Owned captured planner data paths required");const bytes=await readBazelBirthFileV1(input,plannerSchema.definitions.Policy.const.maximumDataBytes,()=>checkScriptInvocation(original));if(hash(bytes)!==digest)throw new Error("Captured planner data changed");const value=JSON.parse(bytes.toString("utf8"));if(validateJsonSchemaSubset(plannerSchema,value).length)throw new Error("Closed captured planner data required");requireBazelImplementationV1(value.adapter,adapter);const implementation=value.implementation as BazelImplementationV1;requireBazelImplementationV1(implementation,implementation);if(implementation.snapshot!==join(dirname(adapter.snapshot),"implementation.json")||implementation.runner!==adapter.runner||implementation.loaderSha256!==adapter.loaderSha256||buildSourceClosureIdentityV1(await captureBuildSourceClosureV1(value.root,bazelImplementationEntryV1(value.root),original,bazelImplementationScopeV1))!==implementation.sha256)throw new Error("Exact captured Bazel implementation required");const scopes=(value.scopes??{}) as Record<string,BazelImplementationV1>,rows=bazelScopesFromEnvironmentV1(process.env);for(const[id,scoped]of Object.entries(scopes)){requireBazelImplementationV1(scoped,scoped);if(scoped.snapshot!==join(dirname(adapter.snapshot),`implementation.${id}.json`)||scoped.runner!==adapter.runner||scoped.loaderSha256!==adapter.loaderSha256||buildSourceClosureIdentityV1((await captureBazelImplementationV1(value.root,bazelImplementationEntryV1(value.root),original,bazelScopeByIdV1(id,rows).scope,bazelScopeByIdV1(id,rows).scheduling)).keyed)!==scoped.sha256)throw new Error("Exact captured Bazel implementation scope required: "+id);}issueBuildTaskEnvironmentV1(value.root,original,{kind:"noop"},[],process.env);const graph=readBuildGraphV1(value.graph);recheck();await withBazelStorageV1(value.root,original,createIssuedResourceControlV1(original,"cache:entry",0),async(storage,actualPhase)=>{if(value.workspace!==dirname(adapter.snapshot)||!value.workspace.startsWith(storage.paths.workspace+sep)||!/^[sd][0-9]{1,2}[\\/][0-9a-f]{16}$/u.test(value.workspace.slice(storage.paths.workspace.length+1)))throw new Error("Declared captured planner workspace required");const result=await publishCapturedBazelGraphV1(value.root,graph,value.request,original,storage,actualPhase,adapter,implementation,recheck,value.workspace,scopes);if(validateJsonSchemaSubset(plannerSchema.definitions.Result,result).length)throw new Error("Closed captured Bazel planner result required");recheck();checkScriptInvocation(original);await writeBazelImmutableInputV1(output,JSON.stringify(result),plannerSchema.definitions.Policy.const.maximumDataBytes,original);checkScriptInvocation(original);worldWitnessV1()?.finish();});});return;}installBazelOrchestrationV1({withEnvironment:withBuildOrchestrationTaskEnvironmentV1,plan:invocation=>(graph,request)=>bazelTaskPlanOfV1(graph,bazelAuthorizedRequestV1(request,invocation))});await runBazelActionEntryV1(argv,adapter,recheck);
}

if(isMainModuleV1(import.meta.url))throw refuseBuildV1("failed","tools.bazel-task-entry-requires-its-captured-implementation");
