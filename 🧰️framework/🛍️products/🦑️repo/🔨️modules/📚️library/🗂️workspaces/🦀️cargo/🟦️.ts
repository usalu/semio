import {CargoMembershipStaleV1,cargoMembershipDriftV1} from "./🧭️membership/📋️drift/🟦️.ts";
import{routeRegisteredCommandV1}from"../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧰️tools/🟦️.ts";
import {isRepoErrorV1} from "../../../../../../🔨️modules/🏃️process/🏗️build/🗣️language/🚨️error/🟦️.ts";
import{profilePhaseV1}from"../../🏗️build/⏱️profile/🟨️.mjs";
import{closePreparationV1}from"../../🏗️build/🦀️cargo-closure/🛠️preparation/🟦️.ts";
import{ConcurrentEditErrorV1,STALE_IMPLEMENTATION_CODES_V1,churnLanguagesV1,concurrentEditOfV1,concurrentEditV1,retryOnConcurrentEditV1}from"../../../../../../🔨️modules/📁️filesystem/🧾️observation/🔁️churn/🟦️.ts";
import selectionSchema from"./🧬️schema/🎯️selection.json"with{type:"json"};
import cargoRequestSchema from"../../🏗️build/⌨️command/🦀️cargo/📥️request/🧬️schema/🔣️.json"with{type:"json"};
import{requireIssuedResourceControlV1,withRequestedIssuedResourceControlV1,withIssuedResourceOperationV1}from"../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import{checkResourceLeaseControl,requireMaterializedPathV1}from"../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import{readPhysicalCargoSourceV1}from"../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/📥️source/🎟️admission/📖️read/🟦️.ts";
import {captureOwnedCommandResultV1,readOwnedCommandEncodingContextV1} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";
import type {ResourceLeaseControl} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {parseCargoPreparationStorageV1,type CargoPreparationStorageV1} from "./🛠️preparation/📦️storage/🟦️.ts";
import {retainedCargoRecipeMemoLookupV1,type CargoPreparationBatchV1} from "./🛠️preparation/🟦️.ts";
import type {CargoPreparationControlV1,CargoWorkspaceControlV1,CargoWorkspaceProgressV1} from "./🛠️preparation/🎛️control/🟦️.ts";
import type {CargoRecipeMemoStoreV1} from "./🛠️preparation/🧾️recipe-memo/🟦️.ts";
import {createHash} from "node:crypto";
import {runOwnedCommand,type OwnedCommandOptions} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";
import {readCargoPreparationObservationFileV1,readCargoPreparationProgramContextV1,readCargoPreparationSourceEditV1,admitCargoPreparationObservationV1,assertCargoPreparationObservationCurrentV1,cargoPreparationProgramSourcesV1,assertRetainedCargoPreparationProgramV1,retainedCargoPreparationEnvironmentV1,type RetainedCargoPreparationBridgeV1,type CargoPreparationObservationV1} from "./🛠️preparation/🧾️custody/🟦️.ts";
import {cargoPreparationWitnessHoldsV1,cargoPriorListingV1,cargoStatTextV1,observeCargoPhysicalV1,type CargoPriorListingV1,type CargoPhysicalObservationsV1,type CargoPhysicalOperationKindV1} from "./🛠️preparation/👁️witness/🟦️.ts";
import custodySchema from "./🛠️preparation/🧾️custody/🧬️schema/🔣️.json" with { type: "json" };
import invocationSchema from "./🧬️schema/🏃️invocation/🔣️.json" with { type: "json" };
import {cargoHeldMembersV1,cargoMembershipUnhealableV1,sayCargoMembershipFindingsV1,type CargoMembershipFindingV1, cargoAwaitedMembersV1, cargoReplicaBehindV1 } from "./🧭️membership/🟦️.ts";
import {snapshotLaneRootOfV1} from "../../🏗️build/📸️snapshot/🪞️lane-root/🟦️.ts";
import {cargoFrozenLockCommandV1} from "../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🦀️cargo-grant/🟦️.ts";
import { existsSync, lstatSync, readdirSync, readFileSync, renameSync, rmSync, writeFileSync, type Dirent } from "node:fs";
import workspaceModule from "../🟨️.cjs";
import { runToolSyncV1 } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧰️tools/🟦️.ts";
import { runtimeCommandNameV1 } from "../../../../../../📦️packages/🟦️typescript/⚙️runtime/🏷️identity/🟦️.ts";
const{workspaceTestingCollectionRoot:collectionRoot}=workspaceModule;
import { dirname, isAbsolute, join, relative, resolve, sep } from "node:path";
import { GlobV1 } from "../../../../../../📦️packages/🟦️typescript/⚙️runtime/🌐️glob/🟦️.ts";
import { runtimeParseTomlV1 } from "../../../../../../📦️packages/🟦️typescript/⚙️runtime/📄️parse/🟦️.ts";

export type CargoWorkspaceContributionV1 = Readonly<{ schemaVersion: 1; members: readonly string[]; exclude: readonly string[] }>;
export type CargoWorkspaceScope = Readonly<{ directory: string; manifest: string; lock: string; contribution: CargoWorkspaceContributionV1; memberManifests: readonly string[] }>;
export type CargoWorkspacePackage = Readonly<{ directory: string; manifest: string; name: string; workspace: string }>;
const slash = (value: string): string => value.replaceAll("\\", "/");
const pathPattern = (value: unknown): value is string => typeof value === "string" && value.length > 0 && !isAbsolute(value) && !/^[A-Za-z]:\//u.test(value) && !value.includes("\\") && !value.split("/").includes("..");
const object = (value: unknown): Record<string, any> => { if (!value || typeof value !== "object" || Array.isArray(value)) throw new Error("Cargo workspace requires an object"); return value as Record<string, any>; };

/** 🧬️ Admits the language-neutral physical membership contract without optional owner identities. */
export function parseCargoWorkspaceContribution(value: unknown): CargoWorkspaceContributionV1 {
  const row = object(value);
  if (Object.keys(row).some(k => !["schemaVersion", "members", "exclude"].includes(k)) || row.schemaVersion !== 1 || !Array.isArray(row.members) || !row.members.length || !Array.isArray(row.exclude)) throw new Error("Invalid Cargo workspace contribution");
  for (const field of ["members", "exclude"] as const) {
    const first = new Map<string, number>();
    for (const [index, pattern] of row[field].entries()) {
      if (!pathPattern(pattern)) throw new Error(`Invalid Cargo workspace ${field}[${index}] path pattern`);
      const previous = first.get(pattern);
      if (previous !== undefined) throw new Error(`Duplicate Cargo workspace ${field}[${index}]: ${pattern} (first at index ${previous})`);
      first.set(pattern, index);
    }
  }
  return { schemaVersion: 1, members: [...row.members], exclude: [...row.exclude] };
}

type CargoPhysicalOperationV1=Readonly<{operation:"program";path:string;root:string}>|Readonly<{operation:"current";path:string;root:string;observation:CargoPreparationObservationV1;optional?:true}>|Readonly<{operation:"state";path:string;root:string}>|Readonly<{operation:"presence";path:string;root:string}>|Readonly<{operation:"list";path:string;root:string}>|Readonly<{operation:"text";path:string;root:string}>|Readonly<{operation:"recipe";path:string;root:string;args:string[];cwd:string;sourceSha256:string;environment:Record<string,string|undefined>}>|Readonly<{operation:"settle";path:string;root:string;attempt:(attempt:number)=>CargoPhysicalPlanV1<unknown>}>;
type CargoPhysicalPlanV1<T>=Generator<CargoPhysicalOperationV1,T,any>;
/** 🛡️ Rechecks current directory custody immediately before one physical operation: the directory itself every time, its ancestors once per `verified` pass instead of once per operation, which keeps a walk of N directories at O(N) instead of O(N·depth) metadata calls. */
function directory(root:string,path:string,verified?:Set<string>,fresh=true):void {
 const full=resolve(root,path),local=slash(relative(root,full));if(local.startsWith("../")||isAbsolute(local))throw Error(`Cargo workspace path escapes repository: ${path} (selected root: ${root})`);
 const parts=local.split("/").filter(Boolean);let current=resolve(root);for(let index=-1;index<parts.length;index++){if(index>=0)current=join(current,parts[index]!);if((index<parts.length-1||!fresh)&&verified?.has(current))continue;const info=lstatSync(current);if(info.isSymbolicLink())throw Error(`Cargo workspace path contains a symlink: ${path}`);if(!info.isDirectory())throw Error(`Cargo workspace path is not a directory: ${path}`);verified?.add(current);}
}
/** 🧾️ Guards actual recipe source and working directory immediately before child acquisition. */
function recipeCurrent(step:Extract<CargoPhysicalOperationV1,{operation:"recipe"}>):void {directory(step.root,step.cwd);if(createHash("sha256").update(readFileSync(physical(step.root,step.path))).digest("hex")!==step.sourceSha256)throw Error("Cargo recipe source changed before acquisition");}
const operate=(step:CargoPhysicalOperationV1,verified?:Set<string>,observations?:CargoPhysicalObservationsV1):any=>{
 if(step.operation==="program"||step.operation==="current")throw Error("Controlled asynchronous Cargo custody required");
 if(step.operation==="settle")return drain(step.attempt(1));
 if(step.operation==="recipe"){recipeCurrent(step);const result=runToolSyncV1(runtimeCommandNameV1(),[step.path,...step.args],{cwd:step.cwd,env:step.environment,stdio:["ignore","pipe","inherit"],timeout:30_000});if(result.stdout.byteLength)process.stderr.write(result.stdout);if(result.status!==0)throw Error(`Cargo owner preparation failed: ${step.path} (${result.status})`);return;}
 if(step.operation==="list"){const replayed=observations&&replayListing(step,cargoPriorListingV1(observations,step.path),verified);if(replayed)return replayed;directory(step.root,step.path,verified);return readdirSync(step.path,{withFileTypes:true});}
 if(step.operation==="presence"){try{directory(step.root,step.path===resolve(step.root)?step.root:dirname(step.path),verified);const info=lstatSync(step.path);if(info.isSymbolicLink())throw Error(`Cargo workspace path contains a symlink: ${step.path}`);return true;}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return false;throw error;}}
 directory(step.root,step.path===resolve(step.root)?step.root:dirname(step.path),verified);
 if(step.operation==="state")return lstatSync(step.path);
 const file=resolve(step.root,step.path),info=lstatSync(file);if(info.isSymbolicLink())throw Error(`Cargo workspace path contains a symlink: ${step.path}`);if(!info.isFile())throw Error(`Cargo manifest is not a regular file: ${step.path}`);return readFileSync(file,"utf8");
};
/** 🧠️ Parses one manifest text once while the same text is read again by the discovery, duplicate, member and publication passes of one run; the key is the exact text, so a changed manifest is always parsed anew. */
const parsedTexts=new Map<string,unknown>();
function parsedTomlV1(source:string):unknown{const held=parsedTexts.get(source);if(held!==undefined)return held;const value=runtimeParseTomlV1(source);if(parsedTexts.size>=16)parsedTexts.delete(parsedTexts.keys().next().value!);parsedTexts.set(source,value);return value;}
/** 🏃️ Drains the same physical operation plan for synchronous repository consumers. */
/** ♻️ Answers a listing from a prior settled pass when the directory still has exactly its recorded stat, still under verified non-symlink ancestors; the manifest entry is re-examined because the recorded names do not say file from directory. */
function replayListing(step:Extract<CargoPhysicalOperationV1,{operation:"list"}>,prior:CargoPriorListingV1|undefined,verified?:Set<string>):Dirent[]|undefined {
 if(!prior)return;
 try{
  const full=resolve(step.root,step.path),local=slash(relative(step.root,full));if(local.startsWith("../")||isAbsolute(local))return;
  const info=lstatSync(full,{bigint:true});if(!info.isDirectory()||info.isSymbolicLink()||cargoStatTextV1(info)!==prior.stat)return;
  if(local)directory(step.root,dirname(full),verified,false);
  verified?.add(full);
  return prior.entries.map(name=>{const file=name==="Cargo.toml"&&lstatSync(join(full,name)).isFile();return{name,isFile:()=>file,isDirectory:()=>!file,isSymbolicLink:()=>false} as unknown as Dirent;});
 }catch{return;}
}
function drain<T>(plan:CargoPhysicalPlanV1<T>,observations?:CargoPhysicalObservationsV1):T {
 const verified=new Set<string>();let step=plan.next();try{while(!step.done){const operation=step.value;step=plan.next(observations&&operation.operation!=="recipe"&&operation.operation!=="settle"?observeCargoPhysicalV1(observations,operation.operation as CargoPhysicalOperationKindV1,operation.path,()=>operate(operation,verified,observations)):operate(operation,verified,observations));}return step.value;}finally{plan.return(undefined as T);}
}
/** 🛑️ Preserves original cancellation across every reported physical operation. */
async function controlled<T>(plan:CargoPhysicalPlanV1<T>,control:CargoWorkspaceControlV1,observations?:CargoPhysicalObservationsV1,beforeRecipe?:()=>void,offset:number=0,bridge?:RetainedCargoPreparationBridgeV1):Promise<T> {
 control.signal.throwIfAborted();const verified=new Set<string>();let count=offset,step=plan.next();
 try{while(!step.done){control.signal.throwIfAborted();const operation=step.value;let value:any;if(operation.operation==="program"||operation.operation==="current"){if(!("leaseControl"in control))throw Error("Actual Cargo preparation phase required");const preparation=control as CargoPreparationControlV1;if(operation.operation==="program"){value=await cargoPreparationProgramSourcesV1(operation.root,operation.path,preparation,bridge);if(bridge)await assertRetainedCargoPreparationProgramV1(bridge,operation.root,operation.path,preparation,value);}else try{value=await assertCargoPreparationObservationCurrentV1(operation.observation,preparation,bridge);}catch(error){control.signal.throwIfAborted();if(operation.optional!==true||STALE_IMPLEMENTATION_CODES_V1.has((error as {code?:string})?.code??"")||concurrentEditOfV1(error))throw error;value=false;}}else if(operation.operation==="settle"){const base=count;value=await retryOnConcurrentEditV1("build",attempt=>controlled(operation.attempt(attempt),control,observations,beforeRecipe,base,bridge).catch(error=>{const edit=concurrentEditOfV1(error);if(edit)console.error(`[cargo-preparation] ${edit.path} changed (${edit.reason}) while ${operation.path} was prepared: preparing it again`);throw error;}),{signal:control.signal,converge:true,onRetry:event=>{console.error(`[cargo-preparation] ${event.text}`);}});}else if(operation.operation==="recipe"){beforeRecipe?.();if(!("childBudget" in control)||typeof control.childBudget!=="function"||!("childOptions" in control)||typeof control.childOptions!=="function")throw Error("Original Cargo preparation child control required");await control.advance({operation:operation.operation,path:operation.path,completedOperations:count+1});control.signal.throwIfAborted();const budget=control.childBudget(30_000),bounded=control.childOptions(operation.environment),options=bridge?{...bounded,env:retainedCargoPreparationEnvironmentV1(bridge,control as CargoPreparationControlV1,{...bounded.env,SEMIO_WORKSPACE_ROOT:operation.root,SEMIO_CARGO_PREPARATION_ACTIVE:operation.environment.SEMIO_CARGO_PREPARATION_ACTIVE,SEMIO_CARGO_PREPARATION_OBSERVATION:operation.environment.SEMIO_CARGO_PREPARATION_OBSERVATION})}:bounded;if(!Number.isFinite(budget)||budget<=0||options.signal!==control.signal||!options.output||typeof options.onProgress!=="function")throw Error("Original Cargo preparation child options required");recipeCurrent(operation);try{await runOwnedCommand(process.execPath,[operation.path,...operation.args],operation.cwd,"cargo:owner-preparation",budget,{...options,stdout:"stderr"});}catch(error){control.signal.throwIfAborted();throw error;}}else value=observations?observeCargoPhysicalV1(observations,operation.operation as CargoPhysicalOperationKindV1,operation.path,()=>operate(operation,verified,observations)):operate(operation,verified,observations);control.signal.throwIfAborted();await control.advance({operation:operation.operation==="program"||operation.operation==="current"||operation.operation==="settle"?"recipe":operation.operation,path:operation.path,completedOperations:++count});control.signal.throwIfAborted();step=plan.next(value);}return step.value;}finally{plan.return(undefined as T);}
}
/** 📁️ Refuses escaped or symlink-backed manifest ancestry before reading owner authority. */
function* physicalPlan(root:string,path:string):CargoPhysicalPlanV1<string> {
 const full=resolve(root,path),rel=slash(relative(root,full));if(rel.startsWith("../")||isAbsolute(rel))throw Error(`Cargo workspace path escapes repository: ${path} (selected root: ${root})`);
 let current=resolve(root),info:any;
 for(const part of rel.split("/").filter(Boolean)){current=join(current,part);info=yield {operation:"state",path:current,root};if(info.isSymbolicLink())throw Error(`Cargo workspace path contains a symlink: ${path}`);}
 if(!info || !info.isFile())throw Error(`Cargo manifest is not a regular file: ${path}`);return full;
}
const physical=(root:string,path:string):string=>drain(physicalPlan(root,path));
function* readPlan(root:string,path:string):CargoPhysicalPlanV1<Record<string,any>> {
 const full=yield* physicalPlan(root,path);return object(parsedTomlV1(yield {operation:"text",path:full,root}));
}
const read=(root:string,path:string):Record<string,any>=>drain(readPlan(root,path));
const scope = (directory: string, workspace: Record<string, any>): CargoWorkspaceScope => {
  const admission = workspace.metadata?.semio?.repository;
  if (admission !== undefined && (Object.keys(object(admission)).some(k => !["schema-version", "owner-manifests", "member-manifests", "exclude-patterns"].includes(k)) || admission["schema-version"] !== 1)) throw new Error(`Unknown repository workspace admission at ${directory}`);
  const memberManifests = admission?.["member-manifests"];
  if (!Array.isArray(memberManifests) || !memberManifests.length || memberManifests.some(p => !pathPattern(p) || !p.endsWith("Cargo.toml")) || new Set(memberManifests).size !== memberManifests.length) throw new Error(`Invalid native member manifest authority: ${directory}`);
  const prefix = directory === "." ? "" : `${directory}/`;
  return { directory, manifest: `${prefix}Cargo.toml`, lock: `${prefix}Cargo.lock`, memberManifests, contribution: parseCargoWorkspaceContribution({ schemaVersion: 1, members: workspace.members, exclude: admission["exclude-patterns"] }) };
};

/** 🗂️ Discovers only present, explicitly authored repository workspaces through physical Cargo documents. */
export function discoverCargoWorkspaces(root:string):readonly CargoWorkspaceScope[] {return drain(discoverPlan(root));}
/** 🏛️ Discovers current production owner authority through the original controlled physical plan. */
export function discoverCargoWorkspacesControlledV1(root:string,control:CargoWorkspaceControlV1):Promise<readonly CargoWorkspaceScope[]> {return controlled(discoverPlan(root),control);}
function* discoverPlan(root:string):CargoPhysicalPlanV1<readonly CargoWorkspaceScope[]> {
  const rootDocument = yield* readPlan(root, "Cargo.toml");
  const patterns = rootDocument.workspace?.metadata?.semio?.repository?.["owner-manifests"] ?? [];
  if (!Array.isArray(patterns) || patterns.some(p => !pathPattern(p) || !p.endsWith("Cargo.toml")) || new Set(patterns).size !== patterns.length) throw new Error("Invalid repository workspace owner patterns");
  const files = ["Cargo.toml"], matchers=patterns.map(pattern=>new GlobV1(pattern)), opaque=new Set(["node_modules","target","dist","build","🤖️generated","🗑️generated","coverage","temp","compose"]);
  const prefixes=patterns.map(pattern=>pattern.split(/[*?\[{]/u)[0]!.replace(/\/$/u,""));
  const walk=function*(directory:string):CargoPhysicalPlanV1<void>{
    if(collectionRoot(root,join(root,directory)))return;
    if(directory && !prefixes.some(prefix=>!prefix || directory===prefix || directory.startsWith(prefix+"/") || prefix.startsWith(directory+"/")))return;
    const depth=directory?directory.split("/").length:0;
    if(!patterns.some(pattern=>pattern.split("/").includes("**") || depth<pattern.split("/").length))return;
    for(const entry of (yield {operation:"list",path:join(root,directory),root})){
      if(entry.name.startsWith(".") || opaque.has(entry.name) || entry.isSymbolicLink())continue;
      const path=directory?directory+"/"+entry.name:entry.name;
      if(entry.isDirectory())yield* walk(path);
      else if(entry.isFile() && entry.name==="Cargo.toml" && matchers.some(pattern=>pattern.match(path)))files.push(path);
    }
  };
  yield* walk("");
  const found: CargoWorkspaceScope[] = [];
  for (const path of files.sort()) {
    if (path.split("/").some(p => p.startsWith(".") || ["node_modules", "target", "dist", "build", "🤖️generated", "coverage", "temp", "compose"].includes(p))) continue;
    const document = path === "Cargo.toml" ? rootDocument : yield* readPlan(root, path);
    if (path === "Cargo.toml" || document.workspace?.metadata?.semio?.repository !== undefined) found.push(scope(slash(dirname(path)), object(document.workspace)));
  }
  if (!found.some(row => row.directory === ".")) throw new Error("Root Cargo workspace lacks authored repository admission");
  return found.sort((a, b) => a.manifest.localeCompare(b.manifest));
}

/** 🦀️ Expands each admitted Cargo-native pattern against current physical manifests and rejects absent exact owners. */
export function cargoWorkspaceMembers(root:string,owner:CargoWorkspaceScope,observations?:CargoPhysicalObservationsV1,within?:string):readonly CargoWorkspacePackage[] {return drain(membersPlan(root,owner,within),observations);}
/** 🏭️ Reads current production member authority through one cancellable physical plan. */
export function cargoWorkspaceMembersControlledV1(root:string,owner:CargoWorkspaceScope,control:CargoWorkspaceControlV1):Promise<readonly CargoWorkspacePackage[]> {return controlled(membersPlan(root,owner),control);}
/** 📏️ Binds one owner's admitted member patterns once, for the whole-owner walk and the single-manifest check alike. */
function memberRules(root:string,owner:CargoWorkspaceScope){
  const cwd=resolve(root,owner.directory),patterns=owner.memberManifests.map(pattern=>new GlobV1(pattern)),leaves=owner.memberManifests.map(pattern=>new GlobV1(pattern.slice(0,-"/Cargo.toml".length)));
  const prefixes=owner.memberManifests.map(pattern=>pattern.split(/[*?\[{]/u)[0]!.replace(/\/$/u,"")),excluded=owner.contribution.exclude.map(pattern=>new GlobV1(pattern)),excludedRoots=owner.contribution.exclude.map(pattern=>pattern.endsWith("/**")?new GlobV1(pattern.slice(0,-3)):undefined);
  const opaque=new Set(["node_modules","target","dist","build","🤖️generated","coverage","🗑️generated"]);
  return Object.freeze({cwd,
   matches:(local:string)=>patterns.some(pattern=>pattern.match(local)),
   leaf:(directory:string)=>leaves.some(pattern=>pattern.match(directory)),
   reaches:(directory:string)=>!collectionRoot(root,join(cwd,directory))&&(!directory||prefixes.some(prefix=>!prefix||directory.startsWith(prefix+"/")||prefix===directory||prefix.startsWith(directory+"/"))),
   hidden:(local:string)=>{const name=local.slice(local.lastIndexOf("/")+1);return name.startsWith(".")||opaque.has(name)||excluded.some((pattern,index)=>pattern.match(local)||pattern.match(`${local}/`)||excludedRoots[index]?.match(local));},
   fileExcluded:(local:string)=>excluded.some(pattern=>pattern.match(slash(dirname(local)))),
   rootAdmitted:patterns.some(pattern=>pattern.match("Cargo.toml"))&&!excluded.some(pattern=>pattern.match(".")||pattern.match("./")||pattern.match("Cargo.toml"))});
}
type CargoMemberRulesV1=ReturnType<typeof memberRules>;
function* membersPlan(root:string,owner:CargoWorkspaceScope,within?:string,sink?:CargoMembershipFindingV1[],identities?:Map<string,string>):CargoPhysicalPlanV1<readonly CargoWorkspacePackage[]> {
  const documents = new Map<string, Record<string, any>>(), scopes = new Map<string, CargoWorkspaceScope>();
  const readDocument=function*(path:string):CargoPhysicalPlanV1<Record<string,any>>{const current=documents.get(path);if(current)return current;const before=identities?membershipManifestStampV1(root,path):undefined;const document=yield* readPlan(root,path);if(identities){const prior=identities.get(path)??before!;assertMembershipManifestsCurrentV1(root,new Map([[path,prior]]));identities.set(path,prior);}documents.set(path,document);return document;};
  const rules=memberRules(root,owner),cwd=rules.cwd,paths=new Set<string>(),target=within===undefined?undefined:slash(relative(cwd,resolve(root,within))).replace(/^\.$/u,"")||undefined;
  const walk=function*(directory:string):CargoPhysicalPlanV1<void>{
    if(!rules.reaches(directory))return;
    if(target!==undefined&&directory&&target!==directory&&!target.startsWith(directory+"/")&&!directory.startsWith(target+"/"))return;
    if (directory && rules.leaf(directory)) {
      const manifest = join(cwd, directory, "Cargo.toml");
      if((yield {operation:"presence",path:manifest,root}) && (yield* readDocument(slash(relative(root,manifest)))).package!==undefined){yield* physicalPlan(root,slash(relative(root,manifest)));paths.add(slash(relative(root,manifest)));return;}
    }
    for(const entry of (yield {operation:"list",path:join(cwd,directory),root})){
      const name=entry.name;
      if(!entry.isDirectory() && (!entry.isFile() || name!=="Cargo.toml"))continue;
      const local=directory?`${directory}/${name}`:name;
      if(rules.hidden(local))continue;
      if(entry.isDirectory())yield* walk(local);
      else if(local!=="Cargo.toml" && rules.matches(local) && !rules.fileExcluded(local))paths.add(slash(relative(root,join(cwd,local))));
    }
  };
  if (rules.rootAdmitted) {
    const manifest = slash(relative(root, join(cwd, "Cargo.toml")));
    if((yield* readDocument(manifest)).package!==undefined)paths.add(manifest);
  }
  yield* walk("");
  const owned:string[]=[];
  for(const manifest of paths){
    const named=(yield* readDocument(manifest)).package;
    if(named===undefined||named.workspace!==undefined&&!(yield {operation:"presence",path:resolve(root,dirname(manifest),named.workspace,"Cargo.toml"),root}))continue;
    if((yield* selectPlan(root,manifest,readDocument,scopes)).directory===owner.directory)owned.push(manifest);
  }
  if(!owned.length&&within===undefined&&!sink)throw Error(`Cargo workspace has no current source-bound members: ${owner.manifest}`);
  const listed=new Set(owner.contribution.members),patterns=owner.contribution.members.filter(entry=>/[*?[{]/u.test(entry)).map(entry=>new GlobV1(entry));
  const held=cargoHeldMembersV1(root,owned.filter(manifest=>{const member=slash(relative(cwd,resolve(root,dirname(manifest))))||".";return !listed.has(member)&&!patterns.some(pattern=>pattern.match(member));}));
  const names=new Map<string,string>(),result:CargoWorkspacePackage[]=[];
  for(const manifest of owned.filter(manifest=>!held.has(manifest)).sort()){
   const document=yield* readDocument(manifest),name=document.package?.name;
   if(typeof name!=="string" || !name){if(sink){sink.push({kind:"nameless",workspace:owner.directory,manifest});continue;}throw refuseWorkspacesV1("failed","cargo.member-name-missing",{manifest});}
   const first=names.get(name);if(first!==undefined){if(sink){const held=sink.findIndex(row=>row.kind==="duplicate-name"&&row.workspace===owner.directory&&row.name===name);sink.splice(held<0?sink.length:held,held<0?0:1,{kind:"duplicate-name",workspace:owner.directory,name,manifests:[...(held<0?[first]:(sink[held] as Extract<CargoMembershipFindingV1,{kind:"duplicate-name"}>).manifests),manifest]});continue;}throw refuseWorkspacesV1("failed","cargo.member-name-duplicate",{name,manifest,first});}
   names.set(name,manifest);result.push({directory:slash(dirname(manifest)),manifest,name,workspace:owner.directory});
  }
  return result;
}
/** 🔭️ Holds when the whole-owner walk of `membersPlan` would admit exactly this manifest, asking only its own ancestry instead of listing the owner. */
function* memberPlan(root:string,rules:CargoMemberRulesV1,manifest:string,readDocument:(path:string)=>CargoPhysicalPlanV1<Record<string,any>>):CargoPhysicalPlanV1<boolean> {
  const local=slash(relative(rules.cwd,resolve(root,manifest)));
  if(local==="Cargo.toml")return rules.rootAdmitted;
  if(local.startsWith("../")||isAbsolute(local)||!local.endsWith("/Cargo.toml")||!rules.reaches(""))return false;
  const parts=local.split("/").slice(0,-1);
  for(let index=1;index<=parts.length;index++){
    const directory=parts.slice(0,index).join("/");
    if(rules.hidden(directory)||!(yield {operation:"state",path:join(rules.cwd,directory),root}).isDirectory()||!rules.reaches(directory))return false;
    if(rules.leaf(directory)&&(yield {operation:"presence",path:join(rules.cwd,directory,"Cargo.toml"),root})&&(yield* readDocument(slash(relative(root,join(rules.cwd,directory,"Cargo.toml"))))).package!==undefined)return index===parts.length;
  }
  return !rules.hidden(local)&&rules.matches(local)&&!rules.fileExcluded(local)&&(yield {operation:"state",path:resolve(root,manifest),root}).isFile();
}
function* declaredPlan(root:string,manifest:string,names:readonly string[]):CargoPhysicalPlanV1<readonly CargoWorkspacePackage[]|undefined> {
  const documents=new Map<string,Record<string,any>>(),scopes=new Map<string,CargoWorkspaceScope>();
  const readDocument=function*(path:string):CargoPhysicalPlanV1<Record<string,any>>{const current=documents.get(path);if(current)return current;const document=yield* readPlan(root,path);documents.set(path,document);return document;};
  const owner=yield* selectPlan(root,manifest,readDocument,scopes),rules=memberRules(root,owner),workspace=(yield* readDocument(owner.manifest)).workspace,members=workspace?.members;
  if(!Array.isArray(members))return undefined;
  const declared=[...members,...Object.values(workspace.dependencies??{}).flatMap(row=>row&&typeof row==="object"&&typeof (row as Record<string,unknown>).path==="string"?[(row as Record<string,string>).path]:[])];
  const near=slash(dirname(resolve(root,manifest))).split("/"),shared=(path:string):number=>{const parts=path.split("/");let count=0;while(count<parts.length&&parts[count]===near[count])count++;return count;};
  const candidates=[...new Set(declared.filter((member):member is string=>pathPattern(member)&&!/[*?[\]{}!]/u.test(member)).map(member=>slash(join(rules.cwd,member))))].sort((a,b)=>shared(b)-shared(a)||(a<b?-1:a>b?1:0));
  const wanted=new Set(names),found=new Map<string,CargoWorkspacePackage>();
  for(const directory of candidates){
    if(found.size===wanted.size)break;
    const path=slash(relative(root,join(directory,"Cargo.toml")));
    if(!(yield {operation:"presence",path:join(directory,"Cargo.toml"),root}))continue;
    let name:unknown;try{name=(yield* readDocument(path)).package?.name;}catch{continue;}
    if(typeof name!=="string"||!wanted.has(name))continue;
    if(found.has(name)||!(yield* memberPlan(root,rules,path,readDocument))||(yield* selectPlan(root,path,readDocument,scopes)).directory!==owner.directory)return undefined;
    found.set(name,{directory:slash(dirname(path)),manifest:path,name,workspace:owner.directory});
  }
  return found.size===wanted.size?names.map(name=>found.get(name)!):undefined;
}
const discoveredOwnerOpaqueV1=new Set(["node_modules","target","dist","build","🤖️generated","🗑️generated","coverage","temp","compose"]);
function* dependencyPlan(root:string,names:readonly string[]):CargoPhysicalPlanV1<readonly CargoWorkspacePackage[]|undefined> {
  const documents=new Map<string,Record<string,any>>(),scopes=new Map<string,CargoWorkspaceScope>();
  const readDocument=function*(path:string):CargoPhysicalPlanV1<Record<string,any>>{const current=documents.get(path);if(current)return current;const document=yield* readPlan(root,path);documents.set(path,document);return document;};
  const workspace=(yield* readDocument("Cargo.toml")).workspace,patterns=workspace?.metadata?.semio?.repository?.["owner-manifests"],dependencies=workspace?.dependencies;
  if(!dependencies||typeof dependencies!=="object"||!Array.isArray(patterns)||patterns.some(pattern=>!pathPattern(pattern)||!pattern.endsWith("Cargo.toml")))return undefined;
  const matchers=patterns.map(pattern=>new GlobV1(pattern)),result:CargoWorkspacePackage[]=[];
  for(const name of names){
    const row=dependencies[name];if(!row||typeof row!=="object"||!pathPattern(row.path))return undefined;
    const manifest=slash(join(row.path,"Cargo.toml"));if(!(yield {operation:"presence",path:join(root,manifest),root})||(yield* readDocument(manifest)).package?.name!==name)return undefined;
    const owner=yield* selectPlan(root,manifest,readDocument,scopes),ownerDirectories=owner.manifest.split("/").slice(0,-1);
    if(owner.manifest!=="Cargo.toml"&&(!matchers.some(matcher=>matcher.match(owner.manifest))||ownerDirectories.some((part,index)=>part.startsWith(".")||discoveredOwnerOpaqueV1.has(part)||collectionRoot(root,join(root,...ownerDirectories.slice(0,index+1))))))return undefined;
    if((yield* readDocument(owner.manifest)).workspace?.metadata?.semio?.repository===undefined||!(yield* memberPlan(root,memberRules(root,owner),manifest,readDocument)))return undefined;
    result.push({directory:slash(dirname(manifest)),manifest,name,workspace:owner.directory});
  }
  return result;
}
/** 🔗️ Selects named packages through the root workspace's path dependency of that name, owned by the discovered workspace the package itself declares and admitted exactly as that owner's whole walk admits it, without listing a directory; undefined when any name is not so declared.
 * @see https://doc.rust-lang.org/cargo/reference/specifying-dependencies.html#specifying-path-dependencies */
export function cargoDependencyPackageSelectionsV1(root:string,names:readonly string[],observations?:CargoPhysicalObservationsV1):readonly CargoWorkspacePackage[]|undefined {
  if(!names.length)return [];try{return drain(dependencyPlan(root,names),observations);}catch{return undefined;}
}
/** 🪧️ Selects named packages among the literal members and literal workspace path dependencies (Cargo makes those members too) Cargo reads from the workspace owning `manifest`, nearest first, each admitted exactly as the whole-owner walk would admit it, without listing a directory; undefined when that workspace does not declare them all as current members or a physical answer is not plain.
 * @see https://doc.rust-lang.org/cargo/reference/workspaces.html#the-members-and-exclude-fields */
export function cargoDeclaredPackageSelectionsV1(root:string,manifest:string,names:readonly string[],observations?:CargoPhysicalObservationsV1):readonly CargoWorkspacePackage[]|undefined {
  if(!names.length)return [];try{return drain(declaredPlan(root,manifest,names),observations);}catch{return undefined;}
}
/** 🛰️ Binds named packages through the workspace owning `manifest` and inventories the whole repository only when that workspace does not declare them all; a duplicate name outside that workspace is left to the repository inventory's own consumers. */
export function cargoPackageSelectionsNearV1(root:string,manifest:string,names:readonly string[]):readonly CargoWorkspacePackage[] {
  return cargoDeclaredPackageSelectionsV1(root,manifest,names)??cargoDependencyPackageSelectionsV1(root,names)??cargoRepositoryPackageSelections(root,names);
}

/** 🧭️ Selects the actual nearest Cargo workspace for a physical package, including isolated native test workspaces. */
export function cargoWorkspaceForManifest(root: string, manifest: string, observations?: CargoPhysicalObservationsV1): CargoWorkspaceScope {
  return observations ? drain(selectPlan(root, manifest, path => readPlan(root, path), new Map()), observations) : selectCargoWorkspace(root, manifest, path => read(root, path), new Map());
}

/** 🎛️ Selects the nearest Cargo workspace through one physical plan that stays cancellable under the caller control. */
export function cargoWorkspaceForManifestControlledV1(root: string, manifest: string, control: CargoWorkspaceControlV1): Promise<CargoWorkspaceScope> {
  return controlled(selectPlan(root, manifest, path => readPlan(root, path), new Map()), control);
}

/** 🏎️ Binds native profiles to their selected workspace or the repository-wide configuration. */
export function cargoNextestConfiguration(root:string,directory:string):string {
 const repository=resolve(root),owner=resolve(repository,directory);
 const local=slash(relative(repository,owner));
 if(local.startsWith("../")||isAbsolute(local))throw Error(`Cargo test configuration escapes repository: ${directory}`);
 const localPath=join(owner,".config/nextest.toml"),path=existsSync(localPath)?localPath:join(repository,".config/nextest.toml");
 if(!existsSync(path))throw Error(`Selected Cargo test configuration is missing: ${directory}`);
 return physical(repository,relative(repository,path));
}

/** 🗺️ The workspace a manifest belongs to, by the same selection as {@link cargoWorkspaceForManifest} and with every text from `read` (a repository-relative `/` path, `undefined` when there is no such file) instead of the disk, so a change that is not on disk yet can be judged. Throws where the disk form throws, except on symbolic links, which a reader has none of.
 * @see ./🧭️membership/🧪️tests/👯️two-owners.json */
export function cargoWorkspaceForManifestReadingV1(manifest:string,read:(path:string)=>string|undefined):CargoWorkspaceScope {
 const root=resolve("/","semio-cargo-reader"),plan=selectPlan(root,manifest,function*(path){return yield* readPlan(root,path);},new Map()),local=(path:string):string=>slash(relative(root,path));
 let step=plan.next();
 while(!step.done){
  const{operation,path}=step.value,text=read(local(path));
  step=plan.next(operation==="text"?text:operation==="presence"?text!==undefined:{isSymbolicLink:()=>false,isFile:()=>text!==undefined});
 }
 return step.value;
}
/** 📇️ Reuses parsed authority only within the caller's current physical membership scan. */
function selectCargoWorkspace(root:string,manifest:string,readDocument:(path:string)=>Record<string,any>,scopes:Map<string,CargoWorkspaceScope>):CargoWorkspaceScope {
 return drain(selectPlan(root,manifest,function*(path){return readDocument(path);},scopes));
}
function* selectPlan(root:string,manifest:string,readDocument:(path:string)=>CargoPhysicalPlanV1<Record<string,any>>,scopes:Map<string,CargoWorkspaceScope>):CargoPhysicalPlanV1<CargoWorkspaceScope> {
  const full=yield* physicalPlan(root,manifest),packageRow=(yield* readDocument(manifest)).package;
  let directory = packageRow?.workspace ? resolve(dirname(full), packageRow.workspace) : dirname(full);
  while (true) {
    const path = join(directory, "Cargo.toml"), relativePath = slash(relative(root, path));
    if (relativePath.startsWith("../") || isAbsolute(relativePath)) throw new Error(`Cargo workspace escapes repository: ${manifest}`);
    if(yield {operation:"presence",path,root}){
      const admitted = scopes.get(relativePath);
      if (admitted) return admitted;
      const workspace=(yield* readDocument(relativePath)).workspace;
      if (workspace) {
        const relativeDirectory = slash(relative(root, directory)) || ".", prefix = relativeDirectory === "." ? "" : `${relativeDirectory}/`;
        const selected = workspace.metadata?.semio?.repository !== undefined ? scope(relativeDirectory, object(workspace)) : { directory: relativeDirectory, manifest: `${prefix}Cargo.toml`, lock: `${prefix}Cargo.lock`, memberManifests: (workspace.members ?? ["."]).map((path: string) => `${path}/Cargo.toml`), contribution: parseCargoWorkspaceContribution({ schemaVersion: 1, members: workspace.members ?? ["."], exclude: workspace.exclude ?? [] }) };
        scopes.set(relativePath, selected);
        return selected;
      }
    }
    if (directory === resolve(root)) throw new Error(`Cargo package has no workspace: ${manifest}`);
    directory = dirname(directory);
  }
}

/** ↩️ Inventories all current repository member identities without returning stale removed owners. */
export function cargoRepositoryPackages(root: string): readonly CargoWorkspacePackage[] {
  const packages = discoverCargoWorkspaces(root).flatMap(owner => cargoWorkspaceMembers(root, owner));
  const names = new Set<string>();
  for (const row of packages) { if (names.has(row.name)) throw new Error(`Duplicate repository Cargo package: ${row.name}`); names.add(row.name); }
  return packages;
}

/** 📦️ Binds one current repository inventory to an ordered group of named packages. */
export function cargoRepositoryPackageSelections(root: string, names: readonly string[]): readonly CargoWorkspacePackage[] {
  if (!names.length) return [];
  const packages = new Map(cargoRepositoryPackages(root).map(row => [row.name, row]));
  return names.map(name => { const row = packages.get(name); if (!row) throw new Error(`Unknown current repository Cargo package: ${name}`); return row; });
}

/** 🎯️ Binds a named current repository package to its physical manifest and selected native workspace. */
export function cargoRepositoryPackage(root: string, name: string): CargoWorkspacePackage {
  const row = cargoRepositoryPackages(root).find(row => row.name === name);
  if (!row) throw new Error(`Unknown current repository Cargo package: ${name}`);
  return row;
}

/** 📐️ Checks declared native member patterns independently of physical package discovery. */
export function cargoWorkspaceDeclaresMemberV1(source: string, directory: string): boolean {
  const workspace = object(object(parsedTomlV1(source)).workspace);
  const contribution = parseCargoWorkspaceContribution({ schemaVersion: 1, members: workspace.members, exclude: workspace.exclude ?? [] });
  return contribution.members.some(pattern => new GlobV1(pattern).match(directory)) && !contribution.exclude.some(pattern => new GlobV1(pattern).match(directory));
}

/** ☑️ Binds package selectors to one current physical workspace and preserves explicit Cargo manifest control. */
export function selectedCargoArguments(root: string, args: readonly string[]): string[] {
  if (args.some(arg => arg === "--manifest-path" || arg.startsWith("--manifest-path="))) return [...args];
  const names: string[] = [];
  for (let index = 1; index < args.length; index++) {
    const arg = args[index]!;
    if (arg === "--") break;
    if (arg === "-p" || arg === "--package") { const value = args[++index]; if (!value) throw new Error("Cargo package selector requires a current name"); names.push(value); }
    else if (arg.startsWith("--package=")) names.push(arg.slice(10));
  }
  if (!names.length) return [...args];
  const packages = cargoRepositoryPackages(root), rows = names.map(name => { const row = packages.find(row => row.name === name); if (!row) throw new Error(`Unknown current repository Cargo package: ${name}`); return row; });
  if (new Set(rows.map(row => row.workspace)).size !== 1) throw new Error("Cargo command selects packages from different workspaces; invoke each exact owner separately");
  return [args[0]!, "--manifest-path", join(root, rows[0]!.manifest), ...args.slice(1)];
}

/** 📣️ Publishes only the admitted current member array, preserving every other Cargo declaration. */
export function publishCargoWorkspaceMembership(root: string, owner: CargoWorkspaceScope, mode: "check" | "write"): boolean {
  return publishMembership(root, owner, mode, discoverCargoWorkspaces(root));
}

/** 👯️ Lists every repeated `members` or `exclude` entry of a manifest as `field: entry`, in first-repetition order, without admitting anything else. */
export function cargoWorkspaceDuplicateEntriesV1(manifestText: string): readonly string[] {
  const workspace = object(parsedTomlV1(manifestText)).workspace;
  return (["members", "exclude"] as const).flatMap(field => { const seen = new Set<string>(); return (Array.isArray(workspace?.[field]) ? workspace[field] as string[] : []).filter(entry => { const repeated = seen.has(entry); seen.add(entry); return repeated; }).map(entry => `${field}: ${entry}`); });
}

/** 🧽️ Drops repeated `members` and `exclude` entries keeping the first occurrence and its order, so merging two identical additions made on different machines converges on one entry. */
export function dedupeCargoWorkspaceEntriesV1(manifestText: string): string {
  let after = manifestText;
  for (const name of ["members", "exclude"] as const) {
    const heading = /^\[workspace\]\r?$/m.exec(after);
    if (!heading) return after;
    const bodyStart = heading.index + heading[0].length, next = /^\[/m.exec(after.slice(bodyStart)), section = after.slice(bodyStart, next ? bodyStart + next.index : after.length), field = new RegExp("^" + name + "\\s*=\\s*\\[", "m").exec(section);
    if (!field) continue;
    const start = bodyStart + field.index, close = after.indexOf("]", start + field[0].length), body = after.slice(start + field[0].length, close), entries = [...body.matchAll(/"((?:[^"\\]|\\.)*)"/gu)].map(entry => entry[1]!), unique = [...new Set(entries)];
    if (unique.length === entries.length) continue;
    after = after.slice(0, start) + name + " = [\n" + unique.map(entry => `    "${entry}",`).join("\n") + "\n]" + after.slice(close + 1);
  }
  return after;
}

function publishRootDuplicates(root: string, mode: "check" | "write"): void {
  const path = physical(root, "Cargo.toml"), source = readFileSync(path, "utf8"), duplicates = cargoWorkspaceDuplicateEntriesV1(source);
  if (!duplicates.length) return;
  if (mode === "check") throw new Error(`Duplicate Cargo workspace entries in Cargo.toml (run \`repo ./📜️script.ts members --write\` to drop them): ${duplicates.join(", ")}`);
  const after = dedupeCargoWorkspaceEntriesV1(source);
  if (readFileSync(path, "utf8") !== source) throw new Error("Cargo workspace changed during duplicate removal: Cargo.toml");
  runtimeParseTomlV1(after); const temporary = `${path}.${process.pid}.tmp`; writeFileSync(temporary, after); renameSync(temporary, path);
}

/** 📮️ Publishes one freshly admitted repository inventory without rediscovering every child for each owner. */
export function publishCargoWorkspaceMemberships(root: string, mode: "check" | "write"): readonly Readonly<{ owner: CargoWorkspaceScope; changed: boolean }>[] {
  publishRootDuplicates(root, mode);
  const owners = discoverCargoWorkspaces(root);
  return owners.map(owner => ({ owner, changed: publishMembership(root, owner, mode, owners, "live", true) }));
}

/** 📤️ Applies the current admitted native child boundaries to one guarded owner publication. */
/** 📢️ Publishes selected member authority while retaining unrelated authored native exclusions. */
export function publishSelectedCargoWorkspaceMembershipV1(root:string,owner:CargoWorkspaceScope,mode:"check"|"write",owners:readonly CargoWorkspaceScope[]):boolean {return publishMembership(root,owner,mode,owners,"all");}
type CargoExclusionRetentionV1=false|"all"|"live";
/** 🧷️ Keeps the authored exclusions the derivation cannot reproduce: all of them, or only those still naming a manifest (or a glob), because Cargo also excludes path dependencies that way while an exclusion of a vanished crate is noise. */
function retainedExclusions(root:string,owner:CargoWorkspaceScope,authored:readonly string[],retention:CargoExclusionRetentionV1):string[]{
  if(!retention)return [];
  if(retention==="all")return [...authored];
  const base=resolve(root,owner.directory);
  return authored.filter(entry=>/[*?[\]{}!]/u.test(entry)||existsSync(join(base,entry,"Cargo.toml"))||entry.endsWith("Cargo.toml")&&existsSync(join(base,entry)));
}
type CargoMembershipTargetV1=Readonly<{path:string;source:string;document:Record<string,any>;members:string[];exclude:string[]}>;
/** 🗂️ The nested workspaces that need an exclusion row of their own: a literal folder declared in `exclude-patterns` already covers everything beneath it, as Cargo excludes by path prefix.
 * @see https://doc.rust-lang.org/cargo/reference/workspaces.html#the-members-and-exclude-fields */
export function cargoUncoveredChildrenV1(children:readonly string[],declared:readonly string[]):readonly string[]{
  const folders=declared.filter(entry=>!/[*?[{]/u.test(entry));
  return children.filter(child=>!folders.some(folder=>child.startsWith(folder+"/")));
}
/** 🎯️ Derives the member and exclude arrays of one owner from the crate manifests on disk, the single projection every publication and verification shares. */
function membershipTarget(root: string, owner: CargoWorkspaceScope, owners: readonly CargoWorkspaceScope[], retainExclusions: CargoExclusionRetentionV1, sink?: CargoMembershipFindingV1[], identities?: Map<string,string>): CargoMembershipTargetV1 {
  const path=physical(root,owner.manifest),source=readFileSync(path,"utf8"),document=object(parsedTomlV1(source));
  const members=drain(membersPlan(root,owner,undefined,sink,identities)).map(row=>slash(relative(resolve(root,owner.directory),resolve(root,row.directory))) || ".");
  const children=owners.filter(row=>row.directory!==owner.directory && (owner.directory==="." || row.directory.startsWith(owner.directory+"/"))).map(row=>slash(relative(resolve(root,owner.directory),resolve(root,row.directory))));
  const known=new Map(owners.map(scope=>[scope.directory,scope]));
  if(owner.directory!==".")for(let directory=dirname(owner.directory);;directory=dirname(directory)){
    const manifest=directory==="."?"Cargo.toml":`${slash(directory)}/Cargo.toml`;
    if(!known.has(directory)&&existsSync(resolve(root,manifest))&&read(root,manifest).workspace!==undefined){const ancestor=cargoWorkspaceForManifest(root,manifest);known.set(ancestor.directory,ancestor);}
    if(directory===".")break;
  }
  const foreign=[...known.values()].filter(other=>other.directory!==owner.directory&&!(owner.directory==="."||other.directory.startsWith(owner.directory+"/"))&&(other.directory==="."||owner.directory.startsWith(other.directory+"/"))).flatMap(other=>drain(membersPlan(root,other,owner.directory,undefined,identities))).map(row=>slash(relative(resolve(root,owner.directory),resolve(root,row.directory)))).filter(directory=>directory!=="."&&directory!==".."&&!directory.startsWith("../")&&!children.some(child=>directory===child||directory.startsWith(child+"/")));
  const exclude=[...new Set([...owner.contribution.exclude,...cargoUncoveredChildrenV1([...retainedExclusions(root,owner,document.workspace.exclude??[],retainExclusions),...children,...foreign],owner.contribution.exclude)])].sort();
  const authored:string[]=document.workspace.members??[];
  if(cargoReplicaBehindV1(root))return {path,source,document,members:[...authored],exclude:[...(document.workspace.exclude??[])]};
  const manifestOf=(entry:string):string=>slash(relative(root,resolve(root,owner.directory,entry,"Cargo.toml"))),awaited=awaitedMembersV1(root,owner.manifest,authored);
  const listed=awaited.length?[...new Set([...members,...awaited])].sort((left,right)=>manifestOf(left)<manifestOf(right)?-1:manifestOf(left)>manifestOf(right)?1:0):members;
  return {path,source,document,members:listed,exclude};
}
/** ⏳️ The authored `members` entries of one workspace, never patterns, whose manifest is absent here and whose deletion is not known. */
function awaitedMembersV1(root:string,manifest:string,authored:readonly string[]):readonly string[]{
  const base=dirname(manifest),absent=new Map(authored.filter(entry=>!/[*?[{]/u.test(entry)).map(entry=>[slash(relative(root,resolve(root,base,entry,"Cargo.toml"))),entry] as const).filter(([path])=>!path.startsWith("../")&&!existsSync(resolve(root,path))));
  return [...cargoAwaitedMembersV1(root,manifest,[...absent.keys()])].map(path=>absent.get(path)!);
}
/** 🚏️ Stops before Cargo does, with our own line, while a member of the workspace has not arrived on this machine: Cargo would refuse the workspace, and the list must not be repaired to get going. */
export function requireCargoMembersArrivedV1(root:string,manifest:string):void{
  const awaited=awaitedMembersV1(root,manifest,read(root,manifest).workspace?.members??[]);
  if(!awaited.length)return;
  const values={manifest,path:awaited.join(", "),count:awaited.length};
  sayWorkspacesV1("cargo.member-not-arrived",values,"error");throw refuseWorkspacesV1("failed","cargo.member-not-arrived",values);
}
/** 🪪️ Binds a manifest to the file identity and metadata observed before and after its read. */
function membershipManifestIdentityV1(row:{dev:bigint;ino:bigint;mode:bigint;size:bigint;mtimeNs:bigint;ctimeNs:bigint}):string{return [row.dev,row.ino,row.mode,row.size,row.mtimeNs,row.ctimeNs].map(String).join(":");}
/** 🔏️ Captures the exact ordinary member manifest and its bytes. */
function membershipManifestStampV1(root:string,path:string):string{try{const full=physical(root,path),before=lstatSync(full,{bigint:true});if(!before.isFile()||before.isSymbolicLink())throw Error("Ordinary Cargo manifest required");const bytes=readFileSync(full),after=lstatSync(full,{bigint:true}),identity=membershipManifestIdentityV1(before);if(identity!==membershipManifestIdentityV1(after))throw Error("Cargo manifest changed during read");return identity+":"+createHash("sha256").update(bytes).digest("hex");}catch(error){throw concurrentEditV1("bytes",resolve(root,path),`Cargo member changed during discovery: ${path}`,"build");}}
/** 🧷️ Refuses publication when an observed member no longer has the same identity and bytes. */
function assertMembershipManifestsCurrentV1(root:string,identities:ReadonlyMap<string,string>):void{for(const[path,expected]of identities)if(membershipManifestStampV1(root,path)!==expected)throw concurrentEditV1("bytes",resolve(root,path),`Cargo member changed during discovery: ${path}`,"build");}
/** 📐️ Where the `[workspace]` table of a manifest starts and, when it has one, the text span of one of its arrays. */
function workspaceArraySpanV1(source:string,name:string,manifest:string):Readonly<{bodyStart:number;span?:readonly [number,number]}>{
  const heading=/^\[workspace\]\r?$/m.exec(source);if(!heading)throw Error(`Cargo workspace table is absent: ${manifest}`);
  const bodyStart=heading.index+heading[0].length,next=/^\[/m.exec(source.slice(bodyStart)),section=source.slice(bodyStart,next?bodyStart+next.index:source.length),field=new RegExp("^"+name+"\\s*=\\s*\\[","m").exec(section);
  if(!field)return{bodyStart};
  const start=bodyStart+field.index;let end=start+field[0].length,quote="",escaped=false;
  for(;end<source.length;end++){const character=source[end]!;if(quote){if(escaped)escaped=false;else if(quote==='"' && character==="\\")escaped=true;else if(character===quote)quote="";}else if(character==='"' || character==="'")quote=character;else if(character==="]"){end++;break;}}
  if(end>=source.length)throw Error(`Unterminated Cargo workspace array: ${manifest}`);
  return{bodyStart,span:[start,end]};
}
/** ✂️ Takes the named entries out of the `members` array of one manifest and changes nothing else. */
function unlistMembersV1(root:string,manifest:string,entries:ReadonlySet<string>):void{
  const path=physical(root,manifest),source=readFileSync(path,"utf8"),{span}=workspaceArraySpanV1(source,"members",manifest);
  if(!span)throw Error(`Cargo workspace members are absent: ${manifest}`);
  const array=source.slice(...span).replace(/(^[ \t]*)?("(?:[^"\\]|\\.)*"|'[^']*')([ \t]*,)?([ \t]*\r?\n)?|#[^\n]*/gmu,(found:string,indent:string|undefined,literal:string|undefined,_comma:string|undefined,end:string|undefined)=>literal===undefined||!entries.has(literal.startsWith("'")?literal.slice(1,-1):JSON.parse(literal))?found:indent===undefined?end??"":"");
  const after=source.slice(0,span[0])+array+source.slice(span[1]),listed=(text:string)=>object(parsedTomlV1(text)).workspace.members as string[];
  if(JSON.stringify(listed(after))!==JSON.stringify(listed(source).filter(entry=>!entries.has(entry))))throw Error(`Cargo member removal would change more than the named entries: ${manifest}`);
  if(readFileSync(path,"utf8")!==source)throw concurrentEditV1("bytes",path,`Cargo workspace changed during member removal: ${manifest}`,"build");
  const temporary=`${path}.${process.pid}.tmp`;writeFileSync(temporary,after);renameSync(temporary,path);
}
/** 🌐️ The package folders one `members` pattern of a workspace folder reaches on disk. */
function patternFoldersV1(folder:string,segments:readonly string[]):readonly string[]{
  const [segment,...rest]=segments;if(segment===undefined)return existsSync(join(folder,"Cargo.toml"))?[folder]:[];
  if(!/[*?[{]/u.test(segment))return patternFoldersV1(join(folder,segment),rest);
  const children=existsSync(folder)?readdirSync(folder,{withFileTypes:true}).filter(entry=>entry.isDirectory()&&!entry.name.startsWith(".")&&!["node_modules","target"].includes(entry.name)):[];
  if(segment==="**")return[...patternFoldersV1(folder,rest),...children.flatMap(entry=>patternFoldersV1(join(folder,entry.name),segments))];
  const matcher=new GlobV1(segment);return children.filter(entry=>matcher.match(entry.name)).flatMap(entry=>patternFoldersV1(join(folder,entry.name),rest));
}
/** 👯️ The packages two or more workspaces list, by an exact entry or a pattern their exclusions leave in force (as Cargo reads them), each with the workspace `selectPlan` gives it. The owner is `null` when that rule fails or the package names a `workspace` folder that is none, which Cargo refuses.
 * @see ./🧭️membership/🧪️tests/👯️two-owners.json */
function listedTwiceV1(root:string,owners:readonly CargoWorkspaceScope[]):readonly Extract<CargoMembershipFindingV1,{kind:"listed-twice"}>[]{
  const workspaces=owners.map(owner=>{const table=read(root,owner.manifest).workspace,strings=(value:unknown):string[]=>Array.isArray(value)?value as string[]:[];return{directory:owner.directory,base:resolve(root,owner.directory),members:strings(table.members),excluded:strings(table.exclude).map(entry=>resolve(root,owner.directory,entry))};});
  const pattern=/[*?[{]/u,exact=new Map<string,{index:number;workspace:string;entry:string}[]>(),reached=new Set<string>();
  workspaces.forEach((row,index)=>{for(const entry of row.members){if(pattern.test(entry)){for(const folder of patternFoldersV1(row.base,entry.split("/")))reached.add(folder);continue;}const folder=resolve(row.base,entry);if(!exact.has(folder))exact.set(folder,[]);exact.get(folder)!.push({index,workspace:row.directory,entry});}});
  const patterned=workspaces.map((row,index)=>({...row,index,patterns:row.members.filter(entry=>pattern.test(entry)).map(entry=>[entry,new GlobV1(entry)] as const)})).filter(row=>row.patterns.length),folders=new Set([...reached,...[...exact.keys()].filter(folder=>existsSync(join(folder,"Cargo.toml")))]);
  return [...folders].sort().flatMap(folder=>{
    const named=exact.get(folder)??[],matched=patterned.flatMap(row=>{if(named.some(listing=>listing.index===row.index)||row.excluded.some(path=>folder===path||folder.startsWith(path+sep)))return[];const local=slash(relative(row.base,folder));return row.patterns.filter(([,matcher])=>matcher.match(local)).map(([entry])=>({index:row.index,workspace:row.directory,entry}));}),listings=[...named,...matched].sort((left,right)=>left.index-right.index).map(({workspace,entry})=>({workspace,entry}));
    if(new Set(listings.map(listing=>listing.workspace)).size<2)return[];
    const manifest=slash(relative(root,join(folder,"Cargo.toml"))),row=read(root,manifest).package;if(!row)return[];
    let owner:string|null=null;
    try{if(row.workspace===undefined||read(root,slash(relative(root,join(resolve(folder,row.workspace),"Cargo.toml")))).workspace!==undefined)owner=drain(selectPlan(root,manifest,path=>readPlan(root,path),new Map())).directory;}catch{owner=null;}
    return[{kind:"listed-twice" as const,workspace:owner??listings[0]!.workspace,manifest,name:String(row.name),listings,owner}];
  });
}
function publishMembership(root: string, owner: CargoWorkspaceScope, mode: "check" | "write", owners: readonly CargoWorkspaceScope[], retainExclusions:CargoExclusionRetentionV1=false, canonical=false): boolean {
  const identities=new Map<string,string>(),{path,source,document,members,exclude}=membershipTarget(root,owner,owners,retainExclusions,undefined,mode==="write"?identities:undefined);
  const authored=document.workspace.members,authoredSet=new Set(authored),sameMembers=authored.length===members.length&&authoredSet.size===members.length&&members.every(member=>authoredSet.has(member))&&(!canonical||members.every((member,index)=>authored[index]===member));
  if(sameMembers && JSON.stringify(document.workspace.exclude??[])===JSON.stringify(exclude))return false;
  if(mode==="check")throw new CargoMembershipStaleV1(owner.manifest,cargoMembershipDriftV1(authored,members,document.workspace.exclude??[],exclude));
  let after=source;
  for(const [name,values] of [["members",members],["exclude",exclude]] as const){
    if(name==="members"&&sameMembers)continue;
    const {bodyStart,span}=workspaceArraySpanV1(after,name,owner.manifest),replacement=name+" = [\n"+values.map(value=>"    "+JSON.stringify(value)+",").join("\n")+"\n]";
    after=span?after.slice(0,span[0])+replacement+after.slice(span[1]):after.slice(0,bodyStart)+"\n"+replacement+after.slice(bodyStart);
  }
  if(readFileSync(physical(root,owner.manifest),"utf8")!==source)throw concurrentEditV1("bytes",physical(root,owner.manifest),`Cargo workspace changed during member discovery: ${owner.manifest}`,"build");
  runtimeParseTomlV1(after);const temporary=`${path}.${process.pid}.tmp`;writeFileSync(temporary,after);try{assertMembershipManifestsCurrentV1(root,identities);renameSync(temporary,path);}finally{rmSync(temporary,{force:true});}return true;
}

/** 🔍️ Verifies every workspace (or one) against the crate manifests on disk and returns typed findings without writing: a crate on disk the owner does not list, a listed member without an admitted crate, two crates claiming one name, a nameless crate, non-canonical order and missing derived exclusions; authored exclusions that still name a manifest are kept, because Cargo also excludes path dependencies that way.
 * @see ./🧭️membership/🧬️schema/🔣️.json */
export function cargoMembershipFindingsV1(root: string, owners: readonly CargoWorkspaceScope[] = discoverCargoWorkspaces(root), only?: CargoWorkspaceScope): readonly CargoMembershipFindingV1[] {
  const result: CargoMembershipFindingV1[] = [], glob = /[*?[\]{}!]/u;
  result.push(...listedTwiceV1(root, owners).filter(row => !only || row.owner === only.directory || row.listings.some(listing => listing.workspace === only.directory)));
  for (const owner of only ? [only] : owners) {
    const found: CargoMembershipFindingV1[] = [], target = membershipTarget(root, owner, owners, "live", found), workspace = owner.directory, declared = target.document.workspace;
    const listed = (field: "members" | "exclude"): string[] => Array.isArray(declared[field]) ? declared[field] : [];
    const expected = new Set(target.members), authored = new Set(listed("members")), duplicated = new Set(found.flatMap(row => row.kind === "duplicate-name" ? row.manifests.map(manifest => slash(relative(resolve(root, owner.directory), resolve(root, dirname(manifest)))) || ".") : []));
    for (const member of target.members) if (!authored.has(member)) found.push({ kind: "missing", workspace, member });
    for (const member of authored) if (!expected.has(member) && !duplicated.has(member) && !glob.test(member)) found.push({ kind: "dangling", workspace, member, reason: existsSync(resolve(root, owner.directory, member, "Cargo.toml")) ? "not-admitted" : "absent" });
    if (expected.size === authored.size && [...expected].every(member => authored.has(member)) && target.members.some((member, index) => listed("members")[index] !== member)) found.push({ kind: "order", workspace });
    const present = new Set(listed("exclude"));
    for (const entry of target.exclude) if (!present.has(entry)) found.push({ kind: "exclude-missing", workspace, entry });
    result.push(...found);
  }
  return result;
}

/** 🧽️ Discovers the owners after dropping the repeated `members` and `exclude` entries a merge of two identical additions leaves in the selected owner chain, because discovery refuses repeated entries before any finding could name them. */
function discoverHealingV1(root: string, selected: CargoWorkspaceScope): readonly CargoWorkspaceScope[] {
  try { return discoverCargoWorkspaces(root); } catch (error) {
    if (!(error instanceof Error) || !error.message.startsWith("Duplicate Cargo workspace ")) throw error;
    for (let directory = selected.directory; ; directory = directory.includes("/") ? directory.slice(0, directory.lastIndexOf("/")) : ".") {
      const path = join(root, directory === "." ? "" : directory, "Cargo.toml");
      if (existsSync(path)) { const source = readFileSync(path, "utf8"), after = dedupeCargoWorkspaceEntriesV1(source); if (after !== source && readFileSync(path, "utf8") === source) { runtimeParseTomlV1(after); const temporary = `${path}.${process.pid}.tmp`; writeFileSync(temporary, after); renameSync(temporary, path); } }
      if (directory === ".") break;
    }
    return discoverCargoWorkspaces(root);
  }
}

/** 🔌️ The effects of the pre-admission heal: the lock refresh and the report, replaceable by a fixture. */
export type CargoMembershipHealPortsV1 = Readonly<{ lock?: (owner: CargoWorkspaceScope) => Promise<void>; report?: (owner: CargoWorkspaceScope, findings: readonly CargoMembershipFindingV1[]) => void }>;

function explicitHealingOwnersV1(root:string,manifest:string,args:readonly string[],selected:CargoWorkspaceScope,owners:readonly CargoWorkspaceScope[]):readonly CargoWorkspaceScope[]|undefined{
 const words=args.slice(1,args.includes("--")?args.indexOf("--"):undefined);if(!words.some(arg=>arg==="--manifest-path"||arg.startsWith("--manifest-path="))||words.includes("--workspace"))return;
 const names:string[]=[];for(let i=0;i<words.length;i++){const arg=words[i]!;if(arg==="-p"||arg==="--package"){const value=words[++i];if(!value)return;names.push(value);}else if(arg.startsWith("--package="))names.push(arg.slice(10));else if(arg.startsWith("-p")&&arg.length>2)names.push(arg.slice(2));}
 if(!names.length||names.some(name=>!/^[A-Za-z0-9_-]+$/u.test(name))||new Set(names).size!==names.length)return;
 try{
  const direct=read(root,manifest).package?.name,rows=names.length===1&&names[0]===direct?[{manifest}]:cargoDeclaredPackageSelectionsV1(root,selected.manifest,names);if(!rows||rows.length!==names.length)return;
  const known=new Map(owners.map(owner=>[owner.manifest,owner])),held=new Set<string>([selected.manifest]),pending=rows.map(row=>row.manifest),seen=new Set<string>();
  while(pending.length){const path=pending.pop()!;if(seen.has(path))continue;seen.add(path);const owner=cargoWorkspaceForManifest(root,path),bound=known.get(owner.manifest);if(!bound)return;held.add(bound.manifest);const doc=read(root,path),ownerDocument=read(root,owner.manifest),workspace=ownerDocument.workspace??{},groups=[doc,...Object.values(doc.target??{})] as Record<string,any>[];
   const add=(base:string,value:any)=>{if(!value||typeof value!=="object"||typeof value.path!=="string")return;const target=resolve(root,base,value.path,"Cargo.toml"),local=slash(relative(root,target));if(local.startsWith("../")||isAbsolute(local)||!existsSync(target))throw Error("Unowned Cargo dependency");pending.push(local);};
   for(const group of groups)for(const kind of ["dependencies","dev-dependencies","build-dependencies"])for(const [alias,value] of Object.entries(group[kind]??{})){const entry=value as any;if(entry?.workspace===true){const inherited=workspace.dependencies?.[alias];if(!inherited)throw Error("Missing inherited Cargo dependency");add(owner.directory,inherited);}else add(dirname(path),entry);}
   for(const table of Object.values(ownerDocument.patch??{}))for(const value of Object.values(table as Record<string,unknown>))add(owner.directory,value);
  }
  return owners.filter(owner=>held.has(owner.manifest));
 }catch{return;}
}

function healingTargetsV1(root: string, args: readonly string[], cwd: string, environment: Readonly<Record<string, string | undefined>>): Readonly<{ owners: readonly CargoWorkspaceScope[]; targets: readonly CargoWorkspaceScope[] }> | undefined {
  if (!cargoCommandRequiresOwnerPreparationV1(args[0] ?? "") || cargoLockOnlyInvocationV1(args) || cargoManifestQueryInvocationV1(args)) return;
  const manifest = cargoManifestRelativeV1(root, cargoInvocationManifestV1(args, cwd), { ...process.env, ...environment });
  let selected: CargoWorkspaceScope;
  try { selected = cargoWorkspaceForManifest(root, manifest); } catch (error) {
    if (!(error instanceof Error) || !error.message.startsWith("Duplicate Cargo workspace ")) return;
    discoverHealingV1(root, { directory: dirname(manifest) === "" ? "." : slash(dirname(manifest)) } as CargoWorkspaceScope);
    try { selected = cargoWorkspaceForManifest(root, manifest); } catch { return; }
  }
  const owners = discoverHealingV1(root, selected), named = args.slice(1, args.includes("--") ? args.indexOf("--") : undefined).some(arg => arg === "-p" || arg === "--package" || arg.startsWith("--package=") || (arg.startsWith("-p") && arg.length > 2));
  const exact=explicitHealingOwnersV1(root,manifest,args,selected,owners);
  return { owners, targets: exact??owners.filter(owner => owner.directory === selected.directory || (named && (selected.directory === "." || owner.directory.startsWith(selected.directory + "/")))) };
}

/** 🔐️ Brings the invocation workspace lock up to date with its manifests before admission, including path dependencies. A current lock receipt avoids repeat work.
 * @see ./🔒️lock/🟦️.ts */
export async function refreshCargoLockBeforeAdmissionV1(root: string, args: readonly string[], cwd: string, environment: Readonly<Record<string, string | undefined>>, control: ResourceLeaseControl, ports: CargoLockRefreshPortsV1 = {}): Promise<readonly string[]> {
  const selection = healingTargetsV1(root, args, cwd, environment);
  if (!selection) return [];
  const manifest = cargoManifestRelativeV1(root, cargoInvocationManifestV1(args, cwd), { ...process.env, ...environment });
  const selected = cargoWorkspaceForManifest(root, manifest);
  const { refreshCargoLocksV1 } = await import("./🔒️lock/🟦️.ts");
  return refreshCargoLocksV1(root, [selected], environment, control, ports);
}

/** 🔌️ The lock refresh effect, replaceable by a fixture. */
export type CargoLockRefreshPortsV1 = Readonly<{ lock?: (owner: CargoWorkspaceScope) => Promise<void> }>;

/** 🩹️ Regenerates selected workspace members and refreshes the invocation workspace lock before admission. Refuses typed findings that need a human decision and returns the healed findings.
 * @see ./🧭️membership/🟦️.ts */
export async function healCargoMembershipV1(root: string, args: readonly string[], cwd: string, environment: Readonly<Record<string, string | undefined>>, control: ResourceLeaseControl, ports: CargoMembershipHealPortsV1 = {}): Promise<readonly CargoMembershipFindingV1[]> {
  const selection = healingTargetsV1(root, args, cwd, environment);
  if (!selection) return [];
  const { owners, targets } = selection;
  const manifest = cargoManifestRelativeV1(root, cargoInvocationManifestV1(args, cwd), { ...process.env, ...environment });
  const selected = cargoWorkspaceForManifest(root, manifest);
  requireCargoMembersArrivedV1(root, selected.manifest);
  if (cargoReplicaBehindV1(root)) return [];
  const healed: CargoMembershipFindingV1[] = [], pending = targets.map(owner => ({ owner, findings: cargoMembershipFindingsV1(root, owners, owner) })).filter(row => row.findings.length);
  const blocked = pending.flatMap(row => cargoMembershipUnhealableV1(row.findings));
  if (blocked.length) { sayCargoMembershipFindingsV1(blocked); throw refuseWorkspacesV1("failed", "cargo.membership-drift", { count: blocked.length, first: JSON.stringify(blocked[0]) }); }
  const pairs = new Map(pending.flatMap(row => row.findings.flatMap(finding => finding.kind === "listed-twice" ? [[finding.manifest, finding] as const] : []))), regenerated = new Set(targets.map(owner => owner.directory)), removals = new Map<string, Set<string>>(), kept = new Set<Extract<CargoMembershipFindingV1, { kind: "listed-twice" }>>();
  for (const pair of pairs.values()) for (const listing of pair.listings.filter(listing => listing.workspace !== pair.owner)) {
    if (/[*?[{]/u.test(listing.entry)) { if (!regenerated.has(listing.workspace)) kept.add(pair); continue; }
    removals.set(listing.workspace, (removals.get(listing.workspace) ?? new Set()).add(listing.entry));
  }
  for (const [directory, entries] of removals) { control.signal.throwIfAborted(); unlistMembersV1(root, directory === "." ? "Cargo.toml" : `${directory}/Cargo.toml`, entries); }
  sayCargoMembershipFindingsV1([...kept]);
  const said = new Set([...kept].map(finding => finding.manifest));
  for (const { owner, findings } of pending) {
    control.signal.throwIfAborted();
    for (let attempt = 1; ; attempt++) try { publishMembership(root, owner, "write", owners, "live", true); break; } catch (error) { if (attempt >= 3 || !(error instanceof ConcurrentEditErrorV1)) throw error; }
    if (owner.manifest === selected.manifest) {
      if (ports.lock) await ports.lock(owner);
      else { const { refreshCargoLocksV1 } = await import("./🔒️lock/🟦️.ts"); await refreshCargoLocksV1(root, [owner], environment, control); }
    }
    if (ports.report) ports.report(owner, findings); else sayWorkspacesV1("cargo.membership-healed", { manifest: owner.manifest, count: findings.length });
    healed.push(...findings.filter(finding => finding.kind !== "listed-twice" || !said.has(finding.manifest) && said.add(finding.manifest)));
  }
  return healed;
}

export type CargoPreparationV1 = Readonly<{ script: string; command: readonly string[] }>;
export type CargoPreparationDiagnosticPhaseV1 = "lease-wait" | "lease" | "discovery" | "inventory" | "closure" | "recipe" | "finished" | "publication";
/** 🕰️ Emits opt-in preparation observations separately from machine-readable stdout. */
export function logCargoPreparationDiagnosticV1(phase: CargoPreparationDiagnosticPhaseV1, owner: string, elapsedMs: number, items: number): void {
  console.error("[cargo-preparation-timing] " + JSON.stringify({ phase, owner, elapsedMs, items }));
}
import {preparationDiagnosticV1} from "./🩺️diagnostic/🟦️.ts";
import { refuseWorkspacesV1, sayWorkspacesV1 } from "../📖️texts/🟦️.ts";
/** 📖️ Admits an owner-authored executable recipe with literal argv and no implicit producer identity. */
export function parseCargoPreparation(value: unknown): CargoPreparationV1 {
 const row=object(value);if(Object.keys(row).some(k=>!["script","command"].includes(k)) || (typeof row.script!=="string" || !row.script || isAbsolute(row.script) || /^[A-Za-z]:\//.test(row.script) || row.script.includes("\\")) || row.script.split("/").at(-1)!=="📜️script.ts" || !Array.isArray(row.command) || !row.command.length || row.command.some((v:unknown)=>typeof v!=="string" || !v || v.includes("\0")))throw new Error("Invalid Cargo preparation recipe");return {script:row.script,command:[...row.command]};
}
/** 🔗️ Selects only native scopes reached by the current workspace's authored local dependency paths. */
export type CargoPreparationResultV1=Readonly<{manifests:readonly string[];owners:readonly string[];recipes:readonly CargoPreparationObservationV1[];recipeKeys:readonly string[];ran:number;inventories:Readonly<Record<string,readonly CargoWorkspacePackage[]>>}>;
export function prepareCargoOwners(root:string,selected:CargoWorkspaceScope,names:readonly string[]=[],observationDirectory?:string,observations?:CargoPhysicalObservationsV1):CargoPreparationResultV1 {return drain(preparationPlan(root,selected,names,observationDirectory),observations);}
/** 🎚️ Keeps selected dependency closure and real recipe execution under the original caller control. */
export async function prepareCargoOwnersControlledV1(root:string,selected:CargoWorkspaceScope,control:CargoPreparationControlV1,names:readonly string[]=[],observationDirectory?:string,observations?:CargoPhysicalObservationsV1,beforeRecipe?:()=>void,bridge?:RetainedCargoPreparationBridgeV1,batch?:CargoPreparationBatchV1,memoStore?:CargoRecipeMemoStoreV1):Promise<CargoPreparationResultV1> {requireIssuedResourceControlV1(control.leaseControl);if(control.signal!==control.leaseControl.signal)throw Error("Actual Cargo preparation signal required");return controlled(preparationPlan(root,selected,names,observationDirectory,bridge,batch,control,memoStore),control,observations,beforeRecipe,0,bridge);}
/** ♻️ Serves a remembered recipe observation while its custody is still current and runs the recipe otherwise: the observation of a live batch must hold, one remembered from an earlier run (`optional`) falls back to the run when its inputs or outputs moved.
 * @see ./🛠️preparation/🧾️recipe-memo/🟦️.ts */
export function* retainedCargoRecipeAttemptV1(attempt:number,memo:CargoPreparationObservationV1|undefined,root:string,script:string,settle:(attempt:number)=>CargoPhysicalPlanV1<CargoPreparationObservationV1|undefined>,optional:boolean=false):CargoPhysicalPlanV1<CargoPreparationObservationV1|undefined>{if(attempt===1&&memo){const held=yield{operation:"current",path:script,root,observation:memo,...optional?{optional:true as const}:{}};if(held!==false)return memo;}return yield* settle(attempt);}
function* preparationPlan(root:string,selected:CargoWorkspaceScope,names:readonly string[],observationDirectory?:string,bridge?:RetainedCargoPreparationBridgeV1,batch?:CargoPreparationBatchV1,control?:CargoPreparationControlV1,memoStore?:CargoRecipeMemoStoreV1):CargoPhysicalPlanV1<CargoPreparationResultV1> {
 const timed=process.env.SEMIO_CARGO_PREPARATION_TIMING==="1",started=timed?performance.now():0;
 const diagnostic=(phase:CargoPreparationDiagnosticPhaseV1,owner:string,start:number,items:number):void=>{if(timed)logCargoPreparationDiagnosticV1(phase,owner,performance.now()-start,items);};
 const recipes:CargoPreparationObservationV1[]=[],recipeKeys:string[]=[],settles:((attempt:number)=>CargoPhysicalPlanV1<CargoPreparationObservationV1|undefined>)[]=[];let stale=false;
 selected=yield* selectPlan(root,selected.manifest,function*(path){return yield* readPlan(root,path);},new Map());
 let scopes=[selected];const nativeScopes=new Map(scopes.map(scope=>[scope.manifest,scope])), inventories=new Map<string,readonly CargoWorkspacePackage[]>(), documents=new Map<string,Record<string,any>>(), executed=new Set<string>(),observedManifests=new Set<string>(),observedOwners=new Set<string>();
 diagnostic("discovery",selected.manifest,started,scopes.length);
 const document=function*(manifest:string):CargoPhysicalPlanV1<Record<string,any>>{observedManifests.add(manifest);let value=documents.get(manifest);if(!value){value=yield* readPlan(root,manifest);documents.set(manifest,value);}return value;};
 const members=function*(owner:CargoWorkspaceScope):CargoPhysicalPlanV1<readonly CargoWorkspacePackage[]>{observedOwners.add(owner.directory);let value=inventories.get(owner.directory);if(!value){const start=timed?performance.now():0;value=yield* membersPlan(root,owner);inventories.set(owner.directory,value);diagnostic("inventory",owner.manifest,start,value.length);}return value;};
 const scoped=new Map<string,CargoWorkspacePackage>(),scopedRules=new Map<string,CargoMemberRulesV1>();let scopedSelected=false,ran=0;
 const member=function*(owner:CargoWorkspaceScope,manifest:string):CargoPhysicalPlanV1<CargoWorkspacePackage|undefined>{
 if(owner.directory===selected.directory&&!scopedSelected)return (yield* members(owner)).find(pkg=>pkg.manifest===manifest);
 let row=scoped.get(manifest);if(row)return row;
 observedOwners.add(owner.directory);let rules=scopedRules.get(owner.directory);if(!rules){rules=memberRules(root,owner);scopedRules.set(owner.directory,rules);}
 if(!(yield* memberPlan(root,rules,manifest,document)))return;
 const name=(yield* document(manifest)).package?.name;if(typeof name!=="string"||!name)return;
 row={directory:slash(dirname(manifest)),manifest,name,workspace:owner.directory};scoped.set(manifest,row);return row;};
 const binding=function*(manifest:string):CargoPhysicalPlanV1<{owner:CargoWorkspaceScope;pkg:CargoWorkspacePackage;current:Record<string,any>}>{const native=yield* selectPlan(root,manifest,document,nativeScopes),owner=native;if(!scopes.some(scope=>scope.manifest===owner.manifest))scopes.push(owner);const pkg=yield* member(owner,manifest);if(!pkg)throw Error(`Cargo dependency lacks authored member authority: ${manifest}`);return{owner,pkg,current:yield* document(manifest)};};
 const refresh=function*():CargoPhysicalPlanV1<void>{if(!stale)return;stale=false;const manifests=scopes.map(scope=>scope.manifest);documents.clear();inventories.clear();scoped.clear();scopedRules.clear();nativeScopes.clear();scopes=[];for(const manifest of manifests){const current=yield* selectPlan(root,manifest,document,nativeScopes);if(current.manifest!==manifest)throw Error(`Prepared workspace boundary changed: ${manifest}`);if(!scopes.some(scope=>scope.manifest===current.manifest))scopes.push(current);}};
 const localDependencies=function*(manifest:string,development:boolean):CargoPhysicalPlanV1<string[]>{
 const {owner,pkg,current}=yield* binding(manifest),authority=(yield* document(owner.manifest)).workspace,groups=[current,...Object.values(current.target??{})] as Record<string,any>[],paths:string[]=[];
 for(const group of groups)for(const kind of ["dependencies","dev-dependencies","build-dependencies"])for(const [alias,value] of Object.entries(group[kind]??{})){
 const entry=value as any;if(!entry || typeof entry!=="object")continue;const dependency=entry.workspace?authority.dependencies?.[alias]:entry;
 if(!dependency)throw Error(`Missing inherited Cargo dependency: ${manifest} ${alias}`);if(typeof dependency.path!=="string"||(kind==="dev-dependencies"&&!development))continue;
 const path=resolve(root,entry.workspace?owner.directory:pkg.directory,dependency.path,"Cargo.toml"),local=slash(relative(root,path));
 if(local.startsWith("../") || isAbsolute(local))throw Error(`Cargo dependency escapes preparation authority: ${alias}`);yield* physicalPlan(root,local);paths.push(local);
 }return paths;};
 let near:readonly CargoWorkspacePackage[]|undefined;if(names.length)try{near=yield* declaredPlan(root,selected.manifest,names);}catch{near=undefined;}
 if(near){scopedSelected=true;observedOwners.add(selected.directory);for(const pkg of near)scoped.set(pkg.manifest,pkg);}
 const initial=near??(yield* members(selected)),initialRoots=new Set(initial.map(pkg=>pkg.manifest));let selectedPackages=[...initial];
 if(names.some(name=>!initial.some(pkg=>pkg.name===name))){const reachable=new Set(initialRoots);for(const manifest of reachable)for(const dependency of (yield* localDependencies(manifest,initialRoots.has(manifest))))reachable.add(dependency);selectedPackages=[];for(const manifest of reachable)selectedPackages.push((yield* binding(manifest)).pkg);}
 const roots=new Set((names.length?names.map(name=>{const candidates=selectedPackages.filter(pkg=>pkg.name===name);if(candidates.length!==1)throw Error(`Cargo package ${name} is ${candidates.length?"ambiguous":"unknown"} among the ${selectedPackages.length} members reachable from ${selected.manifest}${candidates.length?": "+candidates.map(pkg=>pkg.manifest).join(", "):"; select its own workspace with --manifest-path"}`);return candidates[0]!;}):initial).map(pkg=>pkg.manifest)),pending=new Set(roots);
 const visiting=new Set<string>(),finished=new Set<string>();
 const visit=function*(manifest:string):CargoPhysicalPlanV1<void>{
 if(finished.has(manifest)||visiting.has(manifest))return;visiting.add(manifest);
 const start=timed?performance.now():0,{owner,pkg}=yield* binding(manifest);if(!names.length&&owner.directory===selected.directory)roots.add(manifest);
 while(true){const dependencies=yield* localDependencies(manifest,roots.has(manifest));for(const dependency of dependencies)pending.add(dependency);const unfinished=dependencies.filter(path=>!finished.has(path)&&!visiting.has(path));if(!unfinished.length)break;for(const dependency of unfinished)yield* visit(dependency);}
 diagnostic("closure",manifest,start,pending.size);
 const value=(yield* document(manifest)).package?.metadata?.semio?.preparation;if(value===undefined){visiting.delete(manifest);finished.add(manifest);return;}
 const recipe=parseCargoPreparation(value),script=yield* physicalPlan(root,slash(relative(root,resolve(root,pkg.directory,recipe.script)))),key=JSON.stringify([script,...recipe.command]);
 if(slash(relative(resolve(root,owner.directory),script)).startsWith("../"))throw Error(`Cargo preparation leaves its owner workspace: ${manifest}`);if(executed.has(key)){visiting.delete(manifest);finished.add(manifest);return;}executed.add(key);
 console.error(`[cargo-preparation] ${manifest} ${recipe.command.join(" ")}`);
 const recipeStart=timed?performance.now():0;
 const observation=observationDirectory?join(observationDirectory,createHash("sha256").update(key).digest("hex")+".json"):undefined;
 const settle=function*(_attempt:number):CargoPhysicalPlanV1<CargoPreparationObservationV1|undefined>{
 const before=createHash("sha256").update(readFileSync(physical(root,script))).digest("hex"),program=observation?(yield{operation:"program",path:script,root}):undefined;
 if(observation)rmSync(observation,{force:true});
 ran++;stale=true;yield {operation:"recipe",path:script,root,args:[...recipe.command],cwd:resolve(root,pkg.directory),sourceSha256:before,environment:{...process.env,SEMIO_WORKSPACE_ROOT:root,SEMIO_CARGO_PREPARATION_ACTIVE:script,...(observation?{SEMIO_CARGO_PREPARATION_OBSERVATION:observation}:{})}};
 if(!observation)return;
 const captured=admitCargoPreparationObservationV1(readCargoPreparationObservationFileV1(observation,script,recipe.command),bridge);const unbound=[captured.root!==root&&`root ${captured.root} ≠ ${root}`,captured.sourceRoot!==program!.sourceRoot&&`sourceRoot ${captured.sourceRoot} ≠ ${program!.sourceRoot}`,captured.script!==script&&`script ${captured.script} ≠ ${script}`,JSON.stringify(captured.command)!==JSON.stringify(recipe.command)&&"command",captured.sources.find(input=>input.path===script)?.sha256!==before&&`script sha256 ${captured.sources.find(input=>input.path===script)?.sha256??"absent"} ≠ ${before}`].filter(Boolean);if(unbound.length)throw Error(`Preparation observation does not bind its original producer: ${unbound.join("; ")}`);yield{operation:"current",path:script,root,observation:captured};yield{operation:"current",path:script,root,observation:{...captured,sources:program!.sources,resolverInputs:program!.resolverInputs,inputs:program!.inputs,outputs:[],resolutions:program!.resolutions}};const merged={...captured,resolverInputs:program!.resolverInputs,resolutions:program!.resolutions,sources:[...new Map([...program!.sources,...captured.sources].map(input=>[input.path,input])).values()],inputs:[...new Map([...program!.inputs,...captured.inputs].map(input=>[JSON.stringify([input.path,input.kind]),input])).values()]};yield{operation:"current",path:script,root,observation:merged};return merged;
 };
 const memoKey=JSON.stringify([owner.manifest,manifest,resolve(root,pkg.directory),script,recipe.command]),batchMemo=batch&&bridge&&control?retainedCargoRecipeMemoLookupV1(batch,bridge,root,control.leaseControl,memoKey):undefined,stored=batchMemo===undefined&&!bridge?memoStore?.read(memoKey):undefined,memo=batchMemo??stored;
 const ranBefore=ran,settled=(yield{operation:"settle",path:script,root,attempt:(attempt:number)=>retainedCargoRecipeAttemptV1(attempt,memo,root,script,settle,stored!==undefined)})as CargoPreparationObservationV1|undefined;if(settled){recipes.push(settled);recipeKeys.push(memoKey);settles.push(settle);if(ran>ranBefore&&!bridge)memoStore?.write(memoKey,settled);}
 diagnostic("recipe",manifest,recipeStart,1);
 yield* refresh();
 for(const dependency of (yield* localDependencies(manifest,roots.has(manifest)))){pending.add(dependency);yield* visit(dependency);}
 visiting.delete(manifest);finished.add(manifest);
 };
 for(const manifest of pending)yield* visit(manifest);
 while(true){
 yield* refresh();
 if(!names.length)for(const pkg of (yield* members(yield* selectPlan(root,selected.manifest,document,nativeScopes))))roots.add(pkg.manifest);
 const closure=new Set(roots);for(const manifest of closure)for(const dependency of (yield* localDependencies(manifest,roots.has(manifest))))closure.add(dependency);
 const before=executed.size;for(const manifest of closure){pending.add(manifest);yield* visit(manifest);}if(executed.size!==before)continue;
 for(const manifest of closure){const {owner,pkg,current}=yield* binding(manifest),value=current.package?.metadata?.semio?.preparation;if(value===undefined)continue;const recipe=parseCargoPreparation(value),script=yield* physicalPlan(root,slash(relative(root,resolve(root,pkg.directory,recipe.script)))),key=JSON.stringify([script,...recipe.command]);if(slash(relative(resolve(root,owner.directory),script)).startsWith("../")||!executed.has(key))throw Error(`Prepared recipe closure changed: ${manifest}`);}
 break;
 }
 for(const [index,recipe] of recipes.entries())recipes[index]=(yield{operation:"settle",path:recipe.script,root,attempt:function*(attempt:number):CargoPhysicalPlanV1<CargoPreparationObservationV1|undefined>{if(attempt>1)return yield* settles[index]!(attempt);yield{operation:"current",path:recipe.script,root,observation:recipe};return recipe;}})as CargoPreparationObservationV1;
 diagnostic("finished",selected.manifest,started,pending.size);
 return {manifests:[...new Set([...observedManifests,...scopes.map(scope=>scope.manifest)])],owners:[...observedOwners],recipes,recipeKeys,ran,inventories:Object.fromEntries([...observedOwners].map(owner=>[owner,inventories.get(owner)??[...scoped.values()].filter(pkg=>pkg.workspace===owner).sort((a,b)=>a.manifest<b.manifest?-1:a.manifest>b.manifest?1:0)]))};
}

export type CargoPreparationSelectionV1=Readonly<{manifest:string;packages:readonly string[]}>;
/** 📋️ Admits a portable current manifest and distinct declared package roots. */
export function parseCargoPreparationSelectionV1(value:unknown):CargoPreparationSelectionV1 {
 const row=object(value);if(Object.keys(row).some(key=>!Object.keys(custodySchema.$defs.CargoPreparationSelectionV1.properties).includes(key))||!pathPattern(row.manifest)||!/(^|\/)Cargo\.toml$/.test(row.manifest)||!Array.isArray(row.packages)||new Set(row.packages).size!==row.packages.length||row.packages.some(name=>typeof name!=="string"||!name||name.includes("\0")))throw Error("Invalid Cargo preparation selection");return{manifest:row.manifest,packages:[...row.packages]};
}

/** 🧲️ Uses the owned schema authority for native operations that consume current package inputs. */
export function cargoCommandRequiresOwnerPreparationV1(command: string): boolean {
  return invocationSchema.allOf[0]!.if.properties.command.enum.includes(command);
}

/** 🪶️ Holds for an offline lockfile-only command (`update`, `generate-lockfile`): it resolves the manifests and compiles nothing, so no owner input has to be refreshed before it and it never queues behind the exclusive preparation of a workspace.
 * @see ../../../🏗️build/🌡️host-capacity/🟦️.ts */
export function cargoLockOnlyInvocationV1(args: readonly string[]): boolean {
  return cargoFrozenLockCommandV1(args);
}

/** 🔎️ Holds for a manifest-only query (`metadata --no-deps`): it reads the declared manifests and compiles nothing, so no owner input has to be refreshed before it and it never queues behind the exclusive preparation of the repository. */
export function cargoManifestQueryInvocationV1(args: readonly string[]): boolean {
  const end = args.indexOf("--"), head = end < 0 ? args : args.slice(0, end);
  return head[0] === "metadata" && head.includes("--no-deps");
}

/** 🦑️ Resolves the manifest selected by the repository's existing Cargo invocation grammar. */
export function cargoInvocationManifestV1(args: readonly string[], cwd: string): string {
  const index = args.indexOf("--manifest-path"), inline = args.find(arg => arg.startsWith("--manifest-path="));
  const selected = index >= 0 ? args[index+1] : inline?.slice(16);
  return selected ? resolve(cwd, selected) : join(cwd, "Cargo.toml");
}

/** 🪟️ The variable a landing gate sets to the overlay it compiles: a manifest inside that overlay is relative to it, as one inside a snapshot lane is relative to its lane. */
export const CARGO_LAND_OVERLAY_VARIABLE_V1: string = cargoRequestSchema.definitions.Configuration.const.landOverlay;

/** 📸️ The repository-relative path (posix) of an invoked manifest: a manifest inside the snapshot lane the command runs in (`root` stays the original checkout while the lane holds the same tree) is relative to its lane, because the original has no path to it.
 * @see ../../🏗️build/📸️snapshot/🪞️lane-root/🟦️.ts */
export function cargoManifestRelativeV1(root: string, manifest: string, environment: Readonly<Record<string,string|undefined>> = {}): string {
  const escapes = (path: string): boolean => path === ".." || path.startsWith("../") || path.startsWith("..\\") || isAbsolute(path);
  const lane = snapshotLaneRootOfV1(environment), overlay = environment[CARGO_LAND_OVERLAY_VARIABLE_V1]?.trim();
  if (!escapes(relative(root, manifest))) return slash(relative(root, manifest));
  const overlaid = overlay && !escapes(relative(overlay, manifest)) ? overlay : undefined;
  return slash(relative(overlaid ?? lane ?? root, manifest));
}

/** 🏠️ Checks the standalone manifest of a generated workspace while its caller holds its artifact directory. */
export function requireStandaloneCargoWorkspaceV1(heldDirectory:string,args:readonly string[],cwd:string):void{
 const manifest=cargoInvocationManifestV1(args,cwd);
 if(manifest!==join(heldDirectory,"Cargo.toml"))throw Error("Generated Cargo manifest must belong to its held directory");
 const document=read(heldDirectory,"Cargo.toml"),workspace=object(document.workspace);
 if(typeof document.package?.name!=="string"||document.package.workspace!==undefined||document.package.metadata?.semio?.preparation!==undefined||Object.keys(workspace).length!==0)throw Error("Generated Cargo package requires a standalone workspace");
}

/** 🪶️ Dependency preparation (`update`, `fetch`) compiles nothing, so no rustc wrapper may stand between Cargo and the compiler: an empty wrapper resets the configured one, and its target-info probe `rustc -vV` then reaches the compiler instead of the launcher's `repo rustc`, which refuses it. */
export const cargoPreparationCompilerlessEnvironmentV1:Readonly<Record<string,string>>=Object.freeze({RUSTC_WRAPPER:"",RUSTC_WORKSPACE_WRAPPER:"",CARGO_BUILD_RUSTC_WRAPPER:"",CARGO_BUILD_RUSTC_WORKSPACE_WRAPPER:""});

export type CargoPreparationInvocationV1=Readonly<{command:string;args:readonly string[];cwd:string;environment:Readonly<Record<string,string>>}>;
/** ▶️ Selects the current owned preparation launch without executing or borrowing a completed receipt. */
export function cargoWorkspacePreparationInvocationV1(storage:CargoPreparationStorageV1,root: string, args: readonly string[], cwd: string, environment: Readonly<Record<string,string|undefined>>):CargoPreparationInvocationV1|undefined {
  parseCargoPreparationStorageV1(storage);if (!cargoCommandRequiresOwnerPreparationV1(args[0] ?? "") || cargoLockOnlyInvocationV1(args) || cargoManifestQueryInvocationV1(args)) return;
  const path = cargoInvocationManifestV1(args, cwd);
  if (environment.SEMIO_CARGO_PREPARATION_ACTIVE) throw new Error(`Cargo recursion in owner preparation: ${environment.SEMIO_CARGO_PREPARATION_ACTIVE}`);
  const names:string[]=[];
  for(let cursor=1;cursor<args.length && args[cursor]!=="--";cursor++){const arg=args[cursor]!;if(arg==="-p" || arg==="--package"){const name=args[++cursor];if(!name)throw Error("Cargo package selector requires a current name");names.push(name);}else if(arg.startsWith("--package="))names.push(arg.slice(10));else if(arg.startsWith("-p") && arg.length>2)names.push(arg.slice(2));}
  const relativePath=cargoManifestRelativeV1(root,path,{...process.env,...environment}),selectedPackage=read(root,relativePath).package?.name;
  const named=names.length>0;
  if(!named && !args.includes("--workspace") && typeof selectedPackage==="string")names.push(selectedPackage);
  const explicit=!named||args.some(arg=>arg==="--manifest-path"||arg.startsWith("--manifest-path=")),rows=explicit||!names.length?[]:cargoPackageSelectionsNearV1(root,relativePath,names);
  if(new Set(rows.map(row=>row.workspace)).size>1)throw Error(`Cargo command selects packages from different workspaces: ${names.join(", ")}`);
  const owner = cargoWorkspaceForManifest(root, rows[0]?.manifest??relativePath), source = read(root, owner.manifest);
  if (source.workspace?.metadata?.semio?.repository === undefined)return;
  const selection=parseCargoPreparationSelectionV1({manifest:owner.manifest,packages:names}),env:Record<string,string>={};for(const [key,value] of Object.entries(environment))if(value!==undefined)env[key]=value;Object.assign(env,cargoPreparationCompilerlessEnvironmentV1);env.SEMIO_WORKSPACE_ROOT=root;env.SEMIO_CARGO_PREPARATION_STORAGE=JSON.stringify(storage);
  return{command:process.execPath,args:[storage.program,"synchronize","--manifest",selection.manifest,...selection.packages.flatMap(name=>["--package",name])],cwd:root,environment:env};
}

/** ⚖️ Holds when the selected preparation child would only confirm its current receipt, so the launcher need not start it.
 * @see ./🛠️preparation/👁️witness/🟦️.ts */
export function cargoPreparationInvocationCurrentV1(storage:CargoPreparationStorageV1,root:string,request:CargoPreparationInvocationV1):boolean{
 const [,verb,flag,manifest,...rest]=request.args;if(verb!=="synchronize"||flag!=="--manifest"||!manifest||rest.length%2||rest.some((value,index)=>index%2===0?value!=="--package":!value))return false;
 return cargoPreparationWitnessHoldsV1(storage,root,manifest,rest.filter((_,index)=>index%2===1),request.environment);
}
/** 🛠️ Awaits the selected native workspace child under unchanged original control, unless its witnessed receipt still holds. */
export async function prepareCargoWorkspaceInvocation(storage:CargoPreparationStorageV1,root:string,args:readonly string[],cwd:string,environment:Readonly<Record<string,string|undefined>>,control:ResourceLeaseControl):Promise<void>{
 const select=():CargoPreparationInvocationV1|undefined=>profilePhaseV1("cargo.prepare.select",()=>cargoWorkspacePreparationInvocationV1(storage,root,args,cwd,environment));
 let request:CargoPreparationInvocationV1|undefined;try{request=select();}catch(error){if(!(await healCargoMembershipV1(root,args,cwd,environment,control)).length)throw error;request=select();}
 if(request)requireCargoMembersArrivedV1(root,request.args[3]!);
 if(!request||profilePhaseV1("cargo.prepare.witness",()=>cargoPreparationInvocationCurrentV1(storage,root,request!)))return;
 const closing=profilePhaseV1("cargo.prepare.close",()=>closePreparationV1({root,manifest:request!.args[3]!,packages:request!.args.slice(4).filter((_,index)=>index%2===1),environment:{...process.env,...environment},signal:control.signal}));
 if(closing.kind!=="closed"){
  await profilePhaseV1("cargo.prepare.heal",()=>healCargoMembershipV1(root,args,cwd,environment,control));
  await profilePhaseV1("cargo.prepare.lock",()=>refreshCargoLockBeforeAdmissionV1(root,args,cwd,environment,control));
 }
 const child="bun" in process.versions?{command:request.command,arguments:request.args,environment:request.environment,tool:"bun"}:routeRegisteredCommandV1("bun",request.args,request.cwd,request.environment);
 if(!("bun" in process.versions)&&child.tool!=="bun")throw Error("Registered Bun runtime required for Cargo owner preparation");
 const result=await profilePhaseV1("cargo.prepare.child",()=>captureOwnedCommandResultV1(child.command,child.arguments,request.cwd,{control,env:child.environment,output:{maximumBytes:16777216,maximumLines:65536}}));
 control.signal.throwIfAborted();
 if(result.status===0&&result.signal===null&&result.stderr)process.stderr.write(result.stderr);
 if(result.status!==0||result.signal!==null){
  const sourceEdit=readCargoPreparationSourceEditV1(result,root);if(sourceEdit)throw sourceEdit;
  const encoding=readOwnedCommandEncodingContextV1(result.stderr)||readOwnedCommandEncodingContextV1(result.stdout),program=readCargoPreparationProgramContextV1(result.stderr)||readCargoPreparationProgramContextV1(result.stdout);throw Error("Native Cargo owner preparation failed status="+result.status+" signal="+result.signal+(encoding?" encoding="+JSON.stringify(encoding):"")+(program?" preparation="+JSON.stringify(program):"")+": "+preparationDiagnosticV1(result.stderr||result.stdout));
 }
}

/** 🎯️ Reduces a selected workspace to what the built package depends on: its owner and whether the member patterns still admit it, so a peer adding, removing or reordering other members never moves it. A manifest that is the workspace owner itself (directory `.`) keeps every member, because it builds all of them.
 * @see ./🧬️schema/🎯️selection.json */
export function cargoWorkspaceClosureScopeV1(selected:CargoWorkspaceScope,directory:string):unknown{
 if(directory===".")return selected;
 const{members,exclude}=selected.contribution;
 return{directory:selected.directory,manifest:selected.manifest,lock:selected.lock,member:members.some(pattern=>new GlobV1(pattern).match(directory))&&!exclude.some(pattern=>new GlobV1(pattern).match(directory))};
}
export interface CargoWorkspaceSelectionViewV1{readonly scope:CargoWorkspaceScope;readonly control:ResourceLeaseControl;readonly inputs:readonly Readonly<{path:string;digest:string;bytes:number}>[];workspaceManifestText():string;recheck():Promise<void>}
const selectionLimits=Object.freeze({...selectionSchema.definitions.Protocol.const}),selectionTexts:Readonly<Record<string,string>>=Object.freeze({...selectionSchema.definitions.Texts.const});
const stampFieldsV1=["dev","ino","mode","kind","nlink","size","mtimeMs","ctimeMs","birthtimeMs"];
/** 🔬️ Names the stat facts of a workspace Source observation that differ between two observations. */
function stampDifferenceV1(before:string,after:string):string{try{const left:unknown=JSON.parse(before),right:unknown=JSON.parse(after);if(Array.isArray(left)&&Array.isArray(right))return stampFieldsV1.filter((_,index)=>left[index]!==right[index]).map(name=>{const index=stampFieldsV1.indexOf(name);return name+" "+String(left[index])+" -> "+String(right[index]);}).join(", ")||"no stat fact";return String(left)+" -> "+String(right);}catch{return "unreadable";}}
/** ♻️ Reuses actual workspace selection with bounded original Source reads and retained callback observations.
 * Captured Source drift leaves the selection loan before entering the bounded snapshot retry. */
export function withCargoWorkspaceSelectionV1<T>(root:string,manifest:string,control:ResourceLeaseControl,body:(view:CargoWorkspaceSelectionViewV1)=>Promise<T>):Promise<T>{return retryOnConcurrentEditV1("snapshot",()=>withCargoWorkspaceSelectionOnceV1(root,manifest,control,body),{signal:control?.signal,retryable:error=>error instanceof ConcurrentEditErrorV1});}
async function withCargoWorkspaceSelectionOnceV1<T>(root:string,manifest:string,control:ResourceLeaseControl,body:(view:CargoWorkspaceSelectionViewV1)=>Promise<T>):Promise<T>{
 requireIssuedResourceControlV1(control);root=requireMaterializedPathV1(root);requireMaterializedPathV1(resolve(root,manifest));if(typeof body!=="function")throw refuseWorkspacesV1("invalid","cargo.actual-bounded-workspace-selection-body-required");
 const texts=new Map<string,Buffer>(),observations=new Map<string,{operation:"state"|"presence";path:string;value:string}>();let bytes=0,published=0,live=true,accepting=true,pending=0,refusal:Promise<never>|undefined;
 const guard=(phase:ResourceLeaseControl)=>{if(!live)throw refuseWorkspacesV1("failed","cargo.original-cargo-workspace-selection-released");checkResourceLeaseControl(phase);},stamp=(value:ReturnType<typeof lstatSync>|boolean)=>{if(value===undefined)throw refuseWorkspacesV1("invalid","cargo.actual-cargo-workspace-source-observation-required");return JSON.stringify(typeof value==="boolean"?value:value.isDirectory()?[String(value.dev),String(value.ino),String(value.mode),"directory"]:[value.isFile()?"file":value.isSymbolicLink()?"symlink":"other"]);},advance=async(phase:ResourceLeaseControl)=>{const now=Date.now();if(now-published>=250){published=now;await phase.publish({resource:"cargo:workspace-selection",mode:"shared",elapsedMs:0});}await phase.yieldContinuation();guard(phase);};
 const read=async(path:string,phase:ResourceLeaseControl)=>{
  guard(phase);const previous=texts.get(path);if(!previous&&texts.size>=selectionLimits.maximumDocuments)throw refuseWorkspacesV1("invalid","cargo.cargo-workspace-source-document-capacity-exceeded");
  const value=await readPhysicalCargoSourceV1(path,{version:1,root,expectedBytes:previous?.length??null,maximumBytes:Math.min(selectionLimits.maximumManifestBytes,selectionLimits.maximumAggregateBytes-bytes+(previous?.length??0)),remainingFiles:1},phase).catch(error=>{
   if(previous&&isRepoErrorV1(error)&&error.key==="process.source.read-extent-mismatched")throw concurrentEditV1("length",path,"Original Cargo workspace Source length changed","snapshot");
   throw error;
  });
  guard(phase);if(!value)throw concurrentEditV1("vanished",path,"Original Cargo workspace Source disappeared","snapshot");const result=Buffer.from(value);if(previous&&!previous.equals(result))throw concurrentEditV1("bytes",path,"Original Cargo workspace Source changed","snapshot");if(!previous){texts.set(path,result);bytes+=result.length;}return result;
 };
 const observe=(step:CargoPhysicalOperationV1)=>{if(step.operation!=="state"&&step.operation!=="presence")throw refuseWorkspacesV1("invalid","cargo.closed-cargo-workspace-selection-observation-required");requireMaterializedPathV1(step.path);const value=operate(step),key=step.operation+":"+step.path,identity=stamp(value),previous=observations.get(key);if(previous&&previous.value!==identity){if(!texts.has(step.path))throw concurrentEditV1("identity",step.path,"Original Cargo workspace topology changed ("+stampDifferenceV1(previous.value,identity)+")","snapshot");observations.set(key,{...previous,value:identity});}if(!previous){if(observations.size>=selectionLimits.maximumObservations)throw refuseWorkspacesV1("invalid","cargo.cargo-workspace-source-observation-capacity-exceeded");observations.set(key,{operation:step.operation,path:step.path,value:identity});}return value;};
 const recheck=async(phase:ResourceLeaseControl)=>{guard(phase);for(const row of observations.values()){guard(phase);observe({...row,root});await advance(phase);}for(const path of texts.keys()){await read(path,phase);await advance(phase);}};
 const select=async(phase:ResourceLeaseControl):Promise<CargoWorkspaceScope>=>{
  const plan=selectPlan(root,manifest,function*(path){const full=yield* physicalPlan(root,path);return object(runtimeParseTomlV1(yield{operation:"text",path:full,root}));},new Map());let step=plan.next();let selected:CargoWorkspaceScope;
  try{while(!step.done){guard(phase);const operation=step.value;const value=operation.operation==="text"?new TextDecoder("utf-8",{fatal:true}).decode(await read(operation.path,phase)):observe(operation);await advance(phase);step=plan.next(value);}selected=step.value;}finally{plan.return(undefined as never);}
  return selected;
 };
 const decode=(value:Buffer)=>new TextDecoder("utf-8",{fatal:true}).decode(value);
 const project=(selected:CargoWorkspaceScope):string=>{const value=texts.get(resolve(root,selected.manifest));if(!value)throw refuseWorkspacesV1("invalid","cargo.captured-selected-cargo-workspace-source-required");const document=object(runtimeParseTomlV1(decode(value)));return JSON.stringify([cargoWorkspaceClosureScopeV1(selected,slash(relative(resolve(root,selected.directory),dirname(resolve(root,manifest))))||"."),document.profile??null,document.workspace?.metadata??null]);};
 let baseline="",chain:Promise<unknown>=Promise.resolve(),adoptions=0;
 const adopt=async(phase:ResourceLeaseControl,change:ConcurrentEditErrorV1):Promise<void>=>{
  const saved={texts:new Map(texts),observations:new Map(observations),bytes};let current=false;
  const restore=()=>{texts.clear();observations.clear();for(const[key,value]of saved.texts)texts.set(key,value);for(const[key,value]of saved.observations)observations.set(key,value);bytes=saved.bytes;};
  try{await retryOnConcurrentEditV1("snapshot",async()=>{texts.clear();observations.clear();bytes=0;current=project(await select(phase))===baseline;},{signal:phase.signal,retryable:error=>error instanceof ConcurrentEditErrorV1});}
  catch(error){restore();if(error instanceof ConcurrentEditErrorV1)throw change;throw error;}
  if(!current){restore();throw change;}
  if(++adoptions===1)for(const language of churnLanguagesV1())try{process.stderr.write(selectionTexts[language]!.replace("{path}",()=>change.path).replace("{attempts}",()=>String(adoptions))+"\n");}catch{}
 };
 let replayChange:ConcurrentEditErrorV1|undefined;
 const settle=async(phase:ResourceLeaseControl):Promise<void>=>{try{await recheck(phase);}catch(error){if(!(error instanceof ConcurrentEditErrorV1))throw error;await adopt(phase,error);}};
 try{const result=await withRequestedIssuedResourceControlV1(control,0,async phase=>{
  const selected=await select(phase);baseline=project(selected);const ownerText=decode(texts.get(resolve(root,selected.manifest))!);
  const scope=Object.freeze({...selected,contribution:Object.freeze({...selected.contribution,members:Object.freeze([...selected.contribution.members]),exclude:Object.freeze([...selected.contribution.exclude])}),memberManifests:Object.freeze([...selected.memberManifests])}),inputs=Object.freeze([...texts].map(([path,value])=>Object.freeze({path:slash(relative(root,path)),digest:createHash("sha256").update(value).digest("hex"),bytes:value.length})));
  const replay=():Promise<void>=>{
   if(!live||!accepting)return Promise.reject(refuseWorkspacesV1("failed","cargo.original-cargo-workspace-selection-released"));
   if(pending>=selectionLimits.maximumPending){refusal??=withIssuedResourceOperationV1(phase,async()=>{throw refuseWorkspacesV1("invalid","cargo.cargo-workspace-pending-source-recheck-capacity-exceeded");});return refusal;}
   pending++;
   let task:Promise<void>;
   try{task=withIssuedResourceOperationV1(phase,async()=>{
    const run=chain.then(()=>settle(phase));chain=run.catch(()=>undefined);
    try{await run;}catch(error){if(!(error instanceof ConcurrentEditErrorV1))throw error;replayChange??=error;}
    return replayChange;
   }).then(change=>{if(change)throw change;});}catch(error){pending--;return Promise.reject(error);}
   void task.then(()=>{pending--;},()=>{pending--;});
   return task;
  };
  const workspaceManifestText=()=>{guard(phase);if(!accepting)throw refuseWorkspacesV1("failed","cargo.original-cargo-workspace-selection-released");return ownerText;};
  try{return{kind:"current"as const,value:await body(Object.freeze({scope,control:phase,inputs,workspaceManifestText,recheck:replay}))};}
  catch(error){if(replayChange===undefined||error!==replayChange)throw error;return{kind:"changed"as const,change:replayChange};}
  finally{accepting=false;}
 });
 if(result.kind==="changed")throw result.change;
 if(replayChange)throw replayChange;
 await settle(control);return result.value;}finally{accepting=false;live=false;}
}
