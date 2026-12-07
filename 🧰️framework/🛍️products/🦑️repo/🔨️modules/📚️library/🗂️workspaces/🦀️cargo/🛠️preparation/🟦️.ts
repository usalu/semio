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
import {acquireQueuedResourceLease,type ResourceLeaseControl} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import { cargoWorkspaceForManifest, cargoWorkspaceMembers, prepareCargoOwnersControlledV1, publishSelectedCargoWorkspaceMembershipV1, parseCargoPreparationSelectionV1 } from "../🟦️.ts";
import { type CargoPreparationControlV1 } from "./🎛️control/🟦️.ts";
import {cargoPreparationInputV1,assertCargoPreparationObservationCurrentV1,requireRetainedCargoPreparationBridgeV1,type CargoPreparationObservationV1,type CargoPreparationInputV1,type RetainedCargoPreparationBridgeV1} from "./🧾️custody/🟦️.ts";
import {assertCargoPreparedLockV1,cargoPreparationReplanPolicyV1,CargoPreparationManifestChangedV1} from "./🔁️replan/🟦️.ts";
import {cargoPhysicalObservationsHoldV1,readCargoListingSnapshotV1,seedCargoPriorListingsV1,writeCargoListingSnapshotV1,cargoPreparationCompilerEnvironmentV1,cargoPreparationGlobalConfigurationV1,cargoPreparationRecordPathsV1,cargoToolStampV1,writeCargoPreparationWitnessV1,type CargoPhysicalObservationV1,type CargoPhysicalObservationsV1} from "./👁️witness/🟦️.ts";

import {fetchRetainedCargoLockV1} from "./🔒️locked/🟦️.ts";
import {assertCargoPreparationCutInputsV1,assertCargoPreparationCutObservationsV1} from "./🧾️custody/📸️cut/🟦️.ts";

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
class CargoBatchInvalidatedV1 extends Error{constructor(readonly change:CargoPreparationManifestChangedV1){super(change.message);}}
/** 🪪️ Requires the exact live preparation lease and its issued control refinement. */
export function requireHeldCargoPreparationV1(value:unknown,control:ResourceLeaseControl):Omit<HeldPreparationScopeV1,"control">{
 if(!value||typeof value!=="object")throw Error("Live held Cargo preparation required");const scope=heldPreparationsV1.get(value);if(!scope)throw Error("Live held Cargo preparation required");requireIssuedResourceControlRefinementV1(scope.control,control);return structuredClone({root:scope.root,...scope.retainedSourceRoot?{retainedSourceRoot:scope.retainedSourceRoot}:{},manifest:scope.manifest,packages:scope.packages,recipes:scope.recipes,lock:scope.lock,inputs:scope.inputs,observations:scope.observations});
}

declare const batchBrand:unique symbol;
export type CargoPreparationBatchV1=Readonly<{readonly [batchBrand]:true}>;
type BatchScope={control:ResourceLeaseControl;root:string;selections:readonly Readonly<{manifest:string;packages:readonly string[]}>[];members:readonly HeldCargoPreparationV1[];complete:boolean;active:boolean;bridge?:RetainedCargoPreparationBridgeV1;recipes:Map<string,CargoPreparationObservationV1>};
const preparationBatches=new WeakMap<object,BatchScope>();
/** 🔎️ Borrows only an observation published by the exact live retained batch. */
export function retainedCargoRecipeMemoLookupV1(batch:CargoPreparationBatchV1,bridge:RetainedCargoPreparationBridgeV1,root:string,control:ResourceLeaseControl,key:string):CargoPreparationObservationV1|undefined{const scope=preparationBatches.get(batch);if(!scope?.active||scope.complete||scope.bridge!==bridge||scope.root!==root)throw Error("Exact live retained Cargo batch required");requireIssuedResourceControlRefinementV1(scope.control,control);requireRetainedCargoPreparationBridgeV1(bridge,control);const value=scope.recipes.get(key);return value&&structuredClone(value);}
/** 🪪️ Checks that the pending batch owns exactly the supplied live preparation scopes. */
export function requirePendingCargoPreparationBatchV1(value:unknown,held:readonly HeldCargoPreparationV1[],control:ResourceLeaseControl):void{if(!value||typeof value!=="object")throw Error("Actual pending preparation batch required");const scope=preparationBatches.get(value);if(!scope||scope.complete||scope.members.length!==held.length||scope.members.some((item,index)=>item!==held[index]))throw Error("Exact pending preparation batch required");requireIssuedResourceControlRefinementV1(scope.control,control);for(const item of held)requireHeldCargoPreparationV1(item,control);}
/** ✅️ Requires a completed batch after its exclusive lease was retired. */
export function requireCompletedCargoPreparationBatchV1(value:unknown,control:ResourceLeaseControl){if(!value||typeof value!=="object")throw Error("Completed preparation batch required");const scope=preparationBatches.get(value);if(!scope?.complete)throw Error("Completed preparation batch required");requireIssuedResourceControlRefinementV1(scope.control,control);return structuredClone({root:scope.root,selections:scope.selections});}

/** 🔗️ Replans pre-command manifest edits, then owns update and locked fetch under original exclusive custody. Every run plans, hashes and confirms its receipt under the shared lease, so concurrent runs overlap; only a pass that must run a recipe, write a membership or renew the receipt takes the exclusive lease, and a renewal does not plan again there: it re-verifies the inputs it planned, finds the receipt a peer renewed meanwhile or runs update and locked fetch alone, so the exclusive section is the mutation, not the planning; a selection known to run recipes goes straight to the exclusive lease. A launcher gets a witness of the held receipt when the identity names its tool files.
 * @see ./👁️witness/🟦️.ts */
export async function withPreparedCargoDependencyPairV1(storage:CargoPreparationStorageV1,root:string,manifest:string,control:ResourceLeaseControl,runner:CargoDependencyPairRunnerV1,identity:CargoDependencyIdentityV1,preparation:CargoPreparationControlV1,sourcePaths:readonly string[]=[],packages:readonly string[]=[],toolInputs:readonly string[]=[],onPrepared?:(recipes:readonly CargoPreparationObservationV1[],held:HeldCargoPreparationV1)=>Promise<void>):Promise<void> {
 if(onPrepared)return preparedPair(storage,root,manifest,control,runner,identity,preparation,sourcePaths,packages,toolInputs,"exclusive",undefined,onPrepared);
 let commit:CargoPreparationCommitV1|undefined;
 if(!existsSync(cargoPreparationRecordPathsV1(storage,root,manifest,packages).receipt+recipeMarkerV1))try{return await preparedPair(storage,root,manifest,control,runner,identity,preparation,sourcePaths,packages,toolInputs,"shared");}catch(error){if(!(error instanceof CargoPreparationExclusiveV1))throw error;commit=error.commit;}
 return preparedPair(storage,root,manifest,control,runner,identity,preparation,sourcePaths,packages,toolInputs,"exclusive",commit);
}
/** 📚️ Holds one exclusive owner lease across every selected preparation and its final callback. */
export async function withPreparedCargoDependencyBatchV1<T>(storage:CargoPreparationStorageV1,root:string,selections:readonly Readonly<{manifest:string;packages:readonly string[]}>[],control:ResourceLeaseControl,runner:CargoDependencyPairRunnerV1,identity:CargoDependencyIdentityV1,preparation:CargoPreparationControlV1,body:(held:readonly HeldCargoPreparationV1[],batch:CargoPreparationBatchV1)=>Promise<T>,bridge?:RetainedCargoPreparationBridgeV1):Promise<T>{
 const retained=bridge===undefined?undefined:{...requireRetainedCargoPreparationBridgeV1(bridge,control),bridge};
 if(retained?.overlayRoot!==undefined&&retained.overlayRoot!==root)throw Error("Exact retained Cargo preparation root required");
 parseCargoPreparationStorageV1(storage);if(preparation.signal!==control.signal||!Array.isArray(selections)||!selections.length||selections.length>batchSchema.properties.maximumSelections.const||typeof body!=="function")throw Error("Bounded actual Cargo preparation batch required");
 const rows=selections.map(row=>parseCargoPreparationSelectionV1(row)),keys=rows.map(row=>JSON.stringify([row.manifest,[...row.packages].sort()]));if(new Set(keys).size!==keys.length)throw Error("Distinct Cargo preparation selections required");
 const lease=await acquireQueuedResourceLease({directory:storage.leaseDirectory,resource:"cargo-preparation:"+root,mode:"exclusive",owner:randomBytes(16).toString("base64url"),signal:control.signal,control});let result:T|undefined,done=false;const batch=Object.freeze({}) as CargoPreparationBatchV1,scope:BatchScope={control,root,selections:rows,members:[],complete:false,active:true,bridge,recipes:new Map()};preparationBatches.set(batch,scope);
 try{const visit=async(index:number,held:readonly HeldCargoPreparationV1[]):Promise<void>=>{if(index===rows.length){for(const token of held){const check=heldPreparationChecksV1.get(token);if(!check)throw Error("Live held Cargo preparation check required");try{await check();}catch(error){if(error instanceof CargoPreparationManifestChangedV1)throw new CargoBatchInvalidatedV1(error);throw error;}}scope.members=Object.freeze([...held]);result=await body(scope.members,batch);done=true;return;}const row=rows[index]!;await preparedPair(storage,root,row.manifest,control,runner,identity,preparation,[],row.packages,[],"exclusive",undefined,async(_recipes,token)=>visit(index+1,[...held,token]),true,retained,batch);};for(let attempt=1;;attempt++){scope.recipes.clear();try{await visit(0,[]);break;}catch(error){control.signal.throwIfAborted();if(!(error instanceof CargoBatchInvalidatedV1))throw error;if(attempt>=cargoPreparationReplanPolicyV1.maximumAttempts)throw error.change;console.error(`[cargo-preparation] batch replan ${attempt}: ${error.change.message}`);await control.publish({resource:`cargo-preparation-batch-replan:${root}:${attempt}`,mode:"exclusive",elapsedMs:0});await control.yieldContinuation();}}if(!done)throw Error("Cargo preparation batch did not settle");}catch(error){preparationBatches.delete(batch);throw error;}finally{scope.active=false;scope.recipes.clear();try{await retained?.releaseRecipes();}catch(error){preparationBatches.delete(batch);throw error;}finally{try{lease.release();}catch(error){preparationBatches.delete(batch);throw error;}}}scope.complete=true;return result as T;
}
/** 🏷️ Names the hint beside a receipt that the last exclusive pass of its selection ran recipes. */
const recipeMarkerV1=".recipes";
/** 🏷️ Remembers beside the receipt whether the last exclusive pass of a selection ran recipes, so the next run goes straight to the exclusive lease instead of running them under the shared lease first; a hint that cannot be written only costs one shared pass. */
function markCargoPreparationRecipesV1(receiptPath:string,recipes:boolean):void{try{if(recipes)writeFileSync(receiptPath+recipeMarkerV1,"1");else rmSync(receiptPath+recipeMarkerV1,{force:true});}catch{}}
/** 🪜️ Finishes a planned renewal under the exclusive lease in the directory of that pass: it verifies the planned inputs still hold (else it throws the replan signal and the exclusive pass plans again), accepts a receipt a peer wrote meanwhile or runs update and locked fetch. */
type CargoPreparationCommitV1=(directory:string)=>Promise<void>;
/** 🚧️ Signals that a shared pass found work only the exclusive holder may do: a recipe to run, a membership to write, or a receipt to renew (then it carries the planned renewal). */
class CargoPreparationExclusiveV1 extends Error{readonly commit?:CargoPreparationCommitV1;constructor(commit?:CargoPreparationCommitV1){super("Cargo preparation needs the exclusive lease");this.commit=commit;}}
async function preparedPair(storage:CargoPreparationStorageV1,root:string,manifest:string,control:ResourceLeaseControl,runner:CargoDependencyPairRunnerV1,identity:CargoDependencyIdentityV1,preparation:CargoPreparationControlV1,sourcePaths:readonly string[],packages:readonly string[],toolInputs:readonly string[],mode:"shared"|"exclusive",commit?:CargoPreparationCommitV1,onPrepared?:(recipes:readonly CargoPreparationObservationV1[],held:HeldCargoPreparationV1)=>Promise<void>,prelocked=false,retained?:RetainedCargoPreparationScopeV1,batch?:CargoPreparationBatchV1):Promise<void> {
 const signal=control.signal,started=performance.now(),check=():void=>{signal.throwIfAborted();const remaining=control.remainingMilliseconds();if(remaining===null||!Number.isFinite(remaining)||remaining<=0)throw Error("Original Cargo preparation deadline exhausted");};
 check();await retained?.recheck();if(preparation.signal!==signal)throw Error("Original paired Cargo preparation signal required");parseCargoPreparationStorageV1(storage);parseCargoPreparationSelectionV1({manifest,packages});await control.publish({resource:`cargo-preparation:${root}`,mode,elapsedMs:performance.now()-started});check();await control.yieldContinuation();check();const directory=join(storage.directory,randomBytes(16).toString("base64url")),lease=prelocked?undefined:await acquireQueuedResourceLease({directory:storage.leaseDirectory,resource:`cargo-preparation:${root}`,mode,owner:randomBytes(16).toString("base64url"),signal,control});
 try {
 mkdirSync(directory,{recursive:true});if(commit){try{await commit(directory);return;}catch(error){signal.throwIfAborted();if(!(error instanceof CargoPreparationManifestChangedV1))throw error;}}
 const sources=[...new Set([fileURLToPath(physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL)),fileURLToPath(new URL("../🟦️.ts",physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL))),fileURLToPath(new URL("./📜️script.ts",physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL))),fileURLToPath(new URL("./🧾️custody/🟦️.ts",physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL))),fileURLToPath(new URL("./🧾️custody/🧬️schema/🔣️.json",physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL))),fileURLToPath(new URL("./🧾️synchronization/🧬️schema/🔣️.json",physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL))),fileURLToPath(new URL("./🔁️replan/🟦️.ts",physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL))),fileURLToPath(new URL("./🔁️replan/🧬️schema/🔣️.json",physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL))),fileURLToPath(new URL("../🧬️schema/🏃️invocation/🔣️.json",physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL))),fileURLToPath(new URL("../🧬️schema/🛠️preparation/🔣️.json",physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL))),...sourcePaths])].map(path=>({path,sha256:sha(path)}));
 const priors=retained?undefined:readCargoListingSnapshotV1(storage,root);
 for(let attempt=1;;attempt++){
 let exposed=false;
 try{
 check();requirePreparedCargoSources(sources);
 const observations:CargoPhysicalObservationsV1=new Map();if(priors)seedCargoPriorListingsV1(observations,priors);const scope=cargoWorkspaceForManifest(root,manifest,observations);
 const prepared=await prepareCargoOwnersControlledV1(root,scope,preparation,packages,directory,observations,mode==="shared"?()=>{throw new CargoPreparationExclusiveV1();}:undefined,retained?.bridge,batch),scopes=prepared.owners.map(owner=>cargoWorkspaceForManifest(root,owner==="."?"Cargo.toml":owner+"/Cargo.toml",observations));check();if(mode==="shared"&&prepared.recipes.length)throw new CargoPreparationExclusiveV1();const membership=cargoWorkspaceForManifest(root,scope.manifest),published=prepared.recipes.some(recipe=>recipe.outputs.some(output=>resolve(output.path)===resolve(root,membership.manifest)));if(published||retained){try{publishSelectedCargoWorkspaceMembershipV1(root,membership,"check",scopes);}catch(error){if(error instanceof Error&&error.message===`Cargo source membership is stale: ${membership.manifest}`)throw Error(`Prepared output membership conflict: ${membership.manifest}`,{cause:error});throw error;}}else{try{publishSelectedCargoWorkspaceMembershipV1(root,membership,mode==="shared"?"check":"write",scopes);}catch(error){if(mode==="shared"&&error instanceof Error&&error.message===`Cargo source membership is stale: ${membership.manifest}`)throw new CargoPreparationExclusiveV1();throw error;}}
 const ownerRoster=JSON.stringify(scopes.map(scope=>scope.manifest)),members=prepared.owners.map(owner=>{const scope=scopes.find(scope=>scope.directory===owner);if(!scope)throw Error("Prepared workspace disappeared");return{owner,roster:JSON.stringify(prepared.inventories[owner]??cargoWorkspaceMembers(root,scope,observations))};}),inputs=[...new Set([...prepared.manifests,...members.flatMap(member=>(JSON.parse(member.roster) as {manifest:string}[]).map(pkg=>pkg.manifest))])].map(path=>cargoPreparationInputV1(root,resolve(root,path),"file"));
 const configuration=[".cargo/config",".cargo/config.toml","rust-toolchain","rust-toolchain.toml"].flatMap(name=>[resolve(root,name),resolve(root,scope.directory,name)]).map(path=>cargoPreparationInputV1(root,path,"file"));
 const current=async():Promise<void>=>{check();requirePreparedCargoSources(sources);for(const input of inputs)if(cargoPreparationInputV1(root,input.path,input.kind).sha256!==input.sha256)throw new CargoPreparationManifestChangedV1(`Prepared manifest changed: ${input.path}`);for(const input of configuration)if(cargoPreparationInputV1(root,input.path,input.kind).sha256!==input.sha256)throw new CargoPreparationManifestChangedV1(`Prepared configuration changed: ${input.path}`);const currentScopes=scopes.map(scope=>cargoWorkspaceForManifest(root,scope.manifest));if(JSON.stringify(currentScopes.map(scope=>scope.manifest))!==ownerRoster)throw new CargoPreparationManifestChangedV1("Prepared workspace roster changed");for(const member of members)if(!currentScopes.some(scope=>scope.directory===member.owner))throw new CargoPreparationManifestChangedV1("Prepared member roster changed");if(!cargoPhysicalObservationsHoldV1(root,[...observations.values()]))throw new CargoPreparationManifestChangedV1("Prepared member roster changed");for(const recipe of prepared.recipes)await assertCargoPreparationObservationCurrentV1(recipe,preparation,retained?.bridge);check();};
 await current();if(!retained)writeCargoListingSnapshotV1(storage,root,directory,observations);
 const tool=retained?undefined:await identity(root,signal);await current();if(!retained&&!tool?.trim())throw Error("Cargo tool identity unavailable");
 const hashed={sources,inputs,ownerRoster,members,recipes:prepared.recipes,configuration,globalConfiguration:cargoPreparationGlobalConfigurationV1(process.env),tool,compilerEnvironment:cargoPreparationCompilerEnvironmentV1(process.env)};
 const inputsSha256=createHash("sha256").update(JSON.stringify(hashed)).digest("hex"),receiptPath=cargoPreparationRecordPathsV1(storage,root,manifest,packages).receipt;
 if(mode==="exclusive"&&!retained)markCargoPreparationRecipesV1(receiptPath,prepared.recipes.length>0);
 const settle=async(directory:string,exclusive:boolean):Promise<void>=>{
 const lockBefore=cargoPreparationInputV1(root,resolve(root,scope.lock),"file"),witness=(lockSha256:string):void=>{if(toolInputs.length&&!prepared.recipes.length)writeCargoPreparationWitnessV1(storage,root,manifest,packages,directory,{version:1,receipt:{inputsSha256,lockSha256},lock:resolve(root,scope.lock),hashed,observations:[...observations.values()],tools:toolInputs.map(cargoToolStampV1)});};
 if(existsSync(receiptPath)){
  let receipt:unknown;try{receipt=JSON.parse(readFileSync(receiptPath,"utf8"));}catch{}
  const row=receipt as Record<string,unknown>|undefined,hash=synchronizationSchema.properties.inputsSha256.pattern;
  if(row&&Object.keys(row).sort().join(",")==="inputsSha256,lockSha256,version"&&row.version===1&&typeof row.inputsSha256==="string"&&typeof row.lockSha256==="string"&&new RegExp(hash).test(row.inputsSha256)&&new RegExp(hash).test(row.lockSha256)&&row.inputsSha256===inputsSha256&&row.lockSha256===lockBefore.sha256){witness(row.lockSha256);return;}
 }
 if(!exclusive)throw new CargoPreparationExclusiveV1(async next=>{await current();await settle(next,true);});
 const run=async(args:string[]):Promise<void>=>{try{await runner(args,root,signal);}catch(error){signal.throwIfAborted();await current();throw error;}};await run(["update","--workspace","--manifest-path",manifest]);await current();const lock=cargoPreparationInputV1(root,resolve(root,scope.lock),"file");if(!lock.sha256)throw Error("Prepared update did not publish a lock");await run(["fetch","--locked","--manifest-path",manifest]);await current();assertCargoPreparedLockV1(lock.path,lock.sha256,cargoPreparationInputV1(root,lock.path,"file").sha256);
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
  if(batch){const batchScope=preparationBatches.get(batch);if(!batchScope?.active||batchScope.bridge!==retained.bridge||batchScope.root!==root||prepared.recipeKeys.length!==prepared.recipes.length)throw Error("Exact live retained Cargo batch required");for(const [index,key] of prepared.recipeKeys.entries())batchScope.recipes.set(key,structuredClone(prepared.recipes[index]!));}
 }else await settle(directory,mode==="exclusive");
 if(onPrepared){await current();const sealedLock=cargoPreparationInputV1(root,resolve(root,scope.lock),"file"),lockedHash=sealedLock.sha256;if(!lockedHash)throw Error("Prepared lock required");const workspaceSources=sources.filter(source=>{const local=relative(root,source.path);return !isAbsolute(local)&&local!==".."&&!local.startsWith(".."+sep);}).map(source=>({...source,kind:"file" as const}));exposed=true;const held=Object.freeze({}) as HeldCargoPreparationV1;heldPreparationsV1.set(held,{control,root,...retained?{retainedSourceRoot:retained.sourceRoot}:{},manifest,packages:[...packages],recipes:structuredClone(prepared.recipes),lock:sealedLock,inputs:[...inputs,...configuration,...workspaceSources],observations:[...observations.values()]});heldPreparationChecksV1.set(held,async()=>{await current();assertCargoPreparedLockV1(sealedLock.path,lockedHash,cargoPreparationInputV1(root,sealedLock.path,"file").sha256);});try{await onPrepared(structuredClone(prepared.recipes),held);await current();if(cargoPreparationInputV1(root,sealedLock.path,"file").sha256!==sealedLock.sha256)throw Error("Prepared lock changed during held callback");}finally{heldPreparationChecksV1.delete(held);heldPreparationsV1.delete(held);}}return;
 }catch(error){
 signal.throwIfAborted();
 if(exposed||!(error instanceof CargoPreparationManifestChangedV1)||attempt>=cargoPreparationReplanPolicyV1.maximumAttempts)throw error;
 console.error(`[cargo-preparation] replan ${attempt}: ${error.message}`);check();await control.publish({resource:`cargo-preparation-replan:${root}:${attempt}`,mode,elapsedMs:performance.now()-started});check();await control.yieldContinuation();check();
 }
 }
 } finally {rmSync(directory,{recursive:true,force:true});lease?.release();}
}
