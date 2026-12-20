import {CargoMembershipStaleV1} from "../🧭️membership/📋️drift/🟦️.ts";
import batchSchema from "./📸️batch/🧬️schema/🔣️.json" with {type:"json"};
import {requireIssuedResourceControlRefinementV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {concurrentEditV1} from "../../../../../../../🔨️modules/📁️filesystem/🧾️observation/🔁️churn/🟦️.ts";
import{physicalSourceOriginV1,type PhysicalSourceModuleMetaV1}from"../../../🏗️build/📥️inputs/🔏️revision/🟨️.mjs";
import {parseCargoPreparationStorageV1,type CargoPreparationStorageV1} from "./📦️storage/🟦️.ts";
import {randomBytes,createHash} from "node:crypto";
import {mkdirSync,readFileSync,rmSync,lstatSync,writeFileSync,renameSync,existsSync} from "node:fs";
import synchronizationSchema from "./🧾️synchronization/🧬️schema/🔣️.json" with { type: "json" };
import {fileURLToPath} from "node:url";
import {isAbsolute,join,relative,resolve,sep} from "node:path";
import {acquireQueuedResourceLease,acquireResourceLease,type ResourceLeaseControl} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import { closePreparationV1 } from "../../../🏗️build/🦀️cargo-closure/🛠️preparation/🟦️.ts";
import { cargoWorkspaceForManifest, cargoWorkspaceMembers, prepareCargoOwnersControlledV1, publishSelectedCargoWorkspaceMembershipV1, parseCargoPreparationSelectionV1 } from "../🟦️.ts";
import { type CargoPreparationControlV1 } from "./🎛️control/🟦️.ts";
import {cargoPreparationInputV1,assertCargoPreparationObservationCurrentV1,requireRetainedCargoPreparationBridgeV1,type CargoPreparationObservationV1,type CargoPreparationInputV1,type RetainedCargoPreparationBridgeV1} from "./🧾️custody/🟦️.ts";
import {assertCargoPreparedLockV1,cargoPreparationReplanPolicyV1,CargoPreparationManifestChangedV1} from "./🔁️replan/🟦️.ts";
import {cargoPhysicalObservationsHoldV1,readCargoListingSnapshotV1,seedCargoPriorListingsV1,writeCargoListingSnapshotV1,cargoPreparationCompilerEnvironmentV1,cargoPreparationGlobalConfigurationV1,cargoPreparationRecordPathsV1,cargoToolStampV1,writeCargoPreparationWitnessV1,type CargoPhysicalObservationV1,type CargoPhysicalObservationsV1} from "./👁️witness/🟦️.ts";

import {fetchRetainedCargoLockV1} from "./🔒️locked/🟦️.ts";
import {cargoRecipeMemoStoreV1} from "./🧾️recipe-memo/🟦️.ts";
import {assertCargoPreparationCutInputsV1,assertCargoPreparationCutObservationsV1} from "./🧾️custody/📸️cut/🟦️.ts";
import { refuseWorkspacesV1, sayWorkspacesV1 } from "../../📖️texts/🟦️.ts";

/** 🔒️ A fresh held batch requires the whole workspace lock, not a selected closure. */
export function cargoPreparationUsesClosureV1(retained:boolean,held:boolean):boolean{return !retained&&!held;}
type RetainedCargoPreparationScopeV1=ReturnType<typeof requireRetainedCargoPreparationBridgeV1>&Readonly<{bridge:RetainedCargoPreparationBridgeV1}>;
export type CargoDependencyPairRunnerV1=(args:string[],cwd:string,signal:AbortSignal)=>Promise<void>;
/** 🔎️ Receives bounded identity acquisition separately from the unchanged update and fetch pair. */
export type CargoDependencyIdentityV1=(root:string,signal:AbortSignal)=>Promise<string>;
const sha=(path:string):string=>{const info=lstatSync(path);if(info.isSymbolicLink()||!info.isFile())throw Error("Preparation source must be a physical file");return createHash("sha256").update(readFileSync(path)).digest("hex");};

function requirePreparedCargoSources(sources: readonly { path: string; sha256: string }[]): void {
  for (const source of sources) {
    let current: string;
    try {
      current = sha(source.path);
    } catch (error) {
      if (error instanceof Error && "code" in error && error.code === "ENOENT") {
        throw concurrentEditV1("vanished", source.path, "Prepared source disappeared", "build");
      }
      throw error;
    }
    if (current !== source.sha256) throw concurrentEditV1("bytes", source.path, "Prepared source changed", "build");
  }
}

declare const heldPreparationBrand:unique symbol;
export type HeldCargoPreparationV1=Readonly<{readonly [heldPreparationBrand]:true}>;
type HeldPreparationScopeV1=Readonly<{control:ResourceLeaseControl;root:string;retainedSourceRoot?:string;manifest:string;packages:readonly string[];recipes:readonly CargoPreparationObservationV1[];lock:CargoPreparationInputV1;inputs:readonly CargoPreparationInputV1[];observations:readonly CargoPhysicalObservationV1[]}>;
const heldPreparationsV1=new WeakMap<object,HeldPreparationScopeV1>();
const heldPreparationChecksV1=new WeakMap<object,()=>Promise<void>>();
class CargoBatchInvalidatedV1 extends Error{readonly change: CargoPreparationManifestChangedV1;
constructor(change:CargoPreparationManifestChangedV1){super(change.message); this.change=change;}}
/** 🪪️ Requires the exact live preparation lease and its issued control refinement. */
export function requireHeldCargoPreparationV1(value:unknown,control:ResourceLeaseControl):Omit<HeldPreparationScopeV1,"control">{
 if(!value||typeof value!=="object")throw Error("Live held Cargo preparation required");const scope=heldPreparationsV1.get(value);if(!scope)throw Error("Live held Cargo preparation required");requireIssuedResourceControlRefinementV1(scope.control,control);return structuredClone({root:scope.root,...scope.retainedSourceRoot?{retainedSourceRoot:scope.retainedSourceRoot}:{},manifest:scope.manifest,packages:scope.packages,recipes:scope.recipes,lock:scope.lock,inputs:scope.inputs,observations:scope.observations});
}

declare const batchBrand:unique symbol;
export type CargoPreparationBatchV1=Readonly<{readonly [batchBrand]:true}>;
type BatchScope={control:ResourceLeaseControl;root:string;selections:readonly Readonly<{manifest:string;packages:readonly string[]}>[];members:readonly HeldCargoPreparationV1[];complete:boolean;active:boolean;bridge?:RetainedCargoPreparationBridgeV1;recipes:Map<string,CargoPreparationObservationV1>};
const preparationBatches=new WeakMap<object,BatchScope>();
/** 🔎️ Borrows only an observation published by the exact live retained batch. */
export function retainedCargoRecipeMemoLookupV1(batch:CargoPreparationBatchV1,bridge:RetainedCargoPreparationBridgeV1,root:string,control:ResourceLeaseControl,key:string):CargoPreparationObservationV1|undefined{const scope=preparationBatches.get(batch);if(!scope?.active||scope.complete||scope.bridge!==bridge||scope.root!==root)throw refuseWorkspacesV1("invalid","cargo.exact-live-retained-cargo-batch-required");requireIssuedResourceControlRefinementV1(scope.control,control);requireRetainedCargoPreparationBridgeV1(bridge,control);const value=scope.recipes.get(key);return value&&structuredClone(value);}
/** 🪪️ Checks that the pending batch owns exactly the supplied live preparation scopes. */
export function requirePendingCargoPreparationBatchV1(value:unknown,held:readonly HeldCargoPreparationV1[],control:ResourceLeaseControl):void{if(!value||typeof value!=="object")throw Error("Actual pending preparation batch required");const scope=preparationBatches.get(value);if(!scope||!scope.active||scope.complete||scope.members.length!==held.length||scope.members.some((item,index)=>item!==held[index]))throw Error("Exact pending preparation batch required");requireIssuedResourceControlRefinementV1(scope.control,control);for(const item of held)requireHeldCargoPreparationV1(item,control);}
/** 🔎️ Rechecks each original held preparation while retaining exact batch and control custody. */
export async function recheckPendingCargoPreparationBatchV1(batch:CargoPreparationBatchV1,held:readonly HeldCargoPreparationV1[],control:ResourceLeaseControl):Promise<void>{
 requirePendingCargoPreparationBatchV1(batch,held,control);
 for(const token of held){const check=heldPreparationChecksV1.get(token);if(!check)throw Error("Live held Cargo preparation check required");await check();requirePendingCargoPreparationBatchV1(batch,held,control);}
}
/** ✅️ Requires a completed batch after its exclusive lease was retired. */
export function requireCompletedCargoPreparationBatchV1(value:unknown,control:ResourceLeaseControl){if(!value||typeof value!=="object")throw Error("Completed preparation batch required");const scope=preparationBatches.get(value);if(!scope?.complete)throw Error("Completed preparation batch required");requireIssuedResourceControlRefinementV1(scope.control,control);return structuredClone({root:scope.root,selections:scope.selections});}

/** 🔗️ Replans pre-command manifest edits, then owns update and locked fetch under original exclusive custody. Every run plans, hashes and confirms its receipt under the shared lease, so concurrent runs overlap; only a pass that must run a recipe, write a membership or renew the receipt takes the exclusive lease, and a renewal does not plan again there: it re-verifies the inputs it planned, finds the receipt a peer renewed meanwhile or runs update and locked fetch alone, so the exclusive section is the mutation, not the planning. The lease belongs to the workspace the selection names, so builds of different workspaces never queue behind each other; only a pass that must run a recipe takes the lease of the whole checkout (a recipe writes sources other workspaces read), and a recipe whose custody is still current (its inputs and outputs hash as its remembered observation says) is not run at all, so an unchanged workspace needs the shared lease only.
 * @see ./🧾️recipe-memo/🟦️.ts A launcher gets a witness of the held receipt when the identity names its tool files.
 * @see ./👁️witness/🟦️.ts */
export async function withPreparedCargoDependencyPairV1(storage:CargoPreparationStorageV1,root:string,manifest:string,control:ResourceLeaseControl,runner:CargoDependencyPairRunnerV1,identity:CargoDependencyIdentityV1,preparation:CargoPreparationControlV1,sourcePaths:readonly string[]=[],packages:readonly string[]=[],toolInputs:readonly string[]=[],onPrepared?:(recipes:readonly CargoPreparationObservationV1[],held:HeldCargoPreparationV1)=>Promise<void>):Promise<void> {
 if(onPrepared)return preparedPair(storage,root,manifest,control,runner,identity,preparation,sourcePaths,packages,toolInputs,"exclusive",undefined,onPrepared);
 let commit:CargoPreparationCommitV1|undefined,lock:CargoPreparationLockV1=existsSync(cargoPreparationRecordPathsV1(storage,root,manifest,packages).receipt+recipeMarkerV1)?"repository":"workspace";
 if(lock==="workspace")try{return await preparedPair(storage,root,manifest,control,runner,identity,preparation,sourcePaths,packages,toolInputs,"shared",undefined,undefined,false,undefined,undefined,lock);}catch(error){if(!(error instanceof CargoPreparationExclusiveV1))throw error;commit=error.commit;if(error.repository)lock="repository";}
 for(;;)try{return await preparedPair(storage,root,manifest,control,runner,identity,preparation,sourcePaths,packages,toolInputs,"exclusive",commit,undefined,false,undefined,undefined,lock);}catch(error){if(!(error instanceof CargoPreparationExclusiveV1)||!error.repository||lock==="repository")throw error;lock="repository";commit=undefined;}
}
/** 🔒️ How far the custody of one preparation reaches: the workspace it selects (its lockfile and membership) under the shared custody of the checkout, so builds of different workspaces proceed together, or the whole checkout exclusively (a recipe writes sources other workspaces read, and a retained batch holds every selection, so both exclude every other preparation). */
export type CargoPreparationLockV1="workspace"|"repository";
/** 🪪️ Names a lease resource of one preparation: the whole checkout, or the workspace that owns `manifest` (the repository workspace included; a manifest that cannot be read names the whole checkout, the conservative custody). A workspace pass takes the checkout shared first and its workspace second, so a holder that waits for its workspace holds only a shared lease, which the lease order never counts as a hold-and-wait.
 * @see ./🧪️tests/🔒️workspace-lease/🟦️.ts */
export function cargoPreparationResourceV1(root:string,manifest:string,lock:CargoPreparationLockV1):string{
 if(lock==="repository")return "cargo-preparation:"+root;
 try{return "cargo-preparation:"+root+":"+cargoWorkspaceForManifest(root,manifest).manifest;}catch{return "cargo-preparation:"+root;}
}

/** 📚️ Holds the custody of every selected workspace across every selected preparation and its final callback (see `acquireCargoBatchLeasesV1`); a recipe that must write the shared tree restarts the batch under the whole checkout, a retained batch never does because its recipes write only its private overlay. */
export async function withPreparedCargoDependencyBatchV1<T>(storage:CargoPreparationStorageV1,root:string,selections:readonly Readonly<{manifest:string;packages:readonly string[]}>[],control:ResourceLeaseControl,runner:CargoDependencyPairRunnerV1,identity:CargoDependencyIdentityV1,preparation:CargoPreparationControlV1,body:(held:readonly HeldCargoPreparationV1[],batch:CargoPreparationBatchV1)=>Promise<T>,bridge?:RetainedCargoPreparationBridgeV1):Promise<T>{
 const retained=bridge===undefined?undefined:{...requireRetainedCargoPreparationBridgeV1(bridge,control),bridge};
 if(retained?.overlayRoot!==undefined&&retained.overlayRoot!==root)throw Error("Exact retained Cargo preparation root required");
 parseCargoPreparationStorageV1(storage);if(preparation.signal!==control.signal||!Array.isArray(selections)||!selections.length||selections.length>batchSchema.properties.maximumSelections.const||typeof body!=="function")throw refuseWorkspacesV1("invalid","cargo.bounded-actual-cargo-preparation-batch-required");
 const rows=selections.map(row=>parseCargoPreparationSelectionV1(row)),keys=rows.map(row=>JSON.stringify([row.manifest,[...row.packages].sort()]));retained?.selection(rows);if(new Set(keys).size!==keys.length)throw refuseWorkspacesV1("invalid","cargo.distinct-cargo-preparation-selections-required");
 const attempt=async(lock:CargoPreparationLockV1):Promise<T>=>{const lease={release:await acquireCargoBatchLeasesV1(storage,root,rows,lock,control)};let result:T|undefined,done=false;const batch=Object.freeze({}) as CargoPreparationBatchV1,scope:BatchScope={control,root,selections:rows,members:[],complete:false,active:true,bridge,recipes:new Map()};preparationBatches.set(batch,scope);
 try{const visit=async(index:number,held:readonly HeldCargoPreparationV1[]):Promise<void>=>{if(index===rows.length){for(const token of held){const check=heldPreparationChecksV1.get(token);if(!check)throw refuseWorkspacesV1("invalid","cargo.live-held-cargo-preparation-check-required");try{await check();}catch(error){if(error instanceof CargoPreparationManifestChangedV1)throw new CargoBatchInvalidatedV1(error);throw error;}}scope.members=Object.freeze([...held]);result=await body(scope.members,batch);done=true;return;}const row=rows[index]!;await preparedPair(storage,root,row.manifest,control,runner,identity,preparation,[],row.packages,[],"exclusive",undefined,async(_recipes,token)=>visit(index+1,[...held,token]),true,retained,batch,lock);};for(let attempt=1;;attempt++){scope.recipes.clear();try{await visit(0,[]);break;}catch(error){control.signal.throwIfAborted();if(!(error instanceof CargoBatchInvalidatedV1))throw error;if(attempt>=cargoPreparationReplanPolicyV1.maximumAttempts)throw error.change;sayWorkspacesV1("cargo.cargo-preparation-batch-replan",{attempt:String(attempt),message:String(error.change.message)},"error");await control.publish({resource:`cargo-preparation-batch-replan:${root}:${attempt}`,mode:"exclusive",elapsedMs:0});await control.yieldContinuation();}}if(!done)throw refuseWorkspacesV1("invalid","cargo.cargo-preparation-batch-did-not-settle");}catch(error){preparationBatches.delete(batch);throw error;}finally{scope.active=false;scope.recipes.clear();try{await retained?.releaseRecipes();}catch(error){preparationBatches.delete(batch);throw error;}finally{try{lease.release();}catch(error){preparationBatches.delete(batch);throw error;}}}scope.complete=true;return result as T;};
 let lock:CargoPreparationLockV1="workspace";
 for(;;)try{return await attempt(lock);}catch(error){if(!(error instanceof CargoPreparationExclusiveV1)||!error.repository||lock==="repository")throw error;lock="repository";}
}
/** 🔐️ Holds the custody of a batch: the checkout shared and, exclusively, every workspace its selections name (taken all or none by non-blocking tries, so a batch never waits while it holds a workspace), or the whole checkout exclusively when a recipe that writes the shared tree must run. */
async function acquireCargoBatchLeasesV1(storage:CargoPreparationStorageV1,root:string,rows:readonly Readonly<{manifest:string}>[],lock:CargoPreparationLockV1,control:ResourceLeaseControl):Promise<()=>void>{
 const directory=storage.leaseDirectory,signal=control.signal,owner=()=>randomBytes(16).toString("base64url"),held:{release():void}[]=[],release=()=>{for(const lease of held.splice(0).reverse())lease.release();};
 try{
  if(lock==="repository"){held.push(await acquireQueuedResourceLease({directory,resource:cargoPreparationResourceV1(root,rows[0]!.manifest,"repository"),mode:"exclusive",owner:owner(),signal,control}));return release;}
  held.push(await acquireQueuedResourceLease({directory,resource:cargoPreparationResourceV1(root,rows[0]!.manifest,"repository"),mode:"shared",owner:owner(),signal,control}));
  const resources=[...new Set(rows.map(row=>cargoPreparationResourceV1(root,row.manifest,"workspace")))].sort();
  for(;;){
   const taken:{release():void}[]=[];let blocked:string|undefined;
   try{for(const resource of resources){try{taken.push(await acquireResourceLease({directory,resource,mode:"exclusive",signal,control,timeoutMs:0}));}catch(error){if(!/timed out/iu.test(String((error as Error)?.message)))throw error;blocked=resource;break;}}}catch(error){for(const lease of taken)lease.release();throw error;}
   if(blocked===undefined){held.push(...taken);return release;}
   for(const lease of taken.reverse())lease.release();
   (await acquireQueuedResourceLease({directory,resource:blocked,mode:"exclusive",owner:owner(),signal,control})).release();
  }
 }catch(error){release();throw error;}
}

/** 🏷️ Names the hint beside a receipt that the last exclusive pass of its selection ran recipes. */
const recipeMarkerV1=".recipes";
/** 🏷️ Remembers beside the receipt whether the last exclusive pass of a selection ran recipes, so the next run goes straight to the exclusive lease instead of running them under the shared lease first; a hint that cannot be written only costs one shared pass. */
function markCargoPreparationRecipesV1(receiptPath:string,recipes:boolean):void{try{if(recipes)writeFileSync(receiptPath+recipeMarkerV1,"1");else rmSync(receiptPath+recipeMarkerV1,{force:true});}catch{}}
/** 🪜️ Finishes a planned renewal under the exclusive lease in the directory of that pass: it verifies the planned inputs still hold (else it throws the replan signal and the exclusive pass plans again), accepts a receipt a peer wrote meanwhile or runs update and locked fetch. */
type CargoPreparationCommitV1=(directory:string)=>Promise<void>;
/** 🚧️ Signals that a shared pass found work only the exclusive holder may do: a recipe to run (`repository`: it needs the custody of the whole checkout), a membership to write, or a receipt to renew (then it carries the planned renewal). */
class CargoPreparationExclusiveV1 extends Error{readonly commit?:CargoPreparationCommitV1;readonly repository:boolean;constructor(commit?:CargoPreparationCommitV1,repository:boolean=false){super("Cargo preparation needs the exclusive lease");this.commit=commit;this.repository=repository;}}
async function preparedPair(storage:CargoPreparationStorageV1,root:string,manifest:string,control:ResourceLeaseControl,runner:CargoDependencyPairRunnerV1,identity:CargoDependencyIdentityV1,preparation:CargoPreparationControlV1,sourcePaths:readonly string[],packages:readonly string[],toolInputs:readonly string[],mode:"shared"|"exclusive",commit?:CargoPreparationCommitV1,onPrepared?:(recipes:readonly CargoPreparationObservationV1[],held:HeldCargoPreparationV1)=>Promise<void>,prelocked=false,retained?:RetainedCargoPreparationScopeV1,batch?:CargoPreparationBatchV1,lock:CargoPreparationLockV1="repository"):Promise<void> {
 const signal=control.signal,started=performance.now(),check=():void=>{signal.throwIfAborted();const remaining=control.remainingMilliseconds();if(remaining===null||!Number.isFinite(remaining)||remaining<=0)throw refuseWorkspacesV1("failed","cargo.original-cargo-preparation-deadline-exhausted");};
 check();await retained?.recheck();if(preparation.signal!==signal)throw refuseWorkspacesV1("invalid","cargo.original-paired-cargo-preparation-signal-required");parseCargoPreparationStorageV1(storage);parseCargoPreparationSelectionV1({manifest,packages});const resource=cargoPreparationResourceV1(root,manifest,lock);await control.publish({resource,mode,elapsedMs:performance.now()-started});check();await control.yieldContinuation();check();const directory=join(storage.directory,randomBytes(16).toString("base64url")),leases:{release():void}[]=[],take=async(name:string,kind:"shared"|"exclusive")=>{leases.push(await acquireQueuedResourceLease({directory:storage.leaseDirectory,resource:name,mode:kind,owner:randomBytes(16).toString("base64url"),signal,control}));};
 if(!prelocked)try{if(lock==="workspace")await take(cargoPreparationResourceV1(root,manifest,"repository"),"shared");await take(resource,mode);}catch(error){for(const held of leases.reverse())held.release();throw error;}
 try {
 mkdirSync(directory,{recursive:true});if(commit){try{await commit(directory);return;}catch(error){signal.throwIfAborted();if(!(error instanceof CargoPreparationManifestChangedV1))throw error;}}
 const sources=[...new Set([fileURLToPath(physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL)),fileURLToPath(new URL("../🟦️.ts",physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL))),fileURLToPath(new URL("./📜️script.ts",physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL))),fileURLToPath(new URL("./🧾️custody/🟦️.ts",physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL))),fileURLToPath(new URL("./🧾️custody/🧬️schema/🔣️.json",physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL))),fileURLToPath(new URL("./🧾️synchronization/🧬️schema/🔣️.json",physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL))),fileURLToPath(new URL("./🔁️replan/🟦️.ts",physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL))),fileURLToPath(new URL("./🔁️replan/🧬️schema/🔣️.json",physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL))),fileURLToPath(new URL("../🧬️schema/🏃️invocation/🔣️.json",physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL))),fileURLToPath(new URL("../🧬️schema/🛠️preparation/🔣️.json",physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL))),...sourcePaths])].map(path=>({path,sha256:sha(path)}));
 const priors=retained?undefined:readCargoListingSnapshotV1(storage,root);
 for(let attempt=1;;attempt++){
 let exposed=false;
 try{
 check();requirePreparedCargoSources(sources);
 const observations:CargoPhysicalObservationsV1=new Map();if(priors)seedCargoPriorListingsV1(observations,priors);const scope=cargoWorkspaceForManifest(root,manifest,observations);
 const recipesNeedRepository=mode==="shared"||lock==="workspace"&&!retained,memoStore=retained?undefined:cargoRecipeMemoStoreV1(storage,root,directory),prepared=await prepareCargoOwnersControlledV1(root,scope,preparation,packages,directory,observations,recipesNeedRepository?()=>{throw new CargoPreparationExclusiveV1(undefined,true);}:undefined,retained?.bridge,batch,memoStore),scopes=prepared.owners.map(owner=>cargoWorkspaceForManifest(root,owner==="."?"Cargo.toml":owner+"/Cargo.toml",observations));check();if(mode==="shared"&&prepared.ran)throw new CargoPreparationExclusiveV1(undefined,true);const closing=cargoPreparationUsesClosureV1(retained!==undefined,batch!==undefined)?closePreparationV1({root,manifest:scope.manifest,packages,environment:process.env,signal}):undefined,closed=closing?.kind==="closed"?closing:undefined;const membership=cargoWorkspaceForManifest(root,scope.manifest),published=prepared.recipes.some(recipe=>recipe.outputs.some(output=>resolve(output.path)===resolve(root,membership.manifest)));if(closed){}else if(published||retained){try{publishSelectedCargoWorkspaceMembershipV1(root,membership,"check",scopes);}catch(error){if(error instanceof Error&&error.message===`Cargo source membership is stale: ${membership.manifest}`)throw refuseWorkspacesV1("failed","cargo.prepared-output-membership-conflict",{manifest:String(membership.manifest),detail:error instanceof CargoMembershipStaleV1?JSON.stringify(error.detail):"{}"},{cause:error});throw error;}}else{try{publishSelectedCargoWorkspaceMembershipV1(root,membership,mode==="shared"?"check":"write",scopes);}catch(error){if(mode==="shared"&&error instanceof Error&&error.message===`Cargo source membership is stale: ${membership.manifest}`)throw new CargoPreparationExclusiveV1();throw error;}}
 const ownerRoster=JSON.stringify(scopes.map(scope=>scope.manifest)),members=prepared.owners.map(owner=>{const scope=scopes.find(scope=>scope.directory===owner);if(!scope)throw refuseWorkspacesV1("failed","cargo.prepared-workspace-disappeared");return{owner,roster:JSON.stringify(prepared.inventories[owner]??(closed?closed.manifests.map(manifest=>({manifest})):cargoWorkspaceMembers(root,scope,observations)))};}),inputs=[...new Set([...prepared.manifests,...members.flatMap(member=>(JSON.parse(member.roster) as {manifest:string}[]).map(pkg=>pkg.manifest))])].map(path=>cargoPreparationInputV1(root,resolve(root,path),"file"));
 const configuration=[".cargo/config",".cargo/config.toml","rust-toolchain","rust-toolchain.toml"].flatMap(name=>[resolve(root,name),resolve(root,scope.directory,name)]).map(path=>cargoPreparationInputV1(root,path,"file"));
 const current=async():Promise<void>=>{check();requirePreparedCargoSources(sources);for(const input of inputs)if(cargoPreparationInputV1(root,input.path,input.kind).sha256!==input.sha256)throw new CargoPreparationManifestChangedV1(`Prepared manifest changed: ${input.path}`);for(const input of configuration)if(cargoPreparationInputV1(root,input.path,input.kind).sha256!==input.sha256)throw new CargoPreparationManifestChangedV1(`Prepared configuration changed: ${input.path}`);const currentScopes=scopes.map(scope=>cargoWorkspaceForManifest(root,scope.manifest));if(JSON.stringify(currentScopes.map(scope=>scope.manifest))!==ownerRoster)throw new CargoPreparationManifestChangedV1("Prepared workspace roster changed");for(const member of members)if(!currentScopes.some(scope=>scope.directory===member.owner))throw new CargoPreparationManifestChangedV1("Prepared member roster changed");if(!cargoPhysicalObservationsHoldV1(root,[...observations.values()]))throw new CargoPreparationManifestChangedV1("Prepared member roster changed");for(const recipe of prepared.recipes)await assertCargoPreparationObservationCurrentV1(recipe,preparation,retained?.bridge);check();};
 await current();if(!retained)writeCargoListingSnapshotV1(storage,root,directory,observations);
 const tool=retained?undefined:await identity(root,signal);await current();if(!retained&&!tool?.trim())throw refuseWorkspacesV1("failed","cargo.cargo-tool-identity-unavailable");
 const hashed={sources,inputs,ownerRoster,members,...closed?{closure:closed.digest}:{},...batch?{heldWorkspace:true}:{},recipes:prepared.recipes,configuration,globalConfiguration:cargoPreparationGlobalConfigurationV1(process.env),tool,compilerEnvironment:cargoPreparationCompilerEnvironmentV1(process.env)};
 const inputsSha256=createHash("sha256").update(JSON.stringify(hashed)).digest("hex"),receiptPath=cargoPreparationRecordPathsV1(storage,root,manifest,packages).receipt;
 if(mode==="exclusive"&&!retained)markCargoPreparationRecipesV1(receiptPath,prepared.ran>0);
 const settle=async(directory:string,exclusive:boolean):Promise<void>=>{
 const lockBefore=cargoPreparationInputV1(root,resolve(root,scope.lock),"file"),witness=(lockSha256:string):void=>{if(toolInputs.length&&!prepared.recipes.length)writeCargoPreparationWitnessV1(storage,root,manifest,packages,directory,{version:1,receipt:{inputsSha256,lockSha256},lock:resolve(root,scope.lock),hashed,observations:[...observations.values()],tools:toolInputs.map(cargoToolStampV1)});};
 if(existsSync(receiptPath)){
  let receipt:unknown;try{receipt=JSON.parse(readFileSync(receiptPath,"utf8"));}catch{}
  const row=receipt as Record<string,unknown>|undefined,hash=synchronizationSchema.properties.inputsSha256.pattern;
  if(row&&Object.keys(row).sort().join(",")==="inputsSha256,lockSha256,version"&&row.version===1&&typeof row.inputsSha256==="string"&&typeof row.lockSha256==="string"&&new RegExp(hash).test(row.inputsSha256)&&new RegExp(hash).test(row.lockSha256)&&row.inputsSha256===inputsSha256&&row.lockSha256===lockBefore.sha256){witness(row.lockSha256);return;}
 }
 if(!exclusive)throw new CargoPreparationExclusiveV1(async next=>{await current();await settle(next,true);});
 const run=async(args:string[]):Promise<void>=>{try{await runner(args,root,signal);}catch(error){signal.throwIfAborted();await current();throw error;}};if(!closed){await run(["update","--workspace","--manifest-path",manifest]);await current();}const lock=cargoPreparationInputV1(root,resolve(root,scope.lock),"file");if(!lock.sha256)throw refuseWorkspacesV1("invalid","cargo.prepared-update-did-not-publish-a-lock");await run(["fetch","--locked","--manifest-path",closed?.target??manifest]);await current();assertCargoPreparedLockV1(lock.path,lock.sha256,cargoPreparationInputV1(root,lock.path,"file").sha256);
 const temporary=join(directory,"synchronization.json");writeFileSync(temporary,JSON.stringify({version:1,inputsSha256,lockSha256:lock.sha256}));renameSync(temporary,receiptPath);witness(lock.sha256);
 };
 if(retained){
  await retained.recheck();
  await fetchRetainedCargoLockV1(root,retained.sourceRoot,manifest,scope.lock,signal,runner);
  await current();
  assertCargoPreparationCutInputsV1(root,retained.sourceRoot,[...inputs,...configuration]);
  assertCargoPreparationCutObservationsV1(root,retained.sourceRoot,[...observations.values()]);
  await retained.verifyRecipes(prepared.recipes);
  await retained.recheck();
  await current();
  if(batch){const batchScope=preparationBatches.get(batch);if(!batchScope?.active||batchScope.bridge!==retained.bridge||batchScope.root!==root||prepared.recipeKeys.length!==prepared.recipes.length)throw refuseWorkspacesV1("invalid","cargo.exact-live-retained-cargo-batch-required");for(const [index,key] of prepared.recipeKeys.entries())batchScope.recipes.set(key,structuredClone(prepared.recipes[index]!));}
 }else await settle(directory,mode==="exclusive");
 if(onPrepared){await current();const sealedLock=cargoPreparationInputV1(root,resolve(root,scope.lock),"file"),lockedHash=sealedLock.sha256;if(!lockedHash)throw refuseWorkspacesV1("invalid","cargo.prepared-lock-required");const workspaceSources=sources.filter(source=>{const local=relative(root,source.path);return !isAbsolute(local)&&local!==".."&&!local.startsWith(".."+sep);}).map(source=>({...source,kind:"file" as const}));exposed=true;const held=Object.freeze({}) as HeldCargoPreparationV1;heldPreparationsV1.set(held,{control,root,...retained?{retainedSourceRoot:retained.sourceRoot}:{},manifest,packages:[...packages],recipes:structuredClone(prepared.recipes),lock:sealedLock,inputs:[...inputs,...configuration,...workspaceSources],observations:[...observations.values()]});heldPreparationChecksV1.set(held,async()=>{await current();assertCargoPreparedLockV1(sealedLock.path,lockedHash,cargoPreparationInputV1(root,sealedLock.path,"file").sha256);});try{await onPrepared(structuredClone(prepared.recipes),held);await current();if(cargoPreparationInputV1(root,sealedLock.path,"file").sha256!==sealedLock.sha256)throw refuseWorkspacesV1("failed","cargo.prepared-lock-changed-during-held-callback");}finally{heldPreparationChecksV1.delete(held);heldPreparationsV1.delete(held);}}return;
 }catch(error){
 signal.throwIfAborted();
 if(exposed||!(error instanceof CargoPreparationManifestChangedV1)||attempt>=cargoPreparationReplanPolicyV1.maximumAttempts)throw error;
 console.error(`[cargo-preparation] replan ${attempt}: ${error.message}`);check();await control.publish({resource:`cargo-preparation-replan:${root}:${attempt}`,mode,elapsedMs:performance.now()-started});check();await control.yieldContinuation();check();
 }
 }
 } finally {rmSync(directory,{recursive:true,force:true});for(const held of leases.reverse())held.release();}
}
