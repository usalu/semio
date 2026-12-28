import{machinePathV1}from"../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import{retireBuildGraphOptionalGroupsHeadroomV1}from"../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧾️closures/🟦️.ts";
import {repositoryCacheBudgetV1} from "../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🟦️.ts";
import {buildGraphWriterResourceV1} from "./🔒️writer/🟨️.mjs";
import { requireNativePlatformImageWriterV1, requireNativePlatformImageBindingV1 } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/🟦️.ts";
import {join,resolve,dirname,relative,sep,isAbsolute} from "node:path";
import {randomBytes} from "node:crypto";
import {AsyncLocalStorage} from "node:async_hooks";
import {statSync,lstatSync,mkdirSync,rmSync,openSync,fstatSync,readSync,writeSync,closeSync,readFileSync,appendFileSync,renameSync} from "node:fs";
import {recordMemberLeafV1} from "../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧾️closures/🗂️members/🟨️.mjs";
import{nativeStatfsSyncV1}from"../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";
import {readdir,lstat} from "node:fs/promises";
import { withRepositoryCacheStoreV1, withRequiredRepositoryCacheStoreConsumerV1, withRepositoryCacheGraphFixtureV1, classifyRepositoryCacheStoreObservationPathV1, requireRepositoryCacheStoreReadCustodyV1 } from "../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🟦️.ts";
import {checkScriptInvocation,requireIssuedResourceControlV1,requireIssuedResourceControlInvocationV1,requireIssuedResourceControlRefinementV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {openBuildGraphOptionalLedgerV1} from "./📒️ledger/🟨️.mjs";
import {validateJsonSchemaSubset} from "../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import { acquireQueuedResourceLease, acquireResourceLease, checkResourceLeaseControl } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import { repositoryCachePartitionNativeImageV1, repositoryLeaseDirectoryV1, withRepositoryCommandCustodyV1 } from "../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🟦️.ts"; import { openRepositoryCachePartitionV1 } from "../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/♻️reset/🟦️.ts";
import { recoverRepositoryCachePartitionSelectedHeadroomV1 } from "../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🧹️headroom/🟦️.ts";
import { requireNativeStoragePathV1 } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";
import { schema, policy, requireCurrentRepositoryBuildGraphConsumerV1, stagings, writers, datasets, selections, backings, graphReadScopes, graphFixtureSchema } from "./🔧️custody/🟨️.mjs";
import { refuseBuildV1 } from "../../📖️texts/🟦️.ts";
const ledgerSchema=schema.definitions.OptionalLedger,quotaSchema=schema.definitions.OptionalQuota,datasetSchema=schema.definitions.InferenceDataset;

/** 📏️ Observes bounded quota refusal DATA without granting publication capacity. */
function optionalGraphQuotaObservationV1(state){
 try{const object=state!==null&&typeof state==="object"&&!Array.isArray(state),kind=state===null?"null":Array.isArray(state)?"array":["object","number","string","boolean","undefined"].includes(typeof state)?typeof state:"other",schemaValid=validateJsonSchemaSubset(quotaSchema,state,schema).length===0,value=key=>object&&typeof state[key]==="number"&&Number.isFinite(state[key])?state[key]:null;return Object.freeze({version:1,observed:true,kind,fieldCount:object?Object.keys(state).length:null,schemaValid,maximumBytes:value("maximumBytes"),usedBytes:value("usedBytes"),availableBytes:value("availableBytes"),minimumAvailableBytes:value("minimumAvailableBytes"),reason:!schemaValid?"shape":state.usedBytes>state.maximumBytes?"retained":null,headroomSatisfied:schemaValid?state.minimumAvailableBytes<=state.availableBytes:null});}catch{return Object.freeze({version:1,observed:false});}
}

/** 🧮️ Reserves exact temporary peaks before optional retained cache bytes. */
export function createBuildGraphOptionalQuotaV1(state,check=()=>{}){
 if(validateJsonSchemaSubset(quotaSchema,state,schema).length||state.usedBytes>state.maximumBytes)throw Error("Closed optional graph cache quota required: "+JSON.stringify(optionalGraphQuotaObservationV1(state)));
 let used=state.usedBytes,available=state.availableBytes,pending=0;
 return Object.freeze({get usedBytes(){return used;},get pendingBytes(){return pending;},adopt(observed,free){check();if(pending!==0||!Number.isSafeInteger(observed)||observed<0||observed>used||!Number.isSafeInteger(free)||free<0)throw Error("Clean optional graph quota adoption required");used=observed;available=free;},rebase(usedBytes,availableBytes){if(!Number.isSafeInteger(usedBytes)||usedBytes<0||usedBytes>state.maximumBytes||!Number.isSafeInteger(availableBytes)||availableBytes<0)throw Error("Exact optional graph cache usage required");used=usedBytes;available=availableBytes;},reserve(request,onDecline){
  check();if(!request||Object.keys(request).sort().join()!=="peakBytes,retainedDeltaBytes"||!Number.isSafeInteger(request.peakBytes)||request.peakBytes<0||!Number.isSafeInteger(request.retainedDeltaBytes)||request.retainedDeltaBytes>request.peakBytes||used+request.retainedDeltaBytes<0)throw Error("Exact optional graph publication peak required");
  if(used+pending+request.peakBytes>state.maximumBytes){onDecline?.("retained-quota");return undefined;}
  if(available-pending-request.peakBytes<state.minimumAvailableBytes){onDecline?.("disk-headroom");return undefined;}
  pending+=request.peakBytes;let live=true;return Object.freeze({commit(){check();if(!live)throw Error("Original optional graph reservation released");pending-=request.peakBytes;used+=request.retainedDeltaBytes;available-=request.retainedDeltaBytes;live=false;},release(){if(live){pending-=request.peakBytes;live=false;}}});
 }});
}

const optionalCachePathV1=new RegExp(quotaSchema.definitions.OptionalPath.const,"u");

const ownerRecordPathV1=new RegExp(quotaSchema.definitions.OwnerRecordPath.const,"u");

/** 🤝️ Identifies the records of an owner (`np/<key>.json`, its `.records` packs and the `np/ob` blocks): one shared set for every selection, because the key of a record names the selection facts it answers.
 * @see ./🧪️tests/🤝️owner-records */
export function isBuildGraphOwnerRecordPathV1(path){
 return typeof path==="string"&&ownerRecordPathV1.test(path);
}

/** 🗂️ The directory of an inference leaf below the namespace root: the namespace itself for a shared leaf (an owner record) and for work without a live scope, `selections/<id>` or `contexts/<id>` inside the live scope otherwise. */
export function buildGraphInferenceDirectoryV1(namespace,scope,shared=false){
 if(shared||namespace!=="inference")return namespace;
 if(scope.selection!==undefined)return namespace+"/selections/"+scope.selection;
 if(scope.dataset!==undefined)return namespace+"/contexts/"+scope.dataset;
 return namespace;
}

/** 🧭️ Appends one closed row of an optional publication decision (`declined` with its reason, or `published`) to `optional-trace.jsonl` beside the graph store, rotating the file to one backup past one MiB; a trace that cannot be written never fails the publication.
 * @see ./🧭️trace/🟦️.ts */
export function traceOptionalPublicationV1(scope,row){
 try{
  const file=join(scope.store.root,"optional-trace.jsonl");
  try{if(statSync(file).size>1048576)renameSync(file,file+".1");}catch{}
  appendFileSync(file,JSON.stringify({...row,version:1,at:Date.now(),pid:process.pid})+"\n");
 }catch{}
}
/** 🏷️ Identifies only recomputable optional leaves, never producer or graph publications. */
export function isBuildGraphOptionalCachePathV1(path){
 return typeof path==="string"&&optionalCachePathV1.test(path);
}

/** 🗂️ Restricts isolated writers to immutable closures and their own inference directory. */
export function buildGraphWriterDirectoryAdmittedV1(scope,namespace){
 if(validateJsonSchemaSubset(ledgerSchema.definitions.WriterDirectory,{scope,namespace},schema).length)throw Error("Closed isolated graph writer directory required");return namespace!=="admission";
}

/** 🧷️ Refuses another writer's mutable optional cache namespace. */
export function buildGraphWriterOptionalPathAdmittedV1(scope,path){
 if(validateJsonSchemaSubset(ledgerSchema.definitions.WriterScope,scope,schema).length||typeof path!=="string")throw Error("Closed isolated graph optional path required");return isBuildGraphOwnerRecordPathV1(path)&&isBuildGraphOptionalCachePathV1(path)||path.startsWith((scope.kind==="selection"?"selections":"contexts")+"/"+scope.identity+"/")&&isBuildGraphOptionalCachePathV1(path);
}

/** 🪪️ Projects the retained writer namespace without accepting a caller supplied authority. */
function isolatedGraphWriterScopeV1(current){if(!current.namespace)return undefined;const [kind,identity]=current.namespace.split(":");return {kind,identity};}

/** 📏️ Inventories optional regular leaves without following another physical owner. */
async function optionalInventoryV1(image,control){
 const directory=join(image.root,"inference"),root=statSync(image.root);
 let count=0,bytes=0;
 const checkRoot=()=>{
  checkResourceLeaseControl(control);
  const current=statSync(image.root);
  if(!current.isDirectory()||current.dev!==root.dev||current.ino!==root.ino)throw Error("Original graph cache physical ancestry required");
 };
 const walk=async path=>{
  checkResourceLeaseControl(control);
  if(++count>ledgerSchema.definitions.Protocol.const.inventoryEntryLimit)throw Error("Finite optional graph inventory exceeded");
  if(count%64===0){
   await control.publish({resource:"repository:graph-cache-inventory",mode:"exclusive",elapsedMs:0});
   await control.yieldContinuation();
   checkRoot();
  }
  let status;
  try{status=await lstat(path);}catch(error){if(error.code==="ENOENT")return;throw error;}
  if(status.isSymbolicLink()||status.dev!==root.dev)throw Error("Original graph cache physical ancestry required");
  if(status.isDirectory()){
   for(const name of (await readdir(path)).sort())await walk(join(path,name));
   return;
  }
  if(!isBuildGraphOptionalCachePathV1(relative(directory,path).split(sep).join("/")))return;
  if(!status.isFile()||status.nlink!==1)throw Error("Original optional graph cache leaf required");
  bytes+=status.size;
 };
 await walk(directory);
 checkRoot();
 return bytes;
}

const ledgerBusyLimitMsV1=5000;

/** 📒️ Awaits original ledger initialization custody without retaining it through producer work. */
async function openOriginalGraphLedgerV1(workspace,original,control,options){
 const maximumBytes=quotaSchema.definitions.DefaultPolicy.const.maximumBytes,limitMs=options?.busyLimitMs??ledgerBusyLimitMsV1,deadline=Date.now()+limitMs,isBusy=error=>error?.code==="SQLITE_BUSY"||error?.errcode===5||error?.errno===5;
 const unavailable=()=>Object.freeze({unavailable:true,opening:Object.freeze({version:1,root:original.root,maximumBytes,usedBytes:maximumBytes,dirty:false}),observe(){return this.opening;},publish:(_plan,_write,decline)=>{decline?.("ledger-contention");return false;},retire:()=>{throw Object.assign(Error("Optional graph ledger busy"),{code:"SQLITE_BUSY"});},close:()=>{}});
 for(;;){
  const remaining=deadline-Date.now();if(remaining<=0)return unavailable();
  let lease;try{lease=await acquireQueuedResourceLease({directory:repositoryLeaseDirectoryV1(workspace),resource:"repository-graph-optional-ledger:"+resolve(workspace),mode:"exclusive",owner:randomBytes(16).toString("base64url"),control:control,signal:control.signal,timeoutMs:remaining});}catch(error){checkResourceLeaseControl(control);if(error instanceof Error&&error.message==="Resource lease timed out: repository-graph-optional-ledger:"+resolve(workspace))return unavailable();throw error;}
  try{return await openBuildGraphOptionalLedgerV1({image:original.image,control:control,leaseDirectory:repositoryLeaseDirectoryV1(workspace),maximumBytes,minimumAvailableBytes:quotaSchema.definitions.DefaultPolicy.const.minimumAvailableBytes});}catch(error){if(!isBusy(error))throw error;checkResourceLeaseControl(control);}finally{lease.release();}
  await control.publish({resource:"repository-graph-optional-ledger",mode:"exclusive",elapsedMs:0});await new Promise(resolveWait=>setTimeout(resolveWait,Math.min(50,Math.max(0,deadline-Date.now()))));checkResourceLeaseControl(control);
 }
}

/** 🚰️ Requests low-water optional headroom before pressure can deny later publication peaks. */
export function buildGraphOptionalRetirementDueV1(usedBytes,availableBytes){
 const policy=quotaSchema.definitions.DefaultPolicy.const;if(!Number.isSafeInteger(usedBytes)||usedBytes<0||!Number.isSafeInteger(availableBytes)||availableBytes<0)throw Error("Exact optional graph cache usage required");
 return usedBytes>policy.lowWaterBytes||availableBytes<policy.minimumAvailableBytes;
}

/** 🚰️ Applies the same pressure recovery to every producer kind. */
export function buildGraphWriterMaintenanceDueV1(request){
 if(validateJsonSchemaSubset(ledgerSchema.definitions.Maintenance,request,schema).length)throw Error("Closed graph writer pressure required");return buildGraphOptionalRetirementDueV1(request.usedBytes,request.availableBytes);
}

/** 🧯️ Reports optional reclamation pressure under already held exclusive custody. */
async function retireOptionalGraphHeadroomV1(image,custody,request){
 requireNativePlatformImageWriterV1(image,custody);const minimumAvailableBytes=request.minimumAvailableBytes;if(validateJsonSchemaSubset(quotaSchema.definitions.Reclamation,{minimumAvailableBytes},schema).length)throw Error("Closed optional graph reclamation request required");const result=await retireBuildGraphOptionalGroupsHeadroomV1(image,custody,{minimumAvailableBytes});const retainedOptionalBytes=await optionalInventoryV1(image,custody.control);await image.recheck();checkResourceLeaseControl(custody.control);const free=nativeStatfsSyncV1(image.root);return Object.freeze({retainedOptionalBytes,availableBytes:free.bavail*free.bsize,requiredAvailableBytes:minimumAvailableBytes,retiredBytes:result.retiredBytes,retiredFiles:result.retiredFiles,...(result.partial?{partial:true}:{}),...(result.refusal?{refusal:result.refusal}:{})});
}

/** 🔐️ Retires optional leaves only under the original canonical image writer, without acquiring it again. */
export async function retireBuildGraphOptionalHeadroomV1(image,custody,request){requireNativePlatformImageWriterV1(image,custody);if(validateJsonSchemaSubset(quotaSchema.definitions.Reclamation,request,schema).length)throw Error("Closed optional graph reclamation request required");return retireOptionalGraphHeadroomV1(image,custody,request);}

/** 🧹️ Reclaims explicit optional leaves under actual exclusive custody and defers while readers remain. */
export async function prepareBuildGraphOptionalHeadroomV1(image,control,request){
 if(validateJsonSchemaSubset(quotaSchema.definitions.Headroom,request,schema).length)throw Error("Closed optional graph headroom request required");await image.recheck();const result=await image.withExclusiveMaintenance({version:1,wait:false},async(_port,custody)=>retireOptionalGraphHeadroomV1(repositoryCachePartitionNativeImageV1(image),custody,request));if(!result.acquired)return false;const value=result.value;if(value.partial)return false;if(value.retainedOptionalBytes>quotaSchema.definitions.DefaultPolicy.const.maximumBytes||value.availableBytes<value.requiredAvailableBytes)throw Object.assign(Error("Graph cache cannot admit original required publication headroom: "+JSON.stringify(value)),{code:"graph-headroom-shortfall",headroom:value});return value.retiredFiles>0;
}

/** 🚰️ Preserves the ordinary producer low-water and mandatory publication floor. */
export async function maintainBuildGraphOptionalCachesV1(image,control){return prepareBuildGraphOptionalHeadroomV1(image,control,{minimumAvailableBytes:quotaSchema.definitions.DefaultPolicy.const.minimumAvailableBytes});}

/** 📊️ Copies only the current writer's finite accounting DATA while its original custody remains live. */
export function buildGraphWriterOptionalQuotaFactsV1(workspace){requireRepositoryBuildGraphWriterV1(workspace);const quota=writers.getStore().optionalQuota;return Object.freeze({version:1,usedBytes:quota.usedBytes,pendingBytes:quota.pendingBytes});}

/** 🛰️ Runs a body whose graph fact directories are private staging directories: a worker process publishes nothing into the graph backing, its parent adopts the files it staged under the original writer custody. `published` is told the absolute path of every optional leaf the body publishes. */
export function withBuildGraphStagingV1(staging,body){
 if(typeof staging?.root!=="string"||!isAbsolute(staging.root))throw Error("Absolute private graph staging root required");
 return stagings.run(Object.freeze({root:resolve(staging.root),published:staging.published}),body);
}

/** 📌️ Tells the staging of the running body that a leaf outside the optional publication gate was written. */
export function noteBuildGraphStagedLeafV1(path){stagings.getStore()?.published?.(resolve(path));}

/** 🧷️ Admits only paths inside the private staging root. */
function requireBuildGraphStagedPathV1(staged,path){
 const local=relative(staged.root,resolve(path));if(local===""||local.startsWith("..")||isAbsolute(local))throw Error("Private graph staging path required");
}

/** 📦️ Admits optional cache bytes only within the current original serial writer. */
export function withBuildGraphOptionalPublicationV1(path,plan,write){return withBuildGraphOptionalPublicationsV1([path],plan,write);}

/** 📦️ Admits the optional cache leaves of one batch as one publication: one exact peak, one durable intent and one clean accounting for all of them, so a writer that adopts many leaves pays the ledger once. */
export function withBuildGraphOptionalPublicationsV1(paths,plan,write,onDecline){
 if(!Array.isArray(paths)||!paths.length)throw Error("Explicit optional graph cache leaves required");
 const staged=stagings.getStore();if(staged){for(const path of paths)requireBuildGraphStagedPathV1(staged,path);write();for(const path of paths)staged.published?.(resolve(path));return true;}
 const scope=writers.getStore();for(const path of paths)requireRepositoryBuildGraphObservationPathV1(path,"write");if(!scope){write();return true;}
 requireRepositoryBuildGraphWriterV1(scope.workspace);
 const backing=backings.getStore(),isolated=isolatedGraphWriterScopeV1(scope);
 backing?.observeOptionalPublication?.("attempted");
 for(const path of paths){
  requireNativeStoragePathV1(scope.store.root,resolve(path));
  const name=relative(join(scope.store.root,"inference"),resolve(path)).split(sep).join("/");
  if(!isBuildGraphOptionalCachePathV1(name))throw Error("Explicit optional graph cache leaf required");
  if(isolated&&!buildGraphWriterOptionalPathAdmittedV1(isolated,name))throw Error("Original isolated graph optional namespace required");
 }
 const free=nativeStatfsSyncV1(scope.store.root),availableBytes=free.bavail*free.bsize,policy=quotaSchema.definitions.DefaultPolicy.const;
 const decline=reason=>{
  backing?.observeOptionalPublication?.("declined");
  if((reason==="retained-quota"||reason==="disk-headroom")&&!backing&&!scope.optionalReclaimRequested){
   scope.optionalReclaimRequested=true;
   const retained={usedBytes:scope.optionalQuota.usedBytes,targetBytes:policy.lowWaterBytes};
   void import("../../🧹️cache-gc/🚀️launch/🟦️.ts").then(({launchGraphOptionalCollectorV1})=>
    launchGraphOptionalCollectorV1(scope.workspace,availableBytes,{},undefined,retained)).catch(()=>undefined).finally(()=>{scope.optionalReclaimRequested=false;});
  }
  onDecline?.(reason);
  return false;
 };
 const minimum=backing?backing.optionalMinimumAvailableBytes:policy.minimumAvailableBytes;
 if(availableBytes-plan.peakBytes<minimum)return decline("disk-headroom");
 let reason,reservation=scope.optionalQuota.reserve(plan,value=>{reason=value;});
 if(!reservation&&reason==="retained-quota"&&!scope.ledger.unavailable){let observed;try{observed=scope.ledger.observe();}catch(error){if(error?.code==="SQLITE_BUSY"||error?.errcode===5||error?.errno===5)return decline("ledger-contention");throw error;}if(observed.dirty===false&&observed.usedBytes<scope.optionalQuota.usedBytes&&scope.optionalQuota.pendingBytes===0){scope.optionalQuota.adopt(observed.usedBytes,availableBytes);reason=undefined;reservation=scope.optionalQuota.reserve(plan,value=>{reason=value;});}}
 if(!reservation)return decline(reason);
 try{
  if(!scope.ledger.publish(plan,write,decline))return false;
  reservation.commit();
  for(const path of paths)recordBuildGraphOptionalMemberV1(scope.store.root,resolve(path));
  return true;
 }finally{reservation.release();}
}

/** 📇️ Seals a freshly published group leaf into its group's member index (name, size, kind, stamp and the hash of its bytes, taken once, now); a leaf the index cannot take stays unindexed for the background collector and never fails the publication. */
function recordBuildGraphOptionalMemberV1(root,path){try{recordMemberLeafV1({openSync,fstatSync,readSync,writeSync,closeSync,lstatSync,readFileSync},root,path);}catch{}}

/** 🪫️ Reclaims optional leaves and reconciles the running writer with a gated physical recount; reports whether retirement or a lower measured count made progress. */
export async function relieveBuildGraphOptionalQuotaV1(workspace){
 const scope=writers.getStore();if(!scope||!scope.live||scope.ledger.unavailable||resolve(workspace)!==scope.workspace)return false;
 requireRepositoryBuildGraphWriterV1(scope.workspace);
 const retired=await evictOptionalGraphLruV1(scope.workspace,scope.store.root,scope.resource,scope.namespace,scope.phaseControl),observed=scope.ledger.recount();if(!observed)return false;
 const before=scope.optionalQuota.usedBytes,space=nativeStatfsSyncV1(scope.store.root);scope.optionalQuota.rebase(observed.usedBytes,space.bavail*space.bsize);return retired||observed.usedBytes<before;
}

/** 🔌️ Closes retained cache descriptors before releasing original image custody. */
export function registerBuildGraphOptionalHandleV1(close){const scope=writers.getStore();if(!scope)return()=>{};scope.handles.add(close);return()=>{scope.handles.delete(close);};}

const projections=new AsyncLocalStorage();

/** 🪞️ Runs `body` over the project source of a held snapshot while the graph stores stay those of the original workspace: inside it a store entry point that is handed `sourceRoot` (the one folder an inference reads its project from) resolves to `workspace`, the original checkout, so no store, writer custody, cache partition or publication is ever opened in the snapshot. Both roots are absolute and distinct; the snapshot folder is the only path the projection maps, every other path keeps its own custody.
 * @param {string} workspace @param {string} sourceRoot @template T @param {() => Promise<T>} body @returns {Promise<T>} */
export function withBuildGraphProjectSourceV1(workspace,sourceRoot,body){
 const original=resolve(workspace),source=resolve(sourceRoot);
 if(!isAbsolute(workspace)||!isAbsolute(sourceRoot)||source===original)throw Error("Distinct original workspace and project source root required");
 const held=projections.getStore();if(held!==undefined){if(held.workspace===original&&held.sourceRoot===source)return body();throw Error("Nested project source of another snapshot refused");}
 return projections.run(Object.freeze({workspace:original,sourceRoot:source}),body);
}

/** 🪞️ The projection this async context runs under (`{workspace, sourceRoot}`: the original workspace and the held snapshot its project is read from), or undefined outside one; a child process that derives for a read of a snapshot is handed it and opens the same projection, so its paths of the implementation (the library, the provider designation) map to the snapshot as they do in the parent.
 * @see ../../🕸️graph/📥️inference/🔎️owner-discovery/🏭️farm/🧬️schema/🔣️.json */
export function buildGraphProjectSourceViewV1(){const view=projections.getStore();return view===undefined?undefined:{workspace:view.workspace,sourceRoot:view.sourceRoot};}

/** 🪞️ The same file inside the project source of a held snapshot: a path of the original workspace maps to the snapshot folder while a projection is open, every other path (and every path outside a projection) stays as it is. The implementation's own tool scripts live in the original workspace, and a graph that is a function of a snapshot reads them from that snapshot.
 * @param {string} path @returns {string} */
export function projectSourcePathV1(path){
 const view=projections.getStore();if(view===undefined)return path;
 const inside=relative(view.workspace,path);return inside===""||inside.startsWith("..")||isAbsolute(inside)?path:join(view.sourceRoot,inside);
}

/** 🪪️ Resolves only the source root admitted by a live original dataset, and a held snapshot's project source to the original workspace it was captured from. */
function graphDatasetWorkspaceV1(workspace){
 const view=projections.getStore(),root=view!==undefined&&resolve(workspace)===view.sourceRoot?view.workspace:resolve(workspace),fixture=backings.getStore();if(fixture){if(!fixture.live)throw refuseBuildV1("failed","inputs.graph-fixture-lifetime-ended");if(root!==fixture.workspace)throw Error("Graph fixture workspace identity required");return fixture.workspace;}const dataset=datasets.getStore();if(!dataset)return root;
 if(!dataset.live||root!==dataset.workspace&&root!==dataset.sourceRoot)throw Error("Original inference dataset lifetime and source root required");return dataset.workspace;
}

/** 🗂️ Names graph facts inside their sole authored finite backing. */
export function repositoryBuildGraphDataDirectoryV1(workspace,namespace,shared=false){
 if(!schema.enum.includes(namespace))throw Error("Declared bounded graph fact namespace required");const staged=stagings.getStore();if(staged)return join(staged.root,namespace);
 const owner=graphDatasetWorkspaceV1(workspace),fixture=backings.getStore(),root=fixture?join(fixture.root,namespace):machinePathV1(owner,policy.partitions.graph.directory,"m",namespace),dataset=datasets.getStore(),selection=selections.getStore();if(shared&&namespace==="inference")return root;if(namespace==="inference"&&selection){if(!selection.live||selection.workspace!==graphDatasetWorkspaceV1(workspace))throw Error("Original selected inference lifetime required");return join(root,"selections",selection.identity);}if(namespace!=="inference"||!dataset)return root;
 if(!dataset.live||dataset.workspace!==graphDatasetWorkspaceV1(workspace))throw Error("Original inference dataset lifetime required");return join(root,"contexts",dataset.identity);
}

/** 🧭️ Bounds namespace writer lock catalogs independently of graph identity growth. */
export {buildGraphWriterResourceV1,buildGraphPublicationWriterResourceV1} from "./🔒️writer/🟨️.mjs";

/** 📥️ Retains an already-issued Graph reader through its actual private dataset mapping and consumer frame. */
export function withRepositoryBuildGraphConsumerV1(workspace,control,body,withdraw,observe,native){
 requireIssuedResourceControlV1(control);checkResourceLeaseControl(control);requireCurrentRepositoryBuildGraphConsumerV1();
 const root=graphDatasetWorkspaceV1(workspace),run=async(store,actual)=>{
  requireCurrentRepositoryBuildGraphConsumerV1();
  return graphReadScopes.run({workspace:root,store,control:actual},async()=>{const value=await body(store,actual);requireCurrentRepositoryBuildGraphConsumerV1();return value;});
 };
 return withdraw===undefined&&observe===undefined&&native===undefined?withRequiredRepositoryCacheStoreConsumerV1(root,"graph",control,run):withRequiredRepositoryCacheStoreConsumerV1(root,"graph",control,run,withdraw,observe,native);
}

/** 🔐️ Admits only actual live Graph writer or accepted reader custody for issued managed observation paths. */
export function requireRepositoryBuildGraphObservationPathV1(path,mode){
 if(mode!=="read"&&mode!=="write")throw Error("Closed observation path mode required");requireCurrentRepositoryBuildGraphConsumerV1();const classified=classifyRepositoryCacheStoreObservationPathV1(path),reader=mode==="read"?graphReadScopes.getStore():undefined,writer=writers.getStore(),current=reader??writer;if(classified.kind==="ordinary"){if(current)throw Error("Managed observation scope path mismatch");return Object.freeze({kind:"ordinary"});}if(!current)throw Error("Original managed observation custody required");const store=current.store,control=reader?reader.control:writer.phaseControl;requireRepositoryCacheStoreReadCustodyV1(store,current.workspace,"graph");requireIssuedResourceControlInvocationV1(control,store.invocation);requireIssuedResourceControlRefinementV1(store.control,control);checkResourceLeaseControl(control);if(classified.root!==store.root)throw Error("Exact managed observation image required");requireNativeStoragePathV1(store.root,resolve(path));if(mode==="write")requireRepositoryBuildGraphWriterV1(current.workspace);return Object.freeze({kind:"managed",root:store.root,control});
}

/** 🎟️ Holds enforcing storage before any synchronous graph fact producer runs. */
export async function withRepositoryBuildGraphFactStoreV1(workspace,invocation,phaseControl,body){return withGraphFactWriterV1(workspace,invocation,phaseControl,body);}

/** 🪫️ Brings the optional cache down to its low-water mark before a writer inserts, instead of declining every later record: least recently written groups first, each under its own non-blocking writer lease, never the writer's own namespace or lease shard; when the other groups cannot bring it down, the least recently written units of the writer's own group go too, the oldest checkpoint packs of the held selection included (a group full of pinned packs would decline every new one); returns whether anything was retired. */
/** ⏱️ The cancellation of one inline eviction: it ends with the lease control or after the declared budget, so a reader that opens the graph store never waits minutes for a cleanup; what it retired stays retired and the next writer goes on (the ledger declines records only while it is full). */
export function optionalEvictionCancelV1(control,{budgetMilliseconds=quotaSchema.definitions.Protocol.const.inlineEvictionMilliseconds,now=Date.now}={}){const deadline=now()+budgetMilliseconds;return()=>control.signal.aborted||now()>deadline;}
async function evictOptionalGraphLruV1(workspace,root,own,namespace,control){
 const cancelled=optionalEvictionCancelV1(control);
 const{retireBuildGraphOptionalGroupsLruV1,retireBuildGraphOptionalEntriesLruV1,pinnedOptionalUnitsV1}=await import("../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧾️closures/🗂️members/🔎️scan/🟦️.ts"),directory=repositoryLeaseDirectoryV1(workspace),[kind,identity]=namespace?namespace.split(":"):["canonical",""],ownGroup=kind==="selection"?"selections/"+identity:kind==="dataset"?"contexts/"+identity:"canonical";
 const lease=async(group,id)=>{const resource=group==="canonical"?"repository-graph-facts:"+resolve(workspace):buildGraphWriterResourceV1(workspace,group,id);if(resource===own)return undefined;try{return await acquireResourceLease({directory,resource,mode:"exclusive",timeoutMs:0,signal:control.signal,control});}catch(error){checkResourceLeaseControl(control);if(error instanceof Error&&error.message==="Resource lease timed out: "+resource)return undefined;throw error;}};
 const report=await retireBuildGraphOptionalGroupsLruV1(root,{lease},{cancelled,progress:async()=>{checkResourceLeaseControl(control);await control.publish({resource:"repository:graph-optional-lru",mode:"exclusive",elapsedMs:0});await control.yieldContinuation();}},{exclude:[ownGroup]});
 checkResourceLeaseControl(control);
 const lowWater=quotaSchema.definitions.DefaultPolicy.const.lowWaterBytes,entries=!report.cancelled&&!cancelled()&&report.remainingBytes>lowWater?await retireBuildGraphOptionalEntriesLruV1(root,ownGroup,{cancelled,progress:async()=>{checkResourceLeaseControl(control);await control.publish({resource:"repository:graph-optional-lru",mode:"exclusive",elapsedMs:0});await control.yieldContinuation();}},{targetBytes:lowWater,otherBytes:Math.max(0,report.remainingBytes-report.excludedBytes),pins:pinnedOptionalUnitsV1(root,kind==="selection"?ownGroup:undefined),shedCheckpoints:true}):undefined;
 checkResourceLeaseControl(control);return report.retiredFiles>0||(entries?.retiredFiles??0)>0;
}

/** 🔒️ Retains one physical inference namespace while shared quota commits stay short; `options.shared` takes the namespace writer lease as a shared cohort (a plain shared ticket waits for every earlier ticket, held ones included), so several computers of one dataset coexist while a sweep or a headroom recovery (exclusive, no wait) is kept away from all of them.  The least recently written eviction runs for every outermost writer, also for the shared custody of the generation builders (`optionalCaches:false`): the inference records they publish are charged to the quota this writer opens, and a writer that never reclaimed left it full for ever, so every record and farm leaf was declined (ledger at 1073741770 of 1073741824 bytes, no record written since 2026-10-30). */
async function withGraphFactWriterV1(workspace,invocation,phaseControl,body,namespace,options){
 requireCurrentRepositoryBuildGraphConsumerV1();requireIssuedResourceControlInvocationV1(phaseControl,invocation);checkResourceLeaseControl(phaseControl);
 const current=writers.getStore(),owner=graphDatasetWorkspaceV1(workspace),optional=options?.optionalCaches!==false;
 if(current?.workspace===owner&&current.store.invocation===invocation&&(!namespace||current.namespace===namespace)){requireRepositoryBuildGraphWriterV1(workspace);requireIssuedResourceControlRefinementV1(current.phaseControl,phaseControl);const nested={...current,live:true,phaseControl};try{return await writers.run(nested,async()=>{checkResourceLeaseControl(phaseControl);const value=await body(current.store,phaseControl);requireRepositoryBuildGraphWriterV1(workspace);return value;});}finally{nested.live=false;}}
 if(datasets.getStore()||current?.workspace===owner&&current.store.invocation!==invocation)throw Error("Original graph writer invocation identity changed");
 const leasePhase=phaseControl,leases=await openRepositoryCachePartitionV1(workspace,schema.definitions.GraphWriterLeaseProtocol.const.partition,leasePhase);let leaseFailed=false;
 try{return await withRepositoryCommandCustodyV1(workspace,leases,async()=>{
  await leases.recheck();const check=()=>{checkResourceLeaseControl(phaseControl);checkResourceLeaseControl(leasePhase);};check();let maintained=false;
  const maintain=async force=>{
   let selectedTried=false,recoveredRequirement,recoveredFailure;
   for(let again=true;again;){
    again=false;const forced=force;force=false;let shortfall,failure;
    const image=await openRepositoryCachePartitionV1(workspace,"graph",leasePhase);let failed=false;
    try{
     await image.recheck();check();const space=nativeStatfsSyncV1(image.root);
     if(forced||space.bavail*space.bsize<quotaSchema.definitions.DefaultPolicy.const.minimumAvailableBytes){
      maintained=true;
      try{again=await maintainBuildGraphOptionalCachesV1(image,leasePhase);}catch(error){
       const headroom=error?.headroom;
       if(error?.code!=="graph-headroom-shortfall"||!Number.isSafeInteger(headroom?.availableBytes)||!Number.isSafeInteger(headroom?.requiredAvailableBytes)||!Number.isSafeInteger(headroom?.retainedOptionalBytes)||headroom.availableBytes<0||headroom.requiredAvailableBytes<=headroom.availableBytes||headroom.retainedOptionalBytes<0||headroom.retainedOptionalBytes>quotaSchema.definitions.DefaultPolicy.const.maximumBytes)throw error;
       failure=error;shortfall=headroom.requiredAvailableBytes;
      }
      check();
      if(shortfall===undefined&&recoveredRequirement!==undefined){const observed=nativeStatfsSyncV1(image.root);if(observed.bavail*observed.bsize<recoveredRequirement)throw recoveredFailure;}
      if(!forced&&shortfall===undefined){const{launchGraphOptionalCollectorV1}=await import("../../🧹️cache-gc/🚀️launch/🟦️.ts");await launchGraphOptionalCollectorV1(workspace,nativeStatfsSyncV1(image.root).bavail*nativeStatfsSyncV1(image.root).bsize);}
     }else{
      const{launchGraphOptionalCollectorV1}=await import("../../🧹️cache-gc/🚀️launch/🟦️.ts");await launchGraphOptionalCollectorV1(workspace,space.bavail*space.bsize);await image.recheck();check();
     }
    }catch(error){failed=true;throw error;}finally{try{await image.close();}catch(error){if(!failed)throw error;}}
    if(shortfall!==undefined){
     if(selectedTried)throw failure;
     selectedTried=true;check();const recovery=await openRepositoryCachePartitionV1(workspace,"graph",leasePhase);let recoveryFailed=false,result;
     try{await recovery.recheck();check();result=await recoverRepositoryCachePartitionSelectedHeadroomV1(workspace,recovery,leasePhase,{minimumAvailableBytes:shortfall,wait:false});check();}catch(error){recoveryFailed=true;throw error;}finally{try{await recovery.close();}catch(error){if(!recoveryFailed)throw error;}}
     check();if(result?.acquired!==true||!Number.isSafeInteger(result.availableBytes)||result.availableBytes<shortfall)throw failure;
     recoveredRequirement=shortfall;recoveredFailure=failure;force=true;again=true;
    }
   }
  };
  if(!current&&optional)await maintain(false);
  const resource=namespace?buildGraphWriterResourceV1(workspace,...namespace.split(":")):"repository-graph-facts:"+resolve(workspace),request={directory:repositoryLeaseDirectoryV1(workspace),resource,mode:options?.shared===true?"shared":"exclusive",...(options?.shared===true?{sharedCohort:true}:{}),owner:randomBytes(16).toString("base64url"),control:leasePhase,signal:leasePhase.signal};
  for(;;){
   const result=await withRepositoryCacheStoreV1(workspace,"graph",invocation,leasePhase,async(original,actualControl)=>{
    const checkActual=()=>{check();requireIssuedResourceControlRefinementV1(leasePhase,actualControl);checkResourceLeaseControl(actualControl);};checkActual();
    let held;try{held=await acquireQueuedResourceLease({...request,timeoutMs:0});}catch(error){checkActual();if(error instanceof Error&&error.message==="Resource lease timed out: "+resource){if(current)throw Error("Nested graph writer cannot wait for a different namespace");return{waiting:true};}throw error;}
    let primary;
    try{
     await leases.recheck();checkActual();
     await original.recheck();checkActual();const status=statSync(original.root);let ledger=await openOriginalGraphLedgerV1(workspace,original,actualControl),failed=false;
     try{
      checkActual();let observed=ledger.opening;if(!current&&!ledger.unavailable&&observed.usedBytes>quotaSchema.definitions.DefaultPolicy.const.lowWaterBytes){await evictOptionalGraphLruV1(workspace,original.root,resource,namespace,actualControl);checkActual();observed=ledger.recount()||observed;}const space=nativeStatfsSyncV1(original.root);
      if(optional&&!current&&!maintained&&!ledger.unavailable&&buildGraphOptionalRetirementDueV1(observed.usedBytes,space.bavail*space.bsize))return{again:true};
      const optionalQuota=current?.store.invocation===invocation?current.optionalQuota:createBuildGraphOptionalQuotaV1({maximumBytes:quotaSchema.definitions.DefaultPolicy.const.maximumBytes,usedBytes:observed.usedBytes,availableBytes:space.bavail*space.bsize,minimumAvailableBytes:quotaSchema.definitions.DefaultPolicy.const.minimumAvailableBytes},()=>{checkActual();requireRepositoryBuildGraphWriterV1(workspace);}),store=original,scope={workspace:resolve(workspace),store,device:status.dev,inode:status.ino,live:true,handles:new Set(),ledger,optionalQuota,namespace,resource,phaseControl:actualControl};
      try{return{value:await writers.run(scope,async()=>{let failed=false;try{const value=await body(store,actualControl);checkActual();return value;}catch(error){failed=true;throw error;}finally{let closeFailed=false,failure;for(const close of scope.handles)try{close();}catch(error){if(!closeFailed){closeFailed=true;failure=error;}}if(closeFailed&&!failed)throw failure;}})};}finally{scope.live=false;}
     }catch(error){failed=true;throw error;}finally{try{ledger.close();}catch(error){if(!failed)throw error;}}
    }catch(error){primary={error};throw error;}finally{try{held.release();}catch(error){if(!primary)throw error;if(primary.error instanceof Error&&Object.isExtensible(primary.error))try{Object.defineProperty(primary.error,"graphWriterLeaseReleaseFailure",{value:error});}catch{}}}
   });
   await leases.recheck();check();
   if(result.waiting){let primary;const held=await acquireQueuedResourceLease(request);try{check();}catch(error){primary={error};throw error;}finally{try{held.release();}catch(error){if(!primary)throw error;}}continue;}
   if(result.again){await maintain(true);continue;}
   return result.value;
  }
  });}catch(error){leaseFailed=true;throw error;}finally{try{await leases.close();}catch(error){if(!leaseFailed)throw error;}}
}

/** 🔒️ Refuses graph fact publication outside live original fixed-volume custody. */
export function requireRepositoryBuildGraphWriterV1(workspace){
 requireCurrentRepositoryBuildGraphConsumerV1();const current=writers.getStore();if(!current?.live||current.workspace!==graphDatasetWorkspaceV1(workspace))throw Error("Original bounded graph writer custody required");checkScriptInvocation(current.store.invocation);requireIssuedResourceControlInvocationV1(current.phaseControl,current.store.invocation);requireIssuedResourceControlRefinementV1(current.store.control,current.phaseControl);checkResourceLeaseControl(current.phaseControl);const actual=statSync(current.store.root);if(actual.dev!==current.device||actual.ino!==current.inode)throw Error("Original bounded graph writer volume changed");
}

/** 📁️ Admits the closed fact directory on the original mounted device before a writer follows it. */
export function repositoryBuildGraphWriterDirectoryV1(workspace,namespace,shared=false){
 const staged=stagings.getStore();if(staged){if(!schema.enum.includes(namespace)||namespace==="admission")throw Error("Declared staged graph fact namespace required");const path=join(staged.root,namespace);mkdirSync(path,{recursive:true});return path;}
 requireRepositoryBuildGraphWriterV1(workspace);const current=writers.getStore(),isolated=isolatedGraphWriterScopeV1(current);if(isolated&&!buildGraphWriterDirectoryAdmittedV1(isolated,namespace))throw Error("Original isolated graph directory required");const path=repositoryBuildGraphDataDirectoryV1(workspace,namespace,shared);requireNativeStoragePathV1(current.store.root,path);try{mkdirSync(path);}catch(error){if(error?.code!=="EEXIST")throw error;}const status=lstatSync(path);if(!status.isDirectory()||status.isSymbolicLink()||status.dev!==current.device)throw Error("Original bounded graph fact directory required");return path;
}

/** 🎯️ Separates mutable selected facts inside the original fixed-volume writer custody. */
export async function withRepositoryBuildGraphSelectionV1(workspace,invocation,phaseControl,identity,body,options){
 requireIssuedResourceControlInvocationV1(phaseControl,invocation);checkResourceLeaseControl(phaseControl);
 if(!/^[a-f0-9]{64}$/u.test(identity)||selections.getStore()||datasets.getStore())throw Error("Closed original selected graph scope required");
 return withGraphFactWriterV1(workspace,invocation,phaseControl,async(store,actualControl)=>{
  const base=repositoryBuildGraphWriterDirectoryV1(workspace,"inference"),directories=[join(base,"selections"),join(base,"selections",identity)];
  for(const path of directories){requireNativeStoragePathV1(store.root,path);try{mkdirSync(path);}catch(error){if(error?.code!=="EEXIST")throw error;}const status=lstatSync(path);if(!status.isDirectory()||status.isSymbolicLink()||status.dev!==writers.getStore().device)throw Error("Original selected graph directory required");}
  const selection={workspace:resolve(workspace),identity,live:true};try{return await selections.run(selection,()=>body(store,actualControl));}finally{selection.live=false;}
 },"selection:"+identity,options);
}

/** 🧬️ Admits a portable dataset identity without accepting filesystem or ambient authority. */
export function readBuildInferenceDatasetV1(value){
 if(validateJsonSchemaSubset(datasetSchema,value,schema).length)throw Error("Closed original inference dataset required");return Object.freeze({version:1,identity:value.identity,sourceRoot:value.sourceRoot});
}

/** 🧷️ Holds one logical inference namespace inside the actual original graph backing. */
export async function withRepositoryBuildInferenceDatasetV1(workspace,invocation,phaseControl,value,body){
 requireIssuedResourceControlInvocationV1(phaseControl,invocation);checkResourceLeaseControl(phaseControl);
 const dataset=readBuildInferenceDatasetV1(value);if(datasets.getStore())throw Error("Nested inference dataset refused");const actual=resolve(workspace),sourceRoot=resolve(actual,dataset.sourceRoot),distance=relative(actual,sourceRoot);if(sourceRoot.length>256||[...sourceRoot].length>256||!distance||distance===".."||distance.startsWith(".."+sep)||isAbsolute(distance)||dataset.sourceRoot.split("/").some(part=>!part||part==="."||part===".."))throw Error("Original inference dataset source root required");for(let path=sourceRoot;;path=dirname(path)){const status=lstatSync(path);if(!status.isDirectory()||status.isSymbolicLink())throw Error("Original inference dataset real source ancestry required");if(path===actual)break;}
 return withGraphFactWriterV1(workspace,invocation,phaseControl,async(store,actualControl)=>{
  const base=repositoryBuildGraphWriterDirectoryV1(workspace,"inference"),directory=join(base,"contexts",dataset.identity);
  {for(const path of[join(base,"contexts"),directory]){requireNativeStoragePathV1(store.root,path);try{mkdirSync(path);}catch(error){if(error?.code!=="EEXIST")throw error;}const status=lstatSync(path);if(!status.isDirectory()||status.isSymbolicLink()||status.dev!==writers.getStore().device)throw Error("Original inference dataset directory required");}
   const scope={workspace:actual,sourceRoot,identity:dataset.identity,live:true},pending=new Set();let retirement;
   const retire=()=>{requireRepositoryBuildGraphWriterV1(workspace);if(!scope.live||datasets.getStore()!==scope)throw Error("Original inference dataset retirement lifetime required");if(retirement)return retirement;const operation=(async()=>{requireNativeStoragePathV1(store.root,directory);const status=lstatSync(directory);if(!status.isDirectory()||status.isSymbolicLink()||status.dev!==writers.getStore().device)throw Error("Original inference dataset retirement directory required");const writer=writers.getStore(),deadline=Date.now()+ledgerBusyLimitMsV1,resource="repository-graph-optional-ledger:"+actual;for(;;){const remaining=deadline-Date.now();if(remaining<=0)return;let lease;try{lease=await acquireQueuedResourceLease({directory:repositoryLeaseDirectoryV1(workspace),resource,mode:"exclusive",owner:randomBytes(16).toString("base64url"),control:actualControl,signal:actualControl.signal,timeoutMs:remaining});}catch(error){checkResourceLeaseControl(actualControl);if(error instanceof Error&&error.message==="Resource lease timed out: "+resource)return;throw error;}try{writer.ledger.retire(()=>rmSync(directory,{recursive:true}));return;}catch(error){if(error?.code!=="SQLITE_BUSY"&&error?.errcode!==5&&error?.errno!==5)throw error;checkResourceLeaseControl(actualControl);}finally{lease.release();}await actualControl.publish({resource:"repository-graph-optional-retirement",mode:"exclusive",elapsedMs:0});await new Promise(resolveWait=>setTimeout(resolveWait,Math.min(50,Math.max(0,deadline-Date.now()))));checkResourceLeaseControl(actualControl);}})();retirement=operation;pending.add(operation);void operation.then(()=>pending.delete(operation),()=>{});return operation;};
   try{return await datasets.run(scope,async()=>{let failed=false;try{return await body({root:directory,retire},actualControl);}catch(error){failed=true;throw error;}finally{const results=await Promise.allSettled(pending);if(!failed){const failure=results.find(row=>row.status==="rejected");if(failure)throw failure.reason;}}});}finally{scope.live=false;}

  }
 },"dataset:"+dataset.identity);
}

/** 🫧️ Reclaims only quiescent isolated optional namespaces under their actual fact writers and durable ledger. */
export async function recoverBuildGraphOptionalScopesHeadroomV1(workspace,image,control,request){
 requireCurrentRepositoryBuildGraphConsumerV1();if(validateJsonSchemaSubset(quotaSchema.definitions.Headroom,request,schema).length)throw Error("Closed scoped optional headroom required");request=Object.freeze({minimumAvailableBytes:request.minimumAvailableBytes});const partition=repositoryCacheBudgetV1(workspace).partitions.graph,leaseDirectory=repositoryLeaseDirectoryV1(workspace);requireNativePlatformImageBindingV1(image,control,{directory:partition.directory,leaseDirectory,filesystemBytes:partition.filesystemBytes,maximumPhysicalBytes:partition.capacityBytes});checkResourceLeaseControl(control);await image.recheck();const maintenance=await image.withExclusiveMaintenance({version:1,wait:false},async(_port,custody)=>{requireNativePlatformImageWriterV1(image,custody);const value=await retireBuildGraphOptionalGroupsHeadroomV1(image,custody,request);checkResourceLeaseControl(custody.control);await image.recheck();const free=nativeStatfsSyncV1(image.root);return Object.freeze({availableBytes:free.bavail*free.bsize,retiredBytes:value.retiredBytes,retiredFiles:value.retiredFiles});});checkResourceLeaseControl(control);const result=Object.freeze(maintenance.acquired?{consumed:true,acquired:true,...maintenance.value}:{consumed:true,acquired:false,retiredBytes:0,retiredFiles:0});if(validateJsonSchemaSubset(schema.definitions.ScopedOptionalRecoveryResult,result,schema).length)throw Error("Closed scoped optional recovery result required");return result;
}

/** 🧭️ Retains a fixed disposable Graph backing under genuine Original diagnostics funding and private reader issuance. */
async function withFixedRepositoryBuildGraphFixtureV1(workspace,invocation,phaseControl,body,publication){
 requireIssuedResourceControlInvocationV1(phaseControl,invocation);checkResourceLeaseControl(phaseControl);requireCurrentRepositoryBuildGraphConsumerV1();if(typeof body!=="function")throw Error("Graph fixture body required");workspace=graphDatasetWorkspaceV1(workspace);
 return withRepositoryCacheStoreV1(workspace,"diagnostics",invocation,phaseControl,(parent,actual)=>withRepositoryCacheGraphFixtureV1(parent,invocation,async native=>{
  const fixturePolicy={...graphFixtureSchema.definitions.Policy.const,...(publication?graphFixtureSchema.definitions.PublicationPolicy.const:{})},scope={workspace,root:native.root,get image(){return native.image;},invocation,control:native.control,live:true,accepting:true,optionalAttempts:0,optionalDeclined:0,observeOptionalPublication(kind){this[kind==="declined"?"optionalDeclined":"optionalAttempts"]++;},optionalMinimumAvailableBytes:fixturePolicy.optionalMinimumAvailableBytes},pending=new Set();let operations=0,maintenance=false,childFailed=false,childFailure;
  if([scope.root,join(scope.root,"build-input-closures","f".repeat(64)+".json"),join(scope.root,"build-lock-closures","f".repeat(64)+".json")].some(path=>path.length>fixturePolicy.maximumPathUnits))throw Error("Graph fixture path exceeds256 units");
  const accept=(kind,run)=>{try{if(!scope.live||!scope.accepting)throw refuseBuildV1("failed","inputs.graph-fixture-lifetime-ended");checkResourceLeaseControl(native.control);if(typeof run!=="function"||++operations>fixturePolicy.maximumOperations||pending.size>=fixturePolicy.maximumPending)throw refuseBuildV1("invalid","inputs.bounded-graph-fixture-operation-required");if(maintenance||kind==="maintenance"&&pending.size)throw refuseBuildV1("failed","inputs.graph-fixture-has-accepted-readers-or-writers");if(kind==="maintenance")maintenance=true;const task=Promise.resolve().then(run);pending.add(task);void task.then(()=>{pending.delete(task);if(kind==="maintenance")maintenance=false;},error=>{if(!childFailed){childFailed=true;childFailure=error;}pending.delete(task);if(kind==="maintenance")maintenance=false;});return task;}catch(error){return Promise.reject(error);}};
  const fixture=Object.freeze({root:scope.root,sourceRoot:workspace,get image(){return native.image;},optionalPublications:()=>{if(!scope.live||backings.getStore()!==scope)throw refuseBuildV1("failed","inputs.graph-fixture-lifetime-ended");return Object.freeze({attempts:scope.optionalAttempts,declined:scope.optionalDeclined});},
   withConsumer:run=>accept("reader",()=>native.withReader((_store,control)=>withRepositoryBuildGraphConsumerV1(workspace,control,run))),
   withWriter:run=>accept("writer",()=>native.withReader(async(store,control)=>{
    const leaseDirectory=repositoryLeaseDirectoryV1(workspace),lease=await acquireQueuedResourceLease({directory:leaseDirectory,resource:"repository-graph-fixture-writer:"+scope.root,mode:"exclusive",owner:randomBytes(12).toString("hex"),signal:control.signal,control});let ledger,failed=false;
    try{ledger=await openBuildGraphOptionalLedgerV1({image:native.image,control,leaseDirectory,maximumBytes:fixturePolicy.optionalMaximumBytes,minimumAvailableBytes:fixturePolicy.optionalMinimumAvailableBytes});const status=lstatSync(store.root),space=nativeStatfsSyncV1(store.root),optionalQuota=createBuildGraphOptionalQuotaV1({maximumBytes:fixturePolicy.optionalMaximumBytes,usedBytes:ledger.observe().usedBytes,availableBytes:space.bavail*space.bsize,minimumAvailableBytes:fixturePolicy.optionalMinimumAvailableBytes},()=>checkResourceLeaseControl(control)),writer={workspace,store,device:status.dev,inode:status.ino,live:true,handles:new Set(),ledger,optionalQuota,phaseControl:control};
     try{return await writers.run(writer,async()=>{let bodyFailed=false;try{return await withRepositoryBuildGraphFactStoreV1(workspace,invocation,control,run);}catch(error){bodyFailed=true;throw error;}finally{let closeFailed=false,closeFailure;for(const close of writer.handles)try{close();}catch(error){if(!closeFailed){closeFailed=true;closeFailure=error;}}if(closeFailed&&!bodyFailed)throw closeFailure;}});}finally{writer.live=false;}
    }catch(error){failed=true;throw error;}finally{let cleanupFailed=false,cleanupFailure;try{ledger?.close();}catch(error){cleanupFailed=true;cleanupFailure=error;}try{lease.release();}catch(error){if(!cleanupFailed){cleanupFailed=true;cleanupFailure=error;}}if(cleanupFailed&&!failed)throw cleanupFailure;}
   })),
   withMaintenance:run=>accept("maintenance",async()=>{const result=await native.withMaintenance(async(image,custody)=>{if(custody.kind!=="kernel-ex")throw refuseBuildV1("invalid","inputs.graph-fixture-actual-kernel-writer-required");requireNativePlatformImageWriterV1(image,custody);return run(image,custody);});if(!result.acquired)throw refuseBuildV1("failed","inputs.graph-fixture-maintenance-remained-busy");return result.value;}),probeMaintenanceDeferral:()=>accept("maintenance",()=>native.probeMaintenanceDeferral())});
  return backings.run(scope,async()=>{let value,failed=false,failure;try{value=await body(fixture);}catch(error){failed=true;failure=error;}finally{scope.accepting=false;while(pending.size)await Promise.allSettled([...pending]);scope.live=false;}if(failed)throw failure;if(childFailed)throw childFailure;return value;});
 }));
}

/** 🪺️ Issues the fixed zero-quota diagnostic Graph for declined optional publication laws. */
export function withRepositoryBuildGraphFixtureV1(workspace,invocation,phaseControl,body){return withFixedRepositoryBuildGraphFixtureV1(workspace,invocation,phaseControl,body,false);}

/** 📦️ Issues the fixed one-MiB diagnostic Graph for genuine optional publication and retirement laws. */
export function withRepositoryBuildGraphPublicationFixtureV1(workspace,invocation,phaseControl,body){return withFixedRepositoryBuildGraphFixtureV1(workspace,invocation,phaseControl,body,true);}
