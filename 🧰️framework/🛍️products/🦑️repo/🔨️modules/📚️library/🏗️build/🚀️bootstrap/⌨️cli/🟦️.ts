/** ⌨️ Closed native frontend recovery before JavaScript image or graph admission. */
import {captureBoundedSourceRevisionV1,captureWorkspaceProjectRevisionV1} from "../../📥️inputs/🔏️revision/🟨️.mjs";
import {join} from "node:path";
import {laneBoundPathV1} from "../../📸️snapshot/🧲️lane-bound/🟨️.mjs";
import {lstatSync} from "node:fs";
import {nativeStatfsSyncV1} from "../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";
import {machinePathV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {IMAGE_RECOVERY_VOLUME_ENV_V1,meetsImageRecoveryPressureV1,readImageRecoveryVolumeV1} from "../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/♻️reset/🧭️volume/🟦️.ts";
import imagePolicy from "../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🔣️policy.json" with {type:"json"};
import diskRecoverySchema from "../../🌡️host-capacity/🧹️disk-recovery/🧬️schema/🔣️.json" with {type:"json"};
import type {RepositoryCachePartitionIdV1} from "../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import {validateJsonSchemaSubset} from "../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {requireIssuedResourceControlInvocationV1,type ScriptInvocation} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import { refuseBuildV1 } from "../../📖️texts/🟦️.ts";
import {isExactAutomaticRustReclaimV1,isRustReclaimOriginalSelectionV1} from "./🎯️selector/🟦️.ts";

const protocol=schema.$defs.Protocol.const;
type ElasticImageProfileV1="graph"|"rust"|"products";
type NativeImageRecoveryTargetV1=Readonly<{operation:"reclaim";profile:RepositoryCachePartitionIdV1}>|Readonly<{operation:"reclaim-wait";profile:"rust"}>|Readonly<{operation:"grow";profile:"rust"}>|Readonly<{operation:"regrow";profile:ElasticImageProfileV1}>;
export type NativeRepoRecoveryPlanV1=Readonly<{kind:"native-dependencies";target:"cargo";owner:string}>|Readonly<{kind:"frontend";target:"build"|"install";owner:string;mode?:"prototype"|"release"}>|Readonly<{kind:"terminal-hook";target:"start"|"attach";owner:string}>|Readonly<{kind:"maintenance";target:"preview"|"retire";owner:string}>|Readonly<{kind:"cache-reset";target:"graph"|"nx"|"rust"|"products";owner:string}>|Readonly<{kind:"cache-image";target:NativeImageRecoveryTargetV1;owner:string}>;
export type NativeRepoRecoveryContextV1=Readonly<{root:string;repoRoot:string;invocation:ScriptInvocation;control:ResourceLeaseControl}>;
export type NativeRepoRecoveryPortsV1=Readonly<{nativeDependencies?:(context:NativeRepoRecoveryContextV1,target:"cargo")=>Promise<void>;build?:(context:NativeRepoRecoveryContextV1)=>Promise<void>;install?:(context:NativeRepoRecoveryContextV1)=>Promise<void>;child?:(root:string,args:readonly string[],original:ScriptInvocation,phase:ResourceLeaseControl)=>Promise<void>;terminalHook?:(context:NativeRepoRecoveryContextV1,target:"start"|"attach")=>Promise<void>;maintenance?:(context:NativeRepoRecoveryContextV1,operation:"preview"|"retire")=>Promise<void>;reset?:(context:NativeRepoRecoveryContextV1,profile:"graph"|"nx"|"rust"|"products")=>Promise<void>;image?:(context:NativeRepoRecoveryContextV1,operation:NativeImageRecoveryTargetV1)=>Promise<void>}>;

/** 🎯️ Selects only fixed authored recovery commands, retaining ordinary graph semantics otherwise; the owner manifests are read through the lane a snapshot run executes in, because the implementation image of such a run admits only the lane's own files and refuses a read of the live tree.
 * @see ../../📸️snapshot/🧲️lane-bound/🟨️.mjs */
export function readNativeRepoRecoveryPlanV1(root:string,args:readonly string[]):NativeRepoRecoveryPlanV1|undefined {
 if(args[0]!=="run")return undefined;const target=args[1]?.split(":");if(!target||target.length<2||target.length>3)return undefined;
 const dependencies=protocol.nativeDependencies;
 if(target.length===2&&target[0]===dependencies.project&&target[1]===dependencies.target&&args.length===3&&["--exclude-dependencies","--exclude-dependencies=true"].includes(args[2]!)){
  const observed=captureWorkspaceProjectRevisionV1(laneBoundPathV1(root)),project=JSON.parse(observed.text!) as {name?:unknown;targets?:Record<string,unknown>};
  if(project.name!==dependencies.project||validateJsonSchemaSubset(schema.$defs.NativeDependenciesTarget,project.targets?.[dependencies.target]).length)throw Error("Exact authored native dependencies target required");
  return Object.freeze({kind:"native-dependencies",target:dependencies.kind as "cargo",owner:root});
 }
 const hooks=protocol.terminalHooks;
 if(target.length===2&&target[0]===hooks.project&&Object.hasOwn(hooks.targets,target[1]!)){
  if(args.length!==2&&!(args.length===3&&args[2]==="--parallel=1"))return undefined;
  const command=hooks.targets[target[1] as keyof typeof hooks.targets],observed=captureWorkspaceProjectRevisionV1(laneBoundPathV1(root));
  const project=JSON.parse(observed.text!) as {name?:unknown;targets?:Record<string,{options?:{command?:unknown}}>},declaration=project?.targets?.[target[1]!];
  if(project?.name!==hooks.project||validateJsonSchemaSubset(schema.$defs.TerminalHookTarget,declaration).length||declaration?.options?.command!=="repo setup devcontainer "+command)throw Error("Exact dependency-free devcontainer hook required / Exakter Devcontainer-Hook ohne Abhängigkeiten erforderlich");
  return Object.freeze({kind:"terminal-hook",target:command as "start"|"attach",owner:root});
 }
 const maintenance=target[0]===protocol.maintenance.project&&Object.hasOwn(protocol.maintenance.targets,target[1]!),frontend=target[0]===protocol.project&&protocol.targets.includes(target[1]!),reset=target[0]===protocol.reset.project&&Object.hasOwn(protocol.reset.targets,target[1]!);const image=target[0]===protocol.reset.project&&Object.hasOwn(protocol.reset.imageTargets,target[1]!);if(!maintenance&&!frontend&&!reset&&!image)return undefined;
 let mode=target[2];
 if(mode!==undefined&&(!frontend||validateJsonSchemaSubset(schema.$defs.FrontendMode,mode).length))return undefined;
 let parallel=false;
 for(let index=2;index<args.length;index++){
  const flag=args[index]!;
  if(frontend&&/^(?:--configuration|-c)(?:=|$)/u.test(flag)){
   const delimiter=flag.indexOf("="),chosen=delimiter===-1?args[++index]:flag.slice(delimiter+1);
   if(chosen===undefined||validateJsonSchemaSubset(schema.$defs.FrontendMode,chosen).length||mode!==undefined&&mode!==chosen)return undefined;
   mode=chosen;continue;
  }
  if(!parallel&&/^--parallel=[1-9][0-9]*$/u.test(flag)&&!validateJsonSchemaSubset(schema.$defs.CapacityParallelJobs,Number(flag.slice(11))).length){parallel=true;continue;}
  if(flag==="--output"&&args[index+1]==="stream"){index++;continue;}
  if(!protocol.options.includes(flag)&&!(frontend&&target[1]==="build"&&protocol.buildOnlyOptions.includes(flag)))return undefined;
 }
 const owner=join(root,reset||image?protocol.reset.owner:maintenance?protocol.maintenance.owner:protocol.owner),captured=captureBoundedSourceRevisionV1(laneBoundPathV1(join(owner,"📋️project.json")),protocol.maximumOwnerBytes,true),manifest=JSON.parse(captured.text!);
 if(validateJsonSchemaSubset(reset||image?schema.$defs.ResetOwner:maintenance?schema.$defs.MaintenanceOwner:schema.$defs.Owner,manifest).length)throw Error("Exact authored native recovery owner and dependencies required");
 if(image){
  const targetName=target[1] as keyof typeof protocol.reset.imageTargets,operation=protocol.reset.imageTargets[targetName],profile=targetName.slice(("cache-"+operation+"-").length);
  const declared=(manifest as {targets:Record<string,{options?:{command?:unknown}}>}).targets[targetName];
  const command="repo ./📜️script.ts "+operation+" "+profile+(operation==="regrow"?" --pressed":"");
  if(validateJsonSchemaSubset(schema.$defs.ImageOwnerTarget,declared).length||declared?.options?.command!==command)throw Error("Exact authored Native image maintenance target required");
  const selected:NativeImageRecoveryTargetV1|undefined=operation==="reclaim-wait"||operation==="grow"?{operation,profile:"rust"}:operation==="reclaim"?{operation,profile:profile as RepositoryCachePartitionIdV1}:operation==="regrow"?{operation,profile:profile as ElasticImageProfileV1}:undefined;
  if(selected===undefined)throw Error("Exact authored Native image maintenance target required");
  return Object.freeze({kind:"cache-image",target:Object.freeze(selected),owner});
 }
 return reset?Object.freeze({kind:"cache-reset",target:protocol.reset.targets[target[1] as keyof typeof protocol.reset.targets] as "graph"|"nx"|"rust"|"products",owner:join(root,protocol.reset.scriptRoot)}):maintenance?Object.freeze({kind:"maintenance",target:protocol.maintenance.targets[target[1] as keyof typeof protocol.maintenance.targets] as "preview"|"retire",owner:join(root,protocol.maintenance.scriptRoot)}):Object.freeze({kind:"frontend",target:target[1] as "build"|"install",owner,...mode===undefined?{}:{mode:mode as "prototype"|"release"}});
}

/** 🚦️ Refuses a dispatch of the issued automatic Rust reclaim whose resolved vector is not the exact authored one or whose native plan is not the Rust image reclaim, so a changed or unplanned request never runs the reclaim; any other selection passes.
 * @see ./🎯️selector/🟦️.ts */
export function requireRustReclaimDispatchV1(selection:readonly string[],resolved:readonly string[],plan:NativeRepoRecoveryPlanV1|undefined):void{
 if(!isRustReclaimOriginalSelectionV1(selection))return;
 if(!isExactAutomaticRustReclaimV1(resolved)||plan?.kind!=="cache-image"||plan.target.operation!=="reclaim"||plan.target.profile!=="rust")throw Error("Exact authored automatic Rust reclaim required");
}

/** 💽️ Lets an exact fixed image owner reclaim in place, or recover automatically under verified pressure. */
export function admitsNativeImageDiskRecoveryV1(root:string,plan:NativeRepoRecoveryPlanV1|undefined,environment:Readonly<Record<string,string|undefined>>,platform:string=process.platform,observe=observeImageRecoveryDeviceV1):boolean{
 if(platform!=="darwin"||plan?.kind!=="cache-image"||plan.target.operation==="grow")return false;
 const child=environment[diskRecoverySchema.definitions.Policy.const.environmentChild],wire=environment[IMAGE_RECOVERY_VOLUME_ENV_V1];
 const waiting=plan.target.operation==="reclaim-wait",manual=child===undefined&&wire===undefined&&(waiting||plan.target.operation==="reclaim");
 if(waiting&&!manual)return false;
 if(!manual&&child!=="1")return false;
 try{
  const declaration=imagePolicy.partitions[plan.target.profile];
  if(!declaration)return false;
  const device=observe(machinePathV1(root,declaration.directory));
  if(device===undefined)return false;
  if(manual)return !waiting||device.availableBytes<Math.min(device.totalBytes,imagePolicy.elastic.rust.reclaimTightHostFreeBytes);
  const recovery=readImageRecoveryVolumeV1(wire);
  return recovery!==undefined&&meetsImageRecoveryPressureV1(device,recovery);
 }catch{return false;}
}
function observeImageRecoveryDeviceV1(directory:string):Readonly<{device:number;availableBytes:number;totalBytes:number}>|undefined{
 const root=lstatSync(directory),file=lstatSync(join(directory,"fixed.dmg"));
 if(!root.isDirectory()||root.isSymbolicLink()||!file.isFile()||file.isSymbolicLink()||file.nlink!==1||file.dev!==root.dev)return undefined;
 const volume=nativeStatfsSyncV1(directory);
 return{device:file.dev,availableBytes:volume.bavail*volume.bsize,totalBytes:volume.blocks*volume.bsize};
}

/** 🧬️ Closes the installation's authored build dependency before the Original is issued. */
export function nativeRepoRecoveryBuildDescendantsV1(root:string,args:readonly string[]):readonly (readonly string[])[] {
 const plan=readNativeRepoRecoveryPlanV1(root,args);return plan?.kind==="frontend"&&plan.target==="install"?[protocol.buildChild]:[];
}

/** 🔌️ Supplies the recovery ports of one selected plan: the owners are injected, so this module never imports the layers that run above it. */
export type NativeRepoRecoveryPortSourceV1=NativeRepoRecoveryPortsV1|((plan:NativeRepoRecoveryPlanV1)=>Promise<NativeRepoRecoveryPortsV1>);

/** 🛡️ Executes the existing owner beneath the exact genuine incoming Original and phase. */
export async function runNativeRepoRecoveryV1(root:string,args:readonly string[],original:ScriptInvocation,phase:ResourceLeaseControl,source:NativeRepoRecoveryPortSourceV1):Promise<boolean> {
 requireIssuedResourceControlInvocationV1(phase,original);checkResourceLeaseControl(phase);const plan=readNativeRepoRecoveryPlanV1(root,args);if(!plan)return false;
 if(plan.kind==="frontend"&&plan.mode!==undefined&&plan.mode!==(original.capabilities as {buildMode?:string}|undefined)?.buildMode)throw Error("Original native recovery build mode required");
 const ports=typeof source==="function"?await source(plan):source;
 checkResourceLeaseControl(phase);const context=Object.freeze({root:plan.owner,repoRoot:root,invocation:original,control:phase});
 if(plan.kind==="native-dependencies"){
  const {readOwnedBuildInvocationV1}=await import("../../📥️caller/🪪️owned/🟦️.ts"),authority=readOwnedBuildInvocationV1(root,original,args);
  if(authority.workspaceRoot!==root||authority.originalRoot!==undefined&&authority.originalRoot!==root)throw Error("Original native dependencies checkout required");
  if(!ports.nativeDependencies)throw Error("Exact native dependencies owner port required");
  await ports.nativeDependencies(context,plan.target);
 }
 else if(plan.kind==="cache-reset"){if(!ports.reset)throw refuseBuildV1("invalid","bootstrap.exact-inactive-repository-cache-reset-owner-port");await ports.reset(context,plan.target);}
 else if(plan.kind==="terminal-hook"){
  const {readOwnedBuildInvocationV1}=await import("../../📥️caller/🪪️owned/🟦️.ts");
  const authority=readOwnedBuildInvocationV1(root,original,args);
  if(authority.workspaceRoot!==root||authority.originalRoot!==undefined&&authority.originalRoot!==root)throw refuseBuildV1("invalid","bootstrap.held-original-devcontainer-checkout-required");
  if(!ports.terminalHook)throw refuseBuildV1("invalid","bootstrap.exact-devcontainer-lifecycle-owner-port-required");
  checkResourceLeaseControl(phase);await ports.terminalHook(context,plan.target);
 }
 else if(plan.kind==="cache-image"){if(!ports.image)throw refuseBuildV1("invalid","bootstrap.exact-native-image-owner-port-required");await ports.image(context,plan.target);}
 else if(plan.kind==="maintenance"){if(!ports.maintenance)throw refuseBuildV1("invalid","bootstrap.exact-maintenance-owner-port-required");await ports.maintenance(context,plan.target);}
 else if(plan.target==="install"){if(!ports.child||!ports.install)throw refuseBuildV1("invalid","bootstrap.exact-native-installation-ports-required");await ports.child(root,protocol.buildChild,original,phase);checkResourceLeaseControl(phase);await ports.install(context);}else{if(!ports.build)throw refuseBuildV1("invalid","bootstrap.exact-native-build-port-required");await ports.build(context);}
 checkResourceLeaseControl(phase);return true;
}
