/** ⌨️ Closed native frontend recovery before JavaScript implementation or graph admission. */
import {captureMatchingSourceRevisionV1,captureWorkspaceProjectRevisionV1,capturedPhysicalSourceRootV1} from "../../📥️inputs/🔏️revision/🟨️.mjs";
import {join} from "node:path";
import {laneBoundPathV1} from "../../📸️snapshot/🧲️lane-bound/🟨️.mjs";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import {validateJsonSchemaSubset} from "../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {requireIssuedResourceControlInvocationV1,type ScriptInvocation} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import { refuseBuildV1 } from "../../📖️texts/🟦️.ts";

const protocol=schema.$defs.Protocol.const;
type NativeDependencyRecoveryKindV1="cargo"|"python";
export type NativeRepoRecoveryPlanV1=Readonly<{kind:"native-dependencies";target:NativeDependencyRecoveryKindV1;owner:string;manifest?:string}>|Readonly<{kind:"frontend";target:"build"|"install";owner:string;mode?:"prototype"|"release";skipBuild?:true}>|Readonly<{kind:"terminal-hook";target:"start"|"attach";owner:string}>|Readonly<{kind:"maintenance";target:"preview"|"retire";owner:string}>|Readonly<{kind:"cache-reset";target:"graph"|"nx"|"rust"|"products";owner:string}>;
export type NativeRepoRecoveryContextV1=Readonly<{root:string;repoRoot:string;invocation:ScriptInvocation;control:ResourceLeaseControl}>;
export type NativeRepoRecoveryPortsV1=Readonly<{nativeDependencies?:(context:NativeRepoRecoveryContextV1,target:NativeDependencyRecoveryKindV1,manifest?:string)=>Promise<void>;build?:(context:NativeRepoRecoveryContextV1)=>Promise<void>;install?:(context:NativeRepoRecoveryContextV1)=>Promise<void>;child?:(root:string,args:readonly string[],original:ScriptInvocation,phase:ResourceLeaseControl)=>Promise<void>;terminalHook?:(context:NativeRepoRecoveryContextV1,target:"start"|"attach")=>Promise<void>;maintenance?:(context:NativeRepoRecoveryContextV1,operation:"preview"|"retire")=>Promise<void>;reset?:(context:NativeRepoRecoveryContextV1,profile:"graph"|"nx"|"rust"|"products")=>Promise<void>}>;

/** 🎯️ Selects only fixed authored recovery commands, retaining ordinary graph semantics otherwise; the owner manifests are read through the lane a snapshot run executes in, because the implementation image of such a run admits only the lane's own files and refuses a read of the live tree.
 * @see ../../📸️snapshot/🧲️lane-bound/🟨️.mjs */
export function readNativeRepoRecoveryPlanV1(root:string,args:readonly string[]):NativeRepoRecoveryPlanV1|undefined {
 if(args[0]!=="run")return undefined;const target=args[1]?.split(":");if(!target||target.length<2||target.length>3)return undefined;
 const dependencies=protocol.nativeDependencies,dependencyTarget=target[1]!;
 if(target.length===2&&target[0]===dependencies.project&&Object.hasOwn(dependencies.targets,dependencyTarget)&&(args.length===3||args.length===5&&dependencyTarget==="deps-cargo"&&args[3]==="--cargo-manifest"&&validateJsonSchemaSubset(schema.$defs.NativeScopedCargoRecovery,{manifest:args[4]}).length===0)&&["--exclude-dependencies","--exclude-dependencies=true"].includes(args[2]!)){
  const kind=dependencies.targets[dependencyTarget as keyof typeof dependencies.targets];
  if(kind!=="cargo"&&kind!=="python")throw Error("Exact native recovery kind required");
  const targetSchema=kind==="cargo"?schema.$defs.NativeDependenciesTarget:schema.$defs.NativePythonDependenciesTarget;
  const observed=captureWorkspaceProjectRevisionV1(laneBoundPathV1(root)),project=JSON.parse(observed.text!) as {name?:unknown;targets?:Record<string,unknown>};
  if(project.name!==dependencies.project||validateJsonSchemaSubset(targetSchema,project.targets?.[dependencyTarget],schema).length)throw Error("Exact authored native dependencies target required");
  return Object.freeze({kind:"native-dependencies",target:kind,owner:root,...args.length===5?{manifest:args[4]!}:{}});
 }
 const hooks=protocol.terminalHooks;
 if(target.length===2&&target[0]===hooks.project&&Object.hasOwn(hooks.targets,target[1]!)){
  if(args.length!==2&&!(args.length===3&&args[2]==="--parallel=1"))return undefined;
  const command=hooks.targets[target[1] as keyof typeof hooks.targets],observed=captureWorkspaceProjectRevisionV1(laneBoundPathV1(root));
  const project=JSON.parse(observed.text!) as {name?:unknown;targets?:Record<string,{options?:{command?:unknown}}>},declaration=project?.targets?.[target[1]!];
  if(project?.name!==hooks.project||validateJsonSchemaSubset(schema.$defs.TerminalHookTarget,declaration).length||declaration?.options?.command!=="repo setup devcontainer "+command)throw Error("Exact dependency-free devcontainer hook required / Exakter Devcontainer-Hook ohne Abhängigkeiten erforderlich");
  return Object.freeze({kind:"terminal-hook",target:command as "start"|"attach",owner:root});
 }
 const maintenance=target[0]===protocol.maintenance.project&&Object.hasOwn(protocol.maintenance.targets,target[1]!),frontend=target[0]===protocol.project&&protocol.targets.includes(target[1]!),reset=target[0]===protocol.reset.project&&Object.hasOwn(protocol.reset.targets,target[1]!);if(!maintenance&&!frontend&&!reset)return undefined;
 let mode=target[2];
 if(mode!==undefined&&(!frontend||validateJsonSchemaSubset(schema.$defs.FrontendMode,mode).length))return undefined;
 let parallel=false,skipBuild=false;
 for(let index=2;index<args.length;index++){
  const flag=args[index]!;
  if(frontend&&/^(?:--configuration|-c)(?:=|$)/u.test(flag)){
   const delimiter=flag.indexOf("="),chosen=delimiter===-1?args[++index]:flag.slice(delimiter+1);
   if(chosen===undefined||validateJsonSchemaSubset(schema.$defs.FrontendMode,chosen).length||mode!==undefined&&mode!==chosen)return undefined;
   mode=chosen;continue;
  }
  if(!parallel&&/^--parallel=[1-9][0-9]*$/u.test(flag)&&!validateJsonSchemaSubset(schema.$defs.CapacityParallelJobs,Number(flag.slice(11))).length){parallel=true;continue;}
  if(flag==="--output"&&args[index+1]==="stream"){index++;continue;}
  if(frontend&&target[1]==="install"&&protocol.installOnlyOptions.includes(flag)){
   if(skipBuild)return undefined;
   skipBuild=true;continue;
  }
  if(!protocol.options.includes(flag)&&!(frontend&&target[1]==="build"&&protocol.buildOnlyOptions.includes(flag)))return undefined;
 }
 if(skipBuild&&mode!==undefined&&mode!=="release")return undefined;
 const ownerPath=reset?protocol.reset.owner:maintenance?protocol.maintenance.owner:protocol.owner,owner=join(root,ownerPath),manifestPath=laneBoundPathV1(join(owner,"📋️project.json")),capturedRoot=capturedPhysicalSourceRootV1(),capturedPath=capturedRoot===undefined?manifestPath:join(capturedRoot,ownerPath,"📋️project.json"),captured=captureMatchingSourceRevisionV1(manifestPath,capturedPath,protocol.maximumOwnerBytes,true),manifest=JSON.parse(captured.text!);
 if(validateJsonSchemaSubset(reset?schema.$defs.ResetOwner:maintenance?schema.$defs.MaintenanceOwner:schema.$defs.Owner,manifest).length)throw Error("Exact authored native recovery owner and dependencies required");
 return reset?Object.freeze({kind:"cache-reset",target:protocol.reset.targets[target[1] as keyof typeof protocol.reset.targets] as "graph"|"nx"|"rust"|"products",owner:join(root,protocol.reset.scriptRoot)}):maintenance?Object.freeze({kind:"maintenance",target:protocol.maintenance.targets[target[1] as keyof typeof protocol.maintenance.targets] as "preview"|"retire",owner:join(root,protocol.maintenance.scriptRoot)}):Object.freeze({kind:"frontend",target:target[1] as "build"|"install",owner,...mode===undefined?{}:{mode:mode as "prototype"|"release"},...skipBuild?{skipBuild:true as const}:{}});
}

/** 🧬️ Closes the installation's authored build dependency before the Original is issued. */
export function nativeRepoRecoveryBuildDescendantsV1(root:string,args:readonly string[]):readonly (readonly string[])[] {
 const plan=readNativeRepoRecoveryPlanV1(root,args);return plan?.kind==="frontend"&&plan.target==="install"&&!plan.skipBuild?[protocol.buildChild]:[];
}

/** 🔌️ Supplies the recovery ports of one selected plan: the owners are injected, so this module never imports the layers that run above it. */
export type NativeRepoRecoveryPortSourceV1=NativeRepoRecoveryPortsV1|((plan:NativeRepoRecoveryPlanV1)=>Promise<NativeRepoRecoveryPortsV1>);

/** 🛡️ Executes the existing owner beneath the exact genuine incoming Original and phase. */
export async function runNativeRepoRecoveryV1(root:string,args:readonly string[],original:ScriptInvocation,phase:ResourceLeaseControl,source:NativeRepoRecoveryPortSourceV1):Promise<boolean> {
 requireIssuedResourceControlInvocationV1(phase,original);checkResourceLeaseControl(phase);const plan=readNativeRepoRecoveryPlanV1(root,args);if(!plan)return false;
 if(plan.kind==="frontend"&&plan.mode!==undefined&&plan.mode!==(original.capabilities as {buildMode?:string}|undefined)?.buildMode)throw Error("Original native recovery build mode required");
 if(plan.kind==="frontend"&&plan.skipBuild){
  const {readOwnedBuildInvocationV1}=await import("../../📥️caller/🪪️owned/🟦️.ts"),authority=readOwnedBuildInvocationV1(root,original,args);
  if(authority.buildMode!=="release"||authority.workspaceRoot!==root||authority.originalRoot!==undefined&&authority.originalRoot!==root)throw Error("Original native recovery build mode required");
  checkResourceLeaseControl(phase);
 }
 const ports=typeof source==="function"?await source(plan):source;
 checkResourceLeaseControl(phase);const context=Object.freeze({root:plan.owner,repoRoot:root,invocation:original,control:phase});
 if(plan.kind==="native-dependencies"){
  const {readOwnedBuildInvocationV1}=await import("../../📥️caller/🪪️owned/🟦️.ts"),authority=readOwnedBuildInvocationV1(root,original,args);
  if(authority.workspaceRoot!==root||authority.originalRoot!==undefined&&authority.originalRoot!==root)throw Error("Original native dependencies checkout required");
  if(!ports.nativeDependencies)throw Error("Exact native dependencies owner port required");
  await ports.nativeDependencies(context,plan.target,plan.manifest);
 }
 else if(plan.kind==="cache-reset"){if(!ports.reset)throw refuseBuildV1("invalid","bootstrap.exact-inactive-repository-cache-reset-owner-port");await ports.reset(context,plan.target);}
 else if(plan.kind==="terminal-hook"){
  const {readOwnedBuildInvocationV1}=await import("../../📥️caller/🪪️owned/🟦️.ts");
  const authority=readOwnedBuildInvocationV1(root,original,args);
  if(authority.workspaceRoot!==root||authority.originalRoot!==undefined&&authority.originalRoot!==root)throw refuseBuildV1("invalid","bootstrap.held-original-devcontainer-checkout-required");
  if(!ports.terminalHook)throw refuseBuildV1("invalid","bootstrap.exact-devcontainer-lifecycle-owner-port-required");
  checkResourceLeaseControl(phase);await ports.terminalHook(context,plan.target);
 }
 else if(plan.kind==="maintenance"){if(!ports.maintenance)throw refuseBuildV1("invalid","bootstrap.exact-maintenance-owner-port-required");await ports.maintenance(context,plan.target);}
 else if(plan.target==="install"){
  if(!ports.install)throw refuseBuildV1("invalid","bootstrap.exact-native-installation-ports-required");
  if(!plan.skipBuild){
   if(!ports.child)throw refuseBuildV1("invalid","bootstrap.exact-native-installation-ports-required");
   await ports.child(root,protocol.buildChild,original,phase);checkResourceLeaseControl(phase);
  }
  await ports.install(context);
 }else{if(!ports.build)throw refuseBuildV1("invalid","bootstrap.exact-native-build-port-required");await ports.build(context);}
 checkResourceLeaseControl(phase);return true;
}
