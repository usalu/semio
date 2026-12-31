import {rebaseGraphScriptsV1,rebaseOwnerScriptsV1} from "./🔁️root-rebase/🟦️.ts";
import{readNativeStorageReservationPolicyV1}from"../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🟦️.ts";
import type {BuildGraphV1} from "../📋️model/🟦️.ts";
import {staleOwnerRowsReportV1} from "./🔬️stale-report/🟦️.ts";
import {buildGraphRetryDiagnosticV1,sealVerdictV1,reportSealV1} from "../🔁retry/🟨️.mjs";
import {REVISION_POLICY_V1,captureBoundedSourceRevisionV1,clearPinnedAuthorityV1,physicalSourceOriginV1,withImplementationPinV1,type PhysicalSourceModuleMetaV1} from "../../📥️inputs/🔏️revision/🟨️.mjs";
import * as observationV1 from "../../👁️observation/🟨️.mjs";
import {decodeAuthorityObservationsV1,distinctObservationRowsV1,encodeAuthorityObservationsV1} from "../../👁️observation/🔢️row-table/🟨️.mjs";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {buildGraphProjectSourceViewV1,repositoryBuildGraphWriterDirectoryV1,withBuildGraphProjectSourceV1,withRepositoryBuildGraphConsumerV1} from "../../📥️inputs/💾️storage/🟨️.mjs";
import {settleOwnerRegistryV1,withOwnerRegistryCustodyV1,type RegistryCarryV1,type RoundBudgetV1} from "./🧭️registry-follow/🟦️.ts";
import {staleOwnerManifestFailureV1} from "./🥀️stale-manifest/🟦️.ts";
import {ownerRegistryDigestV1,askOwnerRegistryV1,registryAskV1} from "../🧾️registry-reads/🟨️.mjs";
import {admitSelectedBuildOwnersV1} from "../🚪️admission/💰️budget/🟦️.ts";
import {readBuildOwnerRegistryV1,readBuildGraphSelectionV1,closeBuildOwnerAdmissionV1,buildGraphScopeKeyV1,type BuildGraphSelectionV1,type OwnerObservationRequestV1,type BuildOwnerRegistryV1,type BuildOwnerAdmissionV1,type BuildOwnerAdmissionFactsV1,type BuildOwnerInputEffectsV1} from "../🚪️admission/🟦️.ts";
import {selectLiteralBuildProjectsV1} from "../../🧭️selection/📥️options/🟦️.ts";
import {readdir,readFile,open,mkdir,writeFile,rename,lstat,rm} from "node:fs/promises";
import {constants,existsSync} from "node:fs";
import {nativeStatfsSyncV1} from "../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";
/** 🧷️ Owner checkpoints are progress: they are written outside the optional cache quota and give way only when the disk would drop below this much free space. */
const PROGRESS_MINIMUM_AVAILABLE_BYTES_V1=2*1024**3;
import {withArtifactDescriptorV1} from "../../../../../../../🔨️modules/📁️filesystem/🧾️observation/📁️descriptor/🟦️.ts";
import {join,dirname,isAbsolute} from "node:path";
import {randomUUID,randomBytes,createHash} from "node:crypto";
import {validateJsonSchemaSubset} from "../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {checkScriptInvocation,advanceScriptInvocation,requireIssuedResourceControlInvocationV1,type ScriptInvocation} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {acquireQueuedResourceLease} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {withRepositoryCacheStoreV1,type RepositoryCacheStoreV1} from "../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🟦️.ts";
import {withRepositoryBuildGraphSelectionV1} from "../../📥️inputs/💾️storage/🟨️.mjs";
import {requireNativeStoragePathV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";
import {decodeGraphRecordsV1} from "../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📇️records/🟨️.mjs";
import {readGenerationExternalInputsV1,resolveGenerationExternalInputV1,canonicalJsonV1 as canonicalGenerationJsonV1} from "../🕰️generations/🟨️.mjs";
import {loadGenerationGraphV1,type GenerationLoadStatsV1} from "../🕰️generations/🔌️load/🟨️.mjs";
import {graphSnapshotPolicyV1,GRAPH_LIMITS_V1,graphDeclarationV1,graphPinSchemaV1,buildGraphProducerAuthorityV1,loadedGraphModuleAuthorityV1,loadedGraphAdmissionFormatV1,graphSelfUrlsV1} from "../🔐️authority/🟦️.ts";
import {openProgressOwnerCheckpointV1,progressHeadroomVerdictV1} from "./💾️owner-checkpoint/🟦️.ts";
import {createOwnerRecycleV1,inventoryHandoverV1} from "./♻️owner-recycle/🟦️.ts";
import {pinInflightOptionalGroupV1} from "../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧾️closures/🗂️members/🔎️scan/🟦️.ts";
import {openOwnerVouchV1,vouchedOwnerV1,immutableJournalFeedV1} from "./🪪️owner-vouch/🟦️.ts";
import {movedRowRuleV1} from "./🎯️moved-scope/🟦️.ts";
import {forgetPersistedPathsV1,readForgottenPathsV1,rowsForgottenV1} from "./🪦️forgotten-paths/🟦️.ts";
import {createPassReuseV1} from "./♻️pass-reuse/🟦️.ts";
import type {TakenMemoV1} from "../📥️inference/📦️project-nodes/♻️taken-memo/🟨️.mjs";
import {followBoundV1,settleInventoryRoundsV1,type InventoryVolatileV1} from "./🔁️inventory-rounds/🟦️.ts";
import {journalCleanRowsV1,journalMembershipRecordsV1,readJournalAttestationV1,writeJournalAttestationV1,type JournalCleanV1,type JournalFeedV1,type JournalRowsV1} from "./🗞️journal-clean/🟦️.ts";
import {createStringSharingV1} from "./🪢️string-sharing/🟦️.ts";
import {createMemoryReleaseV1} from "../../🧠️memory/🫧️release/🟨️.mjs";
import {graphInventoryTextV1,graphRetryTextV1,graphSettleTextV1,graphDirtyTextV1,graphVolatileTextV1,membershipChangePathsV1,followedPathsV1,untoleratedFollowedPathsV1} from "./🧲️membership-follow/🟦️.ts";
import {awaitPlannerQuietV1} from "./🔕️settle-quiet/🟦️.ts";
import {idleChangeTextV1,idleChangeV1} from "./💤️idle-change/🟦️.ts";
import {createPlanPinV1,planPinRootsV1,planPinDeferredTextV1} from "./📌️plan-pin/🟦️.ts";
import {fileURLToPath} from "node:url";
import {churnOfFailureV1,observeOwnerWithRetryV1,ownerWithheldTextV1,stableOwnerFailureHoldsV1} from "./🛟️owner-isolation/🟦️.ts";
import {askOwnerHalvesV1,ownerQuestionSuffixV1,type OwnerQuestionV1} from "./🧩️owner-halves/🟦️.ts";
import {createPartialSegmentWriterV1,seedPartialSegmentsV1} from "./🧠️admission-memo/🧩️segments/🟦️.ts";
import {admissionMemoObservationDigestV1,readAdmissionMemoV1,writeAdmissionMemoV1,packAdmissionMemoV1,packPartialAdmissionMemoV1,partialAdmissionMemoTextV1,ownersOfAdmissionMemoV1} from "./🧠️admission-memo/🟦️.ts";
import {seedFromSiblingMemosV1} from "./🌱️sibling-seed/🟦️.ts";
import {createSiblingReseedV1} from "./🔄️sibling-reseed/🟦️.ts";
import {rebaseRowsBetweenRootsV1} from "../../👁️observation/🏚️relocation/🟨️.mjs";
import {snapshotLaneRootsV1} from "../../📸️snapshot/🛤️lane-roots/🟦️.ts";
import {createOwnerFactsPagesV1,ownerFactsResidentCharactersV1} from "./📚️owner-facts-pages/🟦️.ts";
import {createPackedRowListBuilderV1,packRowListV1,sharedPackedRowStoreV1,type PackedRowListV1} from "../../🧠️memory/🗜️packed-rows/🟨️.mjs";
import {SLICE_RECYCLE_POLICY_V1} from "../../🧠️memory/♻️recycle/🟨️.mjs";
import {describeCollectionV1,registerSliceCollectionsV1,registerSliceReportSourceV1,sliceReadStepV1,sliceReadWaitStepV1} from "../../🧠️memory/📋️slice-report/🟨️.mjs";
import sourceAuthoritySchema from "../../🧬️schema/📥️authority.json" with {type:"json"};
import sliceReportSchema from "../../🧠️memory/📋️slice-report/🧬️schema/🔣️.json" with {type:"json"};
import {loadSelectedThroughFleetV1} from "./🤝️selected-exchange/🔌️attempt/🟦️.ts";
import {portableInputs,buildGraphMembersV1,workspaceBuildFilesV1,buildGraphMembershipV1,buildGraphPresentMembersV1,buildGraphWitnessedMembersV1,buildGraphSourceFactsHoldV1} from "../📁️workspace/🟦️.ts";
import {readBuildGraphV1,buildGraphPathV1} from "../📜️contract/🟦️.ts";
import {withCurrentBuildGraphV1} from "../🔎️queries/🟦️.ts";
import {inventoryDirectoriesV1} from "../🕊️release/🟦️.ts";
import {discoverBuildGraphV1} from "../🧭️discovery/🟦️.ts";
import {generationHostV1,requireEqualBuildGraphsV1} from "../🕰️host/🟦️.ts";
import {buildGraphAuthorityRootV1,buildGraphGenerationReadV1} from "./🚏️route/🟦️.ts";
import {boundGenerationPinV1} from "../📍️pin/🟦️.ts";
import {readSealedSelectionV1} from "../🔭️sealed-selection/🟦️.ts";
import {withBuildGraphStateV1,type BuildGraphCriticalV1} from "../🛑️custody/🟦️.ts";
const PLAN_PIN_ROOTS_V1=planPinRootsV1(dirname(fileURLToPath(physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL))),2);


type OwnerRegistryInvalidationV1={readonly kind:"invalidated";readonly reason:"owner-registry"};

const ownerRegistryInvalidationV1:OwnerRegistryInvalidationV1=Object.freeze({kind:"invalidated",reason:"owner-registry"});

const buildGraphErrorCodeV1=(error:unknown):unknown=>error!==null&&typeof error==="object"&&"code" in error?error.code:undefined;

const isOwnerRegistryInvalidationV1=(value:unknown):value is OwnerRegistryInvalidationV1=>value===ownerRegistryInvalidationV1;

/** 🫧️ The release of memory between two owners, at the end of a settle round and before a seal (a pause there is harmless): a full collection and a shrink while the process holds far more than its live heap, or while the late-freed external memory is a large share of its footprint, at most once per declared interval, each said on the service log with what it freed and counted in the slice report (`release`).
 * @see ../../🧠️memory/🫧️release/🟨️.mjs */
const memoryReleaseV1=createMemoryReleaseV1({report:row=>{process.stderr.write("[slice-release] "+JSON.stringify(row)+"\n");}});
registerSliceReportSourceV1("release",()=>memoryReleaseV1.stats());

/** 🕯️ The admission facts of the owners this process observed, each with the rows that observation consumed: a later attempt of the same read asks for the same owner again, and a memo whose rows still hold answers without observing it, so one edit re-observes the owners whose rows it touched and no others.
 * @see ../../🧪️tests/🕸️graph/🩹️repair-rounds */
const ownerFactsMemoV1=new Map<string,{facts:unknown;readonly rows:readonly unknown[]}>();

/** 📚️ Keeps the facts of the memo entries out of the heap beyond a budget that is a share of the live-heap threshold of a slice worker (`SEMIO_SLICE_RECYCLE_HEAP_MB`, else the declared policy): every entry is written to a page file of the process and read back on use, least recently used facts leave the heap first.
 * @see ./📚️owner-facts-pages/🟦️.ts */
const ownerFactsPagesV1=createOwnerFactsPagesV1({residentCharacters:ownerFactsResidentCharactersV1(Number(process.env[SLICE_RECYCLE_POLICY_V1.heapEnvironment])||SLICE_RECYCLE_POLICY_V1.heapMegabytes,GRAPH_LIMITS_V1.ownerFactsResidentHeapDivisor,GRAPH_LIMITS_V1.ownerFactsHeapBytesPerCharacter),maximumPageBytes:GRAPH_LIMITS_V1.ownerFactsPagesMaximumBytes,rows:sharedPackedRowStoreV1()});

/** 📏️ What the owner memo holds, for the slice memory report: its entries, and its distinct rows beside the row references its entries hold (equal when every entry shares one instance per row).
 * @see ../../🧠️memory/📋️slice-report/🟨️.mjs */
registerSliceCollectionsV1("owner-facts",()=>{let held=0;for(const entry of ownerFactsMemoV1.values())held+=ownerFactsPagesV1.rowCount(entry)??entry.rows.length;const packed=ownerFactsPagesV1.stats();const store=sharedPackedRowStoreV1().stats();return [{name:"graph:ownerFactsMemo ("+packed.resident+" resident facts, "+packed.paged+" paged)",entries:ownerFactsMemoV1.size,sample:()=>[]},{name:"graph:ownerFactsMemoRows ("+held+" held as ids, "+store.rows+" packed rows, "+Math.round(store.bytes/1048576)+" MB)",entries:held,sample:()=>[]}];});

function rememberOwnerFactsV1(key:string,entry:{facts:unknown;readonly rows:readonly unknown[]}):void{
  forgetOwnerFactV1(key);ownerFactsMemoV1.set(key,entry);ownerFactsPagesV1.admit(entry);
  while(ownerFactsMemoV1.size>GRAPH_LIMITS_V1.ownerFactsMemoEntries)forgetOwnerFactV1(ownerFactsMemoV1.keys().next().value as string);
}

function forgetOwnerFactV1(key:string):void{
  const entry=ownerFactsMemoV1.get(key);if(entry===undefined)return;
  ownerFactsMemoV1.delete(key);ownerFactsPagesV1.release(entry);
}

/** 🧲️ The admission facts of one scope this process remembers and the way a generation of the fleet or the admission memo seeds them: the key text of a fact names the scope, the admission format of this process and the question, so a fact of another machine is stored under this format.
 * @see ./🤝️selected-exchange/🔌️attempt/🟦️.ts */
export const selectedAdmissionFactsV1={
  suffixes(scope:string):string[]{const prefix=scope+"\0"+loadedGraphAdmissionFormatV1+"\0";return [...ownerFactsMemoV1.keys()].filter(key=>key.startsWith(prefix)).map(key=>key.slice(prefix.length));},
  entries(scope:string):readonly {suffix:string;readonly facts:unknown;rows:readonly unknown[];readonly ids:Uint32Array|undefined;factsText():string|undefined}[]{const prefix=scope+"\0"+loadedGraphAdmissionFormatV1+"\0";return [...ownerFactsMemoV1].filter(([key])=>key.startsWith(prefix)).map(([key,entry])=>({suffix:key.slice(prefix.length),get facts(){return ownerFactsPagesV1.facts(entry);},get rows(){return entry.rows;},get ids(){return ownerFactsPagesV1.rowIds(entry);},factsText(){return ownerFactsPagesV1.text(entry);}}));},
  seed(scope:string,suffix:string,facts:unknown,rows:readonly unknown[],root?:string,lanes:readonly string[]=[]):void{const named=root===undefined?rows:observationV1.rebaseGlobalRowsV1(rows,root),moved=root===undefined?named:rebaseRowsBetweenRootsV1(named as never,lanes,root);rememberOwnerFactsV1(scope+"\0"+loadedGraphAdmissionFormatV1+"\0"+suffix,{facts:root===undefined?facts:rebaseOwnerScriptsV1(facts,root,lanes),rows:observationV1.shareObservationRowsV1((Object.isFrozen(moved)?[...moved]:moved) as unknown[])});}
};

/** 🧩️ Appends the owner facts this process holds for `scope` and has not written yet (discovered here, in a farm or giant child, restored or seeded) as one partial memo segment through `writer`: the read that is still running or that failed leaves its work to the next one, and the cost is the new owners. Answers how many owners the segments hold and whether the segment was published, or the reason it was not (never throws).
 * @see ./🧠️admission-memo/🧩️segments/🟦️.ts
 * @see ./🧠️admission-memo/🧪️tests/🧩️partial-publish/🟦️.ts */
export async function publishPartialAdmissionMemoV1(scope:string,writer:{append:(entries:ReturnType<typeof selectedAdmissionFactsV1.entries>)=>Promise<{fresh:number;owners:number;published:boolean|undefined;error?:string}>}):Promise<{owners:number;fresh:number;published:boolean|undefined;error?:string}>{
  try{
    const entries=selectedAdmissionFactsV1.entries(scope);
    if(entries.length===0)return {owners:0,fresh:0,published:undefined};
    return await writer.append(entries);
  }catch(error){return {owners:selectedAdmissionFactsV1.suffixes(scope).length,fresh:0,published:undefined,error:String((error as Error)?.message??error).slice(0,200)};}
}

/** 🟰️ Whether two row lists are the same observation row for row, so rows that failed their check a moment ago in one list are not checked again in the other (a checkpoint that stores what the memo held).
 * @see ./🧪️tests/🟰️same-rows */
export function sameObservationRowsV1(left:readonly unknown[],right:readonly unknown[]):boolean{
  if(left===right)return true;
  if(left.length!==right.length)return false;
  for(let at=0;at<left.length;at++){
    const a=left[at] as {kind:string;path:string;fact:unknown},b=right[at] as {kind:string;path:string;fact:unknown};
    if(a!==b&&(a.kind!==b.kind||a.path!==b.path||a.fact!==b.fact))return false;
  }
  return true;
}

/** 🪄️ Answers the admission facts of one owner from the memo while every row of its observation holds, and observes the owner (recording its rows apart) otherwise; the rows of a reused answer are retained by the capture around the caller, so the result stays held to what it rests on. An entry the caller already `trust`s (verified or observed earlier in the same follow-up of one read, whose final seal verifies every row again) answers without a second verification, so a restart of the inventory pays only for the owners that were forgotten.
 * @see ../../🧪️tests/🕸️graph/🩹️repair-rounds
 * @see ../../🧪️tests/🕸️graph/🩹️repair-rounds */
export async function observeOwnerFactsMemoizedV1(input:{readonly key:string;readonly hold:(rows:readonly unknown[])=>Promise<boolean>;readonly observation:{readonly captureObservedSourceInputsV1:(compute:()=>Promise<unknown>,onFailure:never,includeAuthority:false)=>Promise<Readonly<{value:unknown;observations:readonly unknown[]}>>}&Pick<typeof observationV1,"retainObservedRowsV1">&Partial<Pick<typeof observationV1,"shareObservationRowsV1"|"withObservationRoundV1">>;readonly observe:(priorRows:number)=>Promise<unknown>;readonly boundary?:(error:unknown)=>unknown;readonly recover?:()=>Promise<{readonly facts:unknown;readonly rows:readonly unknown[]}|undefined>;readonly persist?:(entry:{readonly facts:unknown;readonly rows:readonly unknown[]})=>void;readonly outcome?:(kind:"memo"|"checkpoint"|"discovery",rows:readonly unknown[])=>void;readonly owner?:string;readonly aborted?:()=>boolean;readonly foreign?:(error:unknown)=>boolean;readonly onRetry?:Parameters<typeof observeOwnerWithRetryV1>[0]["onRetry"];readonly trust?:{has(entry:object):boolean;add(entry:object):void};readonly stale?:(rows:readonly unknown[],source:"memo"|"checkpoint")=>Promise<void>}):Promise<unknown>{
  const memoized=ownerFactsMemoV1.get(input.key),memoRows=memoized?.rows;
  if(memoized!==undefined&&(input.trust?.has(memoized)===true||await input.hold(memoRows!))){
    let facts:unknown,readable=true;
    try{facts=ownerFactsPagesV1.facts(memoized);}catch{readable=false;forgetOwnerFactV1(input.key);}
    if(readable){input.trust?.add(memoized);input.observation.retainObservedRowsV1(memoRows! as never);input.outcome?.("memo",memoRows!);return facts;}
  }
  if(memoized!==undefined)await input.stale?.(memoRows!,"memo");
  const recovered=await input.recover?.(),sameAsMemo=memoized!==undefined&&recovered!==undefined&&sameObservationRowsV1(memoRows!,recovered.rows);
  if(recovered!==undefined&&!sameAsMemo&&await input.hold(recovered.rows)){input.observation.shareObservationRowsV1?.(recovered.rows as never);rememberOwnerFactsV1(input.key,recovered);input.trust?.add(recovered);input.observation.retainObservedRowsV1(recovered.rows as never);input.outcome?.("checkpoint",recovered.rows);return recovered.facts;}
  if(recovered!==undefined&&!sameAsMemo)await input.stale?.(recovered.rows,"checkpoint");
  const priorRows=Math.max(memoized===undefined?0:ownerFactsPagesV1.rowCount?.(memoized)??memoRows!.length,recovered?.rows.length??0);
  const readOwner=()=>input.observe(priorRows);
  const observe=input.boundary===undefined?readOwner:async()=>{try{return await readOwner();}catch(error){let classified:unknown;try{classified=input.boundary!(error);}catch{classified=undefined;}throw classified??error;}},fresh=await observeOwnerWithRetryV1({owner:input.owner??input.key,attempt:onFailure=>{const discover=()=>input.observation.captureObservedSourceInputsV1(observe,onFailure as never,false);return input.observation.withObservationRoundV1===undefined?discover():input.observation.withObservationRoundV1(discover);},hold:input.hold,aborted:input.aborted,foreign:input.foreign,onRetry:input.onRetry}),entry={facts:fresh.value,rows:input.observation.shareObservationRowsV1?.(fresh.observations as never)??fresh.observations};
  input.persist?.(entry);rememberOwnerFactsV1(input.key,entry);input.trust?.add(entry);input.outcome?.("discovery",entry.rows);return fresh.value;
}


/** 🧹️ Forgets the memoized owner facts of `scope` whose rows name one of `paths` or the listing of its parent directory, so a member that vanished or changed type re-observes exactly the owners that read it; the answer is the number forgotten.
 * @see ./🎯️moved-scope/🟦️.ts
 * @see ./🧪️tests/🧲️membership-follow */
export function evictOwnerFactsReferencingV1(scope:string,paths:readonly string[]):number{
  return forgetOwnerFactsReferencingV1(scope,paths).length;
}

/** 🧹️ The dirty set of a moved path: forgets exactly the owners `evictOwnerFactsReferencingV1` forgets and names them, so a follow-up observes those owners and trusts every other.
 * @see ./🔁️inventory-rounds/🟦️.ts */
export function forgetOwnerFactsReferencingV1(scope:string,paths:readonly string[]):string[]{
  if(paths.length===0)return [];
  const moved=movedRowRuleV1(paths);
  const prefix=scope+"\0"+loadedGraphAdmissionFormatV1+"\0";const forgotten:string[]=[];
  for(const [key,entry] of [...ownerFactsMemoV1])if(key.startsWith(prefix)&&(ownerFactsPagesV1.references?.(entry,(kind,path)=>moved({kind,path}))??entry.rows.some(row=>moved(row as {kind:string;path:string})))){forgetOwnerFactV1(key);forgotten.push(key.slice(prefix.length).split("\0")[0]!);}
  return [...new Set(forgotten)];
}

/** 📌️ Reads immutable snapshot bytes while the existing original Graph store and exact content reader lease remain held. */
async function withRetainedGraphSnapshotV1<T>(store:RepositoryCacheStoreV1,path:string,control:ResourceLeaseControl,run:(source:string)=>Promise<T>):Promise<T>{
 const policy=graphSnapshotPolicyV1,lease=await acquireQueuedResourceLease({directory:readNativeStorageReservationPolicyV1(store.storage,store.control).leaseDirectory,resource:"build-graph:"+path,mode:"shared",owner:randomBytes(16).toString("base64url"),control,signal:control.signal});let failed=false;
 try{await store.recheck();checkResourceLeaseControl(control);const directory=dirname(path),parent=await lstat(directory,{bigint:true}),before=await lstat(path,{bigint:true});checkResourceLeaseControl(control);if(!parent.isDirectory()||parent.isSymbolicLink()||!before.isFile()||before.isSymbolicLink()||before.nlink!==1n||before.size<0n||before.size>BigInt(policy.maximumSnapshotBytes))throw Error("Original bounded Graph snapshot required");
 return await withArtifactDescriptorV1(()=>open(path,constants.O_RDONLY|(constants.O_NOFOLLOW??0)|(constants.O_NONBLOCK??0)),async file=>{const verify=async()=>{await store.recheck();checkResourceLeaseControl(control);requireNativeStoragePathV1(store.root,path);const linked=await lstat(path,{bigint:true}),opened=await file.stat({bigint:true}),actualParent=await lstat(directory,{bigint:true});checkResourceLeaseControl(control);if(!actualParent.isDirectory()||actualParent.isSymbolicLink()||actualParent.dev!==parent.dev||actualParent.ino!==parent.ino||[linked,opened].some(row=>!row.isFile()||row.isSymbolicLink()||["dev","ino","size","nlink","mtimeNs"].some(key=>row[key as keyof typeof row]!==before[key as keyof typeof before])))throw Error("Retained Graph snapshot descriptor changed");};await verify();const bytes=Buffer.alloc(Number(before.size));try{let offset=0;while(offset<bytes.length){await verify();const row=await file.read(bytes,offset,Math.min(GRAPH_LIMITS_V1.snapshotReadChunkBytes,bytes.length-offset),offset);checkResourceLeaseControl(control);if(!row.bytesRead)throw Error("Retained Graph snapshot shortened");offset+=row.bytesRead;await control.yieldContinuation();}if((await file.read(Buffer.alloc(1),0,1,bytes.length)).bytesRead)throw Error("Retained Graph snapshot grew");await verify();const value=await run(new TextDecoder("utf-8",{fatal:true}).decode(bytes));await verify();return value;}finally{bytes.fill(0);}});
 }catch(error){failed=true;throw error;}finally{try{lease.release();}catch(error){if(!failed)throw error;}}
}


/** 🏪️ Delivers the pinned reusable graph only through its existing private Store consumer and retained exact content descriptor. */
export function withRepositoryBuildGraphPublicationV1<T>(root:string,control:ResourceLeaseControl,body:(graph:BuildGraphV1,digest:string,actual:ResourceLeaseControl)=>Promise<T>):Promise<T>{
 const pin={path:process.env.SEMIO_BUILD_GRAPH_PATH,digest:process.env.SEMIO_BUILD_GRAPH_DIGEST};if(validateJsonSchemaSubset(graphPinSchemaV1,pin).length||!isAbsolute(pin.path!))throw Error("Original immutable build graph path and digest required");
 return withRepositoryBuildGraphConsumerV1(root,control,async(store,actual)=>{await store.recheck();checkResourceLeaseControl(actual);const expected=requireNativeStoragePathV1(store.root,join(store.root,"snapshots",pin.digest+".json"));if(pin.path!==expected)throw Error("Original retained Graph snapshot identity required");return withRetainedGraphSnapshotV1(store,expected,actual,async source=>{if(createHash("sha256").update(source).digest("hex")!==pin.digest)throw Error("Pinned build graph digest differs from original authority");let reads=0;const records=dirname(expected),graph=await decodeGraphRecordsV1(Buffer.from(source),async digest=>{if(++reads%64===0)await store.recheck();checkResourceLeaseControl(actual);const path=requireNativeStoragePathV1(store.root,join(records,digest+".gz")),status=await lstat(path);if(!status.isFile()||status.isSymbolicLink()||status.nlink!==1||status.size>graphSnapshotPolicyV1.maximumSnapshotBytes)throw Error("Original bounded Graph record required");return readFile(path);},{policy:graphSnapshotPolicyV1.records as never}) as BuildGraphV1;checkResourceLeaseControl(actual);const value=await body(graph,pin.digest!,actual);await store.recheck();checkResourceLeaseControl(actual);return value;});});
}


/** ⏱️ How often a read that is still discovering owners publishes the facts it holds as a partial memo, so a service that is replaced or killed under it loses at most this much work. */
const GRAPH_PARTIAL_MEMO_INTERVAL_MILLISECONDS_V1=120000;
type InventoryAwaitPhaseV1="registry-check"|"memo-read"|"memo-seed"|"memo-check"|"scoped-discovery"|"memo-publish"|"catalog"|"membership-hash";
type AdmissionCutV1=Readonly<{admission:BuildOwnerAdmissionV1;observations:PackedRowListV1;storedAt:number}>;
type InventoryAwaitCountsV1={observations?:number;completedOwners?:number;admittedOwners?:number;verifiedMemoRows?:number;checkpointRestoredOwners?:number;checkpointDeclinedFlushes?:number;checkpointWrittenFlushes?:number;checkpointPendingOwners?:number;memoizedOwners?:number;discoveredOwners?:number;files?:number;directories?:number;reused?:boolean;published?:boolean};
type InventoryOwnerStageV1="lookup"|"memo-check"|"discovery";

/** 🔍️ Samples active and completed inventory work, keeping verified memo progress across retries of the same lookup. */
function createGraphInventoryAwaitReportV1(clock=()=>performance.now()){
  const completed=new Map<InventoryAwaitPhaseV1,{phase:InventoryAwaitPhaseV1;elapsedMilliseconds:number}&InventoryAwaitCountsV1>();
  let active:{phase:InventoryAwaitPhaseV1;started:number;counts:InventoryAwaitCountsV1}|undefined;
  let activeOwner:{owner:string;stage:InventoryOwnerStageV1;started:number;operation?:string}|undefined;
  const ownerLimit=sliceReportSchema.definitions.InventoryAwait.properties.activeOwner.properties.owner.maxLength;
  const memoHighWater=new Map<string,number>();
  const outcomes={memo:0,checkpoint:0,discovery:0},held:InventoryAwaitCountsV1={};
  const fields={memo:"memoizedOwners",checkpoint:"checkpointRestoredOwners",discovery:"discoveredOwners"} as const;
  const elapsed=(started:number,at:number)=>Math.max(0,Math.round(at-started));
  const row=(value:NonNullable<typeof active>,at:number)=>({phase:value.phase,elapsedMilliseconds:elapsed(value.started,at),...value.counts});
  return{
    begin(phase:InventoryAwaitPhaseV1,counts:InventoryAwaitCountsV1={}){const now=clock();if(active)completed.set(active.phase,row(active,now));activeOwner=undefined;active={phase,started:now,counts:phase==="scoped-discovery"?{checkpointRestoredOwners:outcomes.checkpoint,memoizedOwners:outcomes.memo,discoveredOwners:outcomes.discovery,...held,...counts}:{...held,...counts}};},
    ownerLookup(owner:string,key:string){
      if(owner.length>ownerLimit){let count=0,end=0;for(const point of owner){if(count++===ownerLimit)break;end+=point.length;}owner=owner.slice(0,end);}
      const lookup:NonNullable<typeof activeOwner>={owner,stage:"lookup",started:clock()};
      activeOwner=lookup;let digest:string|undefined;
      return{
        stage(stage:InventoryOwnerStageV1){lookup.stage=stage;lookup.started=clock();delete lookup.operation;},
        operation(value:string){if(lookup.stage==="discovery"&&sliceReportSchema.definitions.InventoryAwait.properties.activeOwner.properties.operation.enum.includes(value))lookup.operation=value;},
        verified(rows:number){
          if(activeOwner!==lookup||active?.phase!=="scoped-discovery"||lookup.stage!=="memo-check")return;
          digest??=createHash("sha256").update(key).digest("hex");
          const prior=memoHighWater.get(digest);
          if(rows<=(prior??0)||(prior===undefined&&memoHighWater.size>=GRAPH_LIMITS_V1.ownerFactsMemoEntries))return;
          memoHighWater.set(digest,rows);active.counts.verifiedMemoRows=(active.counts.verifiedMemoRows??0)+rows-(prior??0);
        },
        end(){if(activeOwner===lookup)activeOwner=undefined;},
      };
    },
    count(counts:InventoryAwaitCountsV1){Object.assign(held,counts);if(active)Object.assign(active.counts,counts);},
    outcome(kind:keyof typeof outcomes){
     outcomes[kind]++;
     if(active?.phase==="scoped-discovery")active.counts[fields[kind]]=outcomes[kind];
    },
    outcomes(){return {...outcomes};},
    ownerCompleted(){if(active?.phase==="scoped-discovery")active.counts.completedOwners=(active.counts.completedOwners??0)+1;},
    read(){const now=clock();return {version:1,active:active?row(active,now):null,completed:[...completed.values()],...(activeOwner&&{activeOwner:{owner:activeOwner.owner,stage:activeOwner.stage,...activeOwner.operation&&{operation:activeOwner.operation},elapsedMilliseconds:elapsed(activeOwner.started,now)}})};},
  };
}

/** 🎬️ Resolves one candidate while keeping every candidate's memory within its own finite attempt. */
const verifiedSelectionMissV1=Symbol("verified selection miss");

async function loadBuildGraphAttemptV1(root:string,invocation:ScriptInvocation,phaseControl:ResourceLeaseControl,options:{selection:BuildGraphSelectionV1;reuse?:boolean;sealedOnly?:boolean;verifiedSelection?:boolean;takenMemo?:TakenMemoV1;roundBudget?:RoundBudgetV1;sourceRoot?:string},registry?:BuildOwnerRegistryV1,scope?:string,critical:BuildGraphCriticalV1=work=>work()):Promise<BuildGraphV1|OwnerRegistryInvalidationV1|undefined> {
  const projectRoot=options.sourceRoot??root;
  const laneRoots=options.sourceRoot===undefined?[]:snapshotLaneRootsV1(projectRoot);
  requireIssuedResourceControlInvocationV1(phaseControl,invocation);checkResourceLeaseControl(phaseControl);
  const invalidated=(reason:string,details:Record<string,unknown>={})=>{if(process.env.SEMIO_BUILD_TRACE_AUTHORITY==="true"){let diagnostic;try{diagnostic=buildGraphRetryDiagnosticV1(projectRoot,reason,details,path=>captureBoundedSourceRevisionV1(path,REVISION_POLICY_V1.maximumSourceBytes).sha256);}catch{diagnostic=buildGraphRetryDiagnosticV1(projectRoot,reason);}process.stderr.write("[graph-retry] "+JSON.stringify(diagnostic)+"\n");}else process.stderr.write("[graph-retry] "+JSON.stringify({version:1,reason,stale:((details.stale as {path:string}[]|undefined)??[]).map(row=>row.path)})+"\n");return undefined;};
  const phaseRows:{phase:string;milliseconds:number}[]=[],timing=(phase:string,started:number,details:Record<string,unknown>={})=>{const row={phase,milliseconds:Math.round(performance.now()-started),...details};phaseRows.push(row);if(process.env.SEMIO_BUILD_PROFILE_INPUTS==="1"||process.env.SEMIO_GRAPH_PHASES==="1")process.stderr.write("[graph-phase] "+JSON.stringify(row)+"\n");};
  const image=async(source:string)=>{let started=performance.now();const decoded=JSON.parse(source);timing("graph-json-parse",started,{bytes:Buffer.byteLength(source)});started=performance.now();const expanded=await portableInputs(root,decoded,invocation,phaseControl);timing("graph-input-expand",started);started=performance.now();const graph=readBuildGraphV1(expanded);timing("graph-schema-validation",started,{projects:Object.keys(graph.projects).length,dependencies:graph.dependencies.length});return rebaseGraphScriptsV1(graph,projectRoot,laneRoots);};
  if(!registry)throw Error("Original canonical graph owner registry required");
  const registryDigest=ownerRegistryDigestV1(registry);
  const selected=options.selection.kind!=="all",path=scope?join(dirname(buildGraphPathV1(root)),"selected",scope+".json"):buildGraphPathV1(root),authorityPath=scope?join(dirname(path),scope+".authority.json"):join(dirname(path),graphDeclarationV1("../🧬️schema/📣️publication.json").properties.authority.const);
  if(options.sealedOnly){if(selected)return undefined;try{if(!buildGraphProducerAuthorityV1(JSON.parse(await readFile(authorityPath,"utf8")),loadedGraphModuleAuthorityV1))return undefined;}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT"||error instanceof SyntaxError)return undefined;throw error;}}
  const check=()=>checkResourceLeaseControl(phaseControl);
  const pinRoots=PLAN_PIN_ROOTS_V1,pin=createPlanPinV1(pinRoots);
  const observation=observationV1,[producer]=await sliceReadStepV1("module-load",()=>Promise.all([import("../📥️inference/🟨️.mjs"),import("../../../../🧪️test/📦️packages/🟦️typescript/🟨️.mjs"),import("../📥️inference/🛡️policy/🟨️.mjs")]));checkResourceLeaseControl(phaseControl);
  const memoPath=scope?join(dirname(path),scope+".admission.json"):"",forgottenFile=scope?join(dirname(path),scope+".forgotten.json"):"";
  let troubleSeen="",recovery:Promise<Awaited<ReturnType<typeof openProgressOwnerCheckpointV1>>|undefined>|undefined,journalFeed:Promise<JournalFeedV1|undefined>|undefined;
  const attestationFile=scope?join(dirname(path),scope+".verified.json"):"",feedOf=()=>journalFeed??=import("../../🏡️resident/📜️journal/🟦️.ts").then(module=>module.connectChangeJournalV1(projectRoot) as unknown as JournalFeedV1).catch(()=>undefined);
  const checkpointForScope=()=>recovery??=(async()=>{
    if(!scope)return undefined;
    try{
      const writerDirectory=repositoryBuildGraphWriterDirectoryV1(root,"inference");pinInflightOptionalGroupV1(dirname(dirname(dirname(writerDirectory))),"selections/"+scope);
      const checkpointPort={check,refused:(rows:readonly unknown[],storedAt:number)=>rowsForgottenV1(readForgottenPathsV1(forgottenFile),rows,storedAt),yieldContinuation:()=>phaseControl.yieldContinuation(),publish:(paths:readonly string[],plan:{peakBytes:number;retainedDeltaBytes:number},write:()=>void)=>{const free=nativeStatfsSyncV1(dirname(paths[0]!)),verdict=progressHeadroomVerdictV1({availableBytes:free.bavail*free.bsize,capacityBytes:free.blocks*free.bsize,neededBytes:plan.peakBytes},PROGRESS_MINIMUM_AVAILABLE_BYTES_V1);if(verdict!==true)return verdict;write();return true;}};
      const inferenceDirectory=dirname(dirname(writerDirectory));
      const volume=nativeStatfsSyncV1(inferenceDirectory);
      return await openProgressOwnerCheckpointV1(inferenceDirectory,scope,loadedGraphAdmissionFormatV1,checkpointPort,projectRoot,{capacityBytes:volume.blocks*volume.bsize});
    }catch{check();return undefined;}
  })();
  const inventory=async(report:ReturnType<typeof createGraphInventoryAwaitReportV1>,followUp=false,trust:{current:WeakSet<object>;cut?:{value:AdmissionCutV1|undefined}}={current:new WeakSet()},volatile:ReadonlySet<string>=new Set(),vanished?:(path:string)=>void,reconcile:ReadonlySet<string>=new Set())=>{
    let started=performance.now();
    if(selected&&scope){
      report.begin("registry-check");
      if(ownerRegistryDigestV1(readBuildOwnerRegistryV1(JSON.parse(producer.readBuildOwnerRegistrySourceV1(projectRoot))))!==registryDigest)return ownerRegistryInvalidationV1;
      report.begin("memo-read");
    }
    const memoStarted=performance.now(),forgotten=selected&&scope&&!followUp?readForgottenPathsV1(forgottenFile):undefined;
    let previous=selected&&!followUp?trust.cut?.value:undefined;
    let retained:AdmissionCutV1|undefined;
    if(previous!==undefined){
      report.begin("memo-check",{observations:previous.observations.length});
      if(!(forgotten!==undefined&&rowsForgottenV1(forgotten,previous.observations,previous.storedAt))&&await buildGraphSourceFactsHoldV1(previous.observations,invocation))retained=previous;
      trust.cut!.value=retained;
      timing("admission-memo-retained",memoStarted,{hit:retained!==undefined});
      if(retained===undefined)report.begin("memo-read");
    }
    previous=undefined;
    let lent=retained===undefined&&selected&&scope&&!followUp?await readAdmissionMemoV1(memoPath,scope,value=>value.format===loadedGraphAdmissionFormatV1):undefined;
    const memoStoredAt=lent?.storedAt??0;
    if(retained===undefined&&selected&&!followUp)timing("admission-memo-read",memoStarted,{found:lent!==undefined});
    let journal:JournalCleanV1|undefined,journalMemo:string|undefined;
    let remembered:AdmissionCutV1|undefined;
    const usedSuffixes=new Set<string>();
    try {
      if(retained===undefined&&selected&&scope&&!followUp){
        const feed=await feedOf();journalMemo=lent?.observedDigest;
        if(feed!==undefined&&lent?.partial!==true)journal=await journalCleanRowsV1({feed,root:projectRoot,read:()=>readJournalAttestationV1(attestationFile),write:value=>writeJournalAttestationV1(attestationFile,value),signal:invocation?.control.signal},journalMemo,(lent?.observations??[]) as unknown as JournalRowsV1);
      }
      const checkStarted=performance.now();
      if(lent!==undefined)report.begin("memo-check",{observations:lent.observations.length});
      const stale:{kind:string;path:string}[]=[],trace=process.env.SEMIO_BUILD_TRACE_AUTHORITY==="true",refused=lent!==undefined&&(lent.partial===true||forgotten!==undefined&&rowsForgottenV1(forgotten,lent.observations,memoStoredAt));
      remembered=retained??(lent!==undefined&&!refused&&await buildGraphSourceFactsHoldV1(lent.observations,invocation,trace?row=>{if(stale.length<6)stale.push({kind:row.kind,path:row.path.slice(0,320)});}:undefined,undefined,false,false,journal?.clean as never)?{admission:lent.admission,observations:lent.observations,storedAt:memoStoredAt}:undefined);
      if(lent!==undefined)timing("admission-memo-check",checkStarted,{hit:remembered!==undefined,...trace?{forgotten:refused,stale}:{}});
      if(options.verifiedSelection&&remembered===undefined)throw verifiedSelectionMissV1;
      if(selected&&scope!==undefined&&!followUp&&remembered===undefined){
        const known=new Set(selectedAdmissionFactsV1.suffixes(scope));
        try{const partial=await seedPartialSegmentsV1({directory:dirname(path),scope,newerThan:memoStoredAt,format:loadedGraphAdmissionFormatV1,known,accept:(rows,storedAt)=>forgotten===undefined||!rowsForgottenV1(forgotten,rows,storedAt),seed:(suffix,facts,rows)=>selectedAdmissionFactsV1.seed(scope,suffix,facts,rows,projectRoot,laneRoots),signal:invocation?.control.signal});if(partial.segments)process.stderr.write("[graph-partial-priority] "+JSON.stringify({version:1,...partial})+"\n");}catch(error){if(invocation?.control.signal.aborted===true)throw error;}
      }
      if(lent!==undefined&&scope!==undefined&&remembered===undefined){
        const seedStarted=performance.now();
        report.count({observations:lent.observations.length});report.begin("memo-seed");
        const known=new Set(selectedAdmissionFactsV1.suffixes(scope));
        for await(const owner of ownersOfAdmissionMemoV1(lent,known)){
          if(forgotten!==undefined&&rowsForgottenV1(forgotten,owner.rows,memoStoredAt))continue;
          selectedAdmissionFactsV1.seed(scope,owner.suffix,owner.facts,owner.rows,projectRoot,laneRoots);
        }
        timing("admission-memo-seed",seedStarted,{owners:selectedAdmissionFactsV1.suffixes(scope).length});
      }
    } finally { await lent?.close(); }
    if(remembered!==undefined&&trust.cut&&retained===undefined&&!journal?.hasExactCursor)trust.cut.value={admission:remembered.admission,observations:remembered.observations,storedAt:memoStoredAt};
    if(lent!==undefined)report.count({reused:remembered!==undefined});
    if(journal!==undefined&&lent!==undefined){const counts=journal.counts();process.stderr.write("[graph-journal] "+JSON.stringify({version:1,phase:"memo-check",reused:remembered!==undefined,skipped:counts.skipped,checked:counts.checked,changed:counts.changed??null})+"\n");if(!options.verifiedSelection&&remembered!==undefined&&journalMemo!==undefined)await journal.seal(journalMemo);}
    if(remembered===undefined)lent=undefined;
    if(remembered===undefined&&selected&&scope&&!followUp){report.begin("memo-seed");try{const seeded=await seedFromSiblingMemosV1({directory:dirname(path),scope,format:loadedGraphAdmissionFormatV1,known:new Set(selectedAdmissionFactsV1.suffixes(scope)),seed:(suffix,facts,rows)=>selectedAdmissionFactsV1.seed(scope,suffix,facts,rows,projectRoot,laneRoots),signal:invocation?.control.signal});const segmentsSeeded=await seedPartialSegmentsV1({directory:dirname(path),format:loadedGraphAdmissionFormatV1,known:new Set(selectedAdmissionFactsV1.suffixes(scope)),accept:(rows,storedAt)=>forgotten===undefined||!rowsForgottenV1(forgotten,rows,storedAt),seed:(suffix,facts,rows)=>selectedAdmissionFactsV1.seed(scope,suffix,facts,rows,projectRoot,laneRoots),signal:invocation?.control.signal});process.stderr.write("[graph-sibling-seed] "+JSON.stringify({version:1,...seeded,segments:segmentsSeeded.segments,segmentOwners:segmentsSeeded.owners})+"\n");}catch(error){if(invocation?.control.signal.aborted===true)throw error;}}
    if(selected)timing("admission-memo",started,{hit:remembered!==undefined});started=performance.now();
    if(remembered===undefined&&selected)report.begin("scoped-discovery",{completedOwners:0});
    const checkpoint=remembered===undefined&&selected&&scope?await checkpointForScope():undefined;
    const vouch=checkpoint===undefined?undefined:await (options.sourceRoot!==undefined?Promise.resolve(immutableJournalFeedV1(options.sourceRoot)):feedOf()).then(feed=>feed===undefined?undefined:openOwnerVouchV1({feed:feed as never,root:projectRoot,file:join(dirname(path),"owners.vouched.json"),key:loadedGraphAdmissionFormatV1,signal:invocation?.control.signal}),()=>undefined);
    if(vouch!==undefined)process.stderr.write("[owner-vouch] "+JSON.stringify({version:1,phase:"open",...vouch.counts()})+"\n");
    invocation?.control.signal.addEventListener("abort",()=>{try{checkpoint?.flush(true);}catch{}try{vouch?.flush();}catch{}},{once:true});
    const ownerRecycle=checkpoint===undefined?undefined:createOwnerRecycleV1({heapBytes:()=>{(globalThis as {Bun?:{gc?:(force:boolean)=>void}}).Bun?.gc?.(true);return process.memoryUsage().heapUsed;},flush:()=>checkpoint.flush()});
    let partialAt=Date.now(),partialBusy=false;
    const segments=scope?createPartialSegmentWriterV1({directory:dirname(path),scope,format:loadedGraphAdmissionFormatV1,maximumBytes:graphSnapshotPolicyV1.maximumSnapshotBytes}):undefined;
    const writePartialMemoV1=async(why:"failed"|"progress"):Promise<void>=>{
      if(!scope||segments===undefined)return;
      checkpoint?.flush();
      const started=performance.now(),held=selectedAdmissionFactsV1.suffixes(scope).length;
      if(held>0)process.stderr.write("[graph-memo] "+JSON.stringify({version:1,partial:true,why,phase:"start",owners:held})+"\n");
      const result=await publishPartialAdmissionMemoV1(scope,segments);
      if(result.owners===0&&result.fresh===0)return;
      process.stderr.write("[graph-analysis] "+JSON.stringify({version:1,...observation.sourceAnalysisCountersV1()})+"\n");
      process.stderr.write("[graph-memo] "+JSON.stringify({version:1,partial:true,why,phase:"done",milliseconds:Math.round(performance.now()-started),...result,text:partialAdmissionMemoTextV1(result.owners)})+"\n");
    };
    const progressPartialMemoV1=():void=>{
      if(!scope||partialBusy||Date.now()-partialAt<GRAPH_PARTIAL_MEMO_INTERVAL_MILLISECONDS_V1)return;
      partialBusy=true;partialAt=Date.now();
      void writePartialMemoV1("progress").finally(()=>{partialBusy=false;partialAt=Date.now();});
    };
    const publishPartialMemoV1=async(error:unknown):Promise<never>=>{await writePartialMemoV1("failed");throw error;};
    const discoveryStarted=performance.now();
    const reseed=remembered===undefined&&selected&&scope&&!followUp?createSiblingReseedV1({directory:dirname(path),scope,format:loadedGraphAdmissionFormatV1,known:()=>selectedAdmissionFactsV1.suffixes(scope),seed:(suffix,facts,rows)=>selectedAdmissionFactsV1.seed(scope,suffix,facts,rows,projectRoot,laneRoots),signal:invocation?.control.signal}):undefined;
    const heavyOwners=new Set<string>(),heavyRowsV1=producer.OWNER_FARM_V1?.heavyRows??Infinity;
    if(scope)for(const entry of selectedAdmissionFactsV1.entries(scope))if(entry.rows.length>=heavyRowsV1)heavyOwners.add(entry.suffix.slice(0,entry.suffix.indexOf("\0")));
    const heavyAhead=producer.ownerFactsHeavyV1===undefined||!(producer.OWNER_FARM_V1?.maximumHeavyChildren>0)?undefined:{width:()=>producer.OWNER_FARM_V1.maximumHeavyChildren as number,is:(request:OwnerObservationRequestV1)=>heavyOwners.has(request.owner.name)};
    if(selected)(await import("../📥️inference/🗄️workspace-store/🟨️.mjs")).useWorkspaceAnalysisStoreV1(root);
    const captured=remembered!==undefined?{value:remembered.admission as unknown,observations:remembered.observations}:selected?await observation.captureObservedSourceInputsV1(()=>observation.settleObservedComputationV1(async()=>{
      const current=readBuildOwnerRegistryV1(JSON.parse(producer.readBuildOwnerRegistrySourceV1(projectRoot)));if(ownerRegistryDigestV1(current)!==registryDigest)return ownerRegistryInvalidationV1;askOwnerRegistryV1(projectRoot,registry!,["digest"]);
      const nativeCache=new Map(),nativeClosures=new Map();const sharing=createStringSharingV1();
      const epoch=randomUUID();let farm:ReturnType<typeof producer.ownerFactsFarmV1>,farmTold=0,farmAsked=false;
      const farmOf=()=>{if(!farmAsked){farmAsked=true;farm=producer.ownerFactsFarmV1?.(projectRoot);}return farm;},discoverHere=(owner:OwnerObservationRequestV1["owner"],targets:readonly string[],question:OwnerQuestionV1,lookup:{operation:(value:string)=>void})=>producer.discoverBuildOwnerAdmissionFactsV1(owner,targets,registry,{workspaceRoot:projectRoot,invocation,phaseControl,selection:options.selection,nativeCache,nativeClosures,onOwnerDiscoveryPhase:lookup.operation},question.half==="inputs"?question.inputs:[],question.half,question.half==="targets"?question.effects:undefined,question.half==="targets"?question.commands:undefined);
      const askOf=(owner:string,targets:readonly string[],question:OwnerQuestionV1)=>({owner,targets,...question,selection:options.selection,format:loadedGraphAdmissionFormatV1,epoch,...registryAskV1(projectRoot,registry!),...(()=>{const projectSource=buildGraphProjectSourceViewV1();return projectSource===undefined?{}:{projectSource};})()});
      const discoverThrough=async(owner:OwnerObservationRequestV1["owner"],targets:readonly string[],question:OwnerQuestionV1,lookup:{operation:(value:string)=>void},priorRows:number)=>{
        const pool=farmOf(),viaChild=async(answer:{facts:unknown;rows:readonly unknown[]})=>{observation.retainObservedRowsV1(observation.shareObservationRowsV1(answer.rows as never[]) as never);return answer.facts;};
        return producer.discoverOwnerOrderedV1({priorRows,heavyRows:producer.OWNER_FARM_V1?.heavyRows??Infinity,
          heavy:producer.ownerFactsHeavyV1===undefined?undefined:async why=>{const answer=await producer.ownerFactsHeavyV1(projectRoot,askOf(owner.name,targets,question),{signal:invocation?.control.signal}) as {facts:unknown;rows:readonly unknown[]};const facts=await viaChild(answer);heavyOwners.add(owner.name);process.stderr.write("[graph-owner-heavy] "+JSON.stringify({version:1,owner:owner.name,priorRows,rows:answer.rows.length,where:"child",why,pool:producer.ownerHeavyStateV1(projectRoot)})+"\n");return facts;},
          farm:pool?.ready()===true?async()=>viaChild(await pool.discover(askOf(owner.name,targets,question),invocation?.control.signal) as {facts:unknown;rows:readonly unknown[]}):undefined,
          parent:()=>discoverHere(owner,targets,question,lookup),aborted:()=>invocation?.control.signal.aborted===true,
          report:event=>{if(event.place==="heavy")process.stderr.write("[graph-owner-heavy] "+JSON.stringify({version:1,owner:owner.name,priorRows,where:"parent",why:event.why,reason:String((event.error as Error)?.message??event.error).slice(0,200)})+"\n");else if(farmTold++<3)process.stderr.write("[graph-owner-farm] "+JSON.stringify({version:1,owner:owner.name,fallback:"heavy",reason:String((event.error as Error)?.message??event.error).slice(0,200)})+"\n");}});
      };
      const halfOf=async(owner:OwnerObservationRequestV1["owner"],requested:readonly string[],question:OwnerQuestionV1):Promise<BuildOwnerAdmissionFactsV1>=>{
        const targets=question.half==="commands"?[question.target]:requested,suffix=ownerQuestionSuffixV1(owner.name,targets,question),ownerId=createHash("sha256").update(suffix).digest("hex"),key=scope+"\0"+loadedGraphAdmissionFormatV1+"\0"+suffix,lookup=report.ownerLookup(owner.name,key),vouched=vouchedOwnerV1(vouch,ownerId,(rows,clean)=>buildGraphSourceFactsHoldV1(rows,invocation,undefined,lookup.verified,true,false,(clean??journal?.clean) as never));usedSuffixes.add(suffix);
        try{
          const facts=await observeOwnerFactsMemoizedV1({
            key,owner:owner.name,aborted:()=>invocation?.control.signal.aborted===true,foreign:error=>untoleratedFollowedPathsV1(projectRoot,error,volatile).length>0,onRetry:event=>{process.stderr.write("[graph-owner-retry] "+JSON.stringify({version:1,...event})+"\n");},
            hold:async rows=>{lookup.stage("memo-check");await producer.prepareOwnerRowsV1(projectRoot,rows);return pin.hold(rows,checked=>vouched.hold(checked as never));},
            observation,
            recover:async()=>{const stored=await checkpoint?.read(suffix);if(stored!==undefined)return {...stored,facts:rebaseOwnerScriptsV1(stored.facts,projectRoot,laneRoots),rows:rebaseRowsBetweenRootsV1(observationV1.rebaseGlobalRowsV1(stored.rows,projectRoot) as never,laneRoots,projectRoot) as never};if(!scope||producer.adoptHalfV1===undefined)return undefined;const persisted={root:join(dirname(path),"persist"),format:loadedGraphAdmissionFormatV1,registryDigest,owner:owner.name,half:question.half,question:suffix,signal:invocation?.control.signal};let adopted=await producer.adoptHalfV1({...persisted,holds:()=>true});if(adopted.kind==="miss"&&adopted.reason==="absent"&&producer.fetchFleetHalfV1!==undefined&&(await producer.fetchFleetHalfV1({...persisted,context:producer.fleetFetchContextV1(process.env,projectRoot)})).kind==="fetched")adopted=await producer.adoptHalfV1({...persisted,holds:()=>true});return adopted.kind==="hit"?{facts:rebaseOwnerScriptsV1(adopted.facts,projectRoot,laneRoots),rows:rebaseRowsBetweenRootsV1(observationV1.rebaseGlobalRowsV1(adopted.rows as never,projectRoot) as never,laneRoots,projectRoot) as never}:undefined;},
            persist:entry=>{checkpoint?.save(suffix,entry);if(scope&&producer.storeHalfV1!==undefined)try{producer.storeHalfV1({root:join(dirname(path),"persist"),format:loadedGraphAdmissionFormatV1,registryDigest,owner:owner.name,half:question.half,question:suffix,facts:entry.facts,rows:entry.rows as never});void producer.flushClosureGraphsV1?.().catch(()=>undefined);}catch{}progressPartialMemoV1();const stats=checkpoint?.stats();if(stats!==undefined){const trouble=stats.declined+stats.failed+stats.lost,seen=trouble+"/"+stats.written;report.count({checkpointWrittenFlushes:stats.written,checkpointPendingOwners:stats.pending,...trouble>0?{checkpointDeclinedFlushes:trouble}:{},...stats.failed>0?{checkpointFailedFlushes:stats.failed}:{}});if(seen!==troubleSeen){troubleSeen=seen;process.stderr.write("[owner-checkpoint] "+JSON.stringify({version:1,...stats})+"\n");}}},
            outcome:(kind,rows)=>{report.outcome(kind);vouched.outcome(rows as never);},
            trust:{has:entry=>trust.current.has(entry),add:entry=>trust.current.add(entry)},
            stale:(rows,source)=>staleOwnerRowsReportV1({owner:owner.name,source,rows,request:{half:question.half,targets,inputs:question.half==="inputs"?question.inputs:[]},hold:(collect)=>buildGraphSourceFactsHoldV1(rows,invocation,collect,undefined,true,true),write:line=>process.stderr.write(line)}),
            boundary:error=>staleOwnerManifestFailureV1(error,{root:projectRoot,registry:registry!,owner:owner.name})??producer.ownerBoundaryFailureV1(error,{workspaceRoot:projectRoot,fallback:join(projectRoot,owner.manifest)}),
            observe:priorRows=>{lookup.stage("discovery");return discoverThrough(owner,targets,question,lookup,priorRows);},
          }) as BuildOwnerAdmissionFactsV1;
          return facts;
        }finally{lookup.end();}
      };
      const run=async({owner,targets,inputs}:OwnerObservationRequestV1)=>{
        if(invocation)checkScriptInvocation(invocation);
        if(reseed!==undefined){const looked=await reseed.look();if(looked.owners>0)process.stderr.write("[graph-sibling-reseed] "+JSON.stringify({version:1,...looked})+"\n");}
        const facts=await askOwnerHalvesV1({inputs,targets,empty:producer.EMPTY_OWNER_INPUT_EFFECTS_V1,ask:question=>halfOf(owner,targets,question),merge:producer.mergeOwnerAdmissionFactsV1,resourcesOf:producer.commandResourcesOfV1});
        report.ownerCompleted();memoryReleaseV1.between();ownerRecycle?.afterOwner();return sharing.share(facts);
      };
      return admitSelectedBuildOwnersV1(options.selection,registry!,(owner,targets,inputs)=>run({owner,targets,inputs}) as never,failure=>{process.stderr.write("[graph-owner] "+JSON.stringify({version:1,owners:failure.error.owners,needed:failure.needed,text:failure.needed?failure.error.text:ownerWithheldTextV1(failure.owner,failure.error)})+"\n");},(name,target)=>{const manifest=registry!.owners.find(owner=>owner.name===name)?.manifest;if(manifest===undefined||!manifest.endsWith(".json"))return undefined;try{const targets=(JSON.parse(observation.observedFs.readFileSync(join(projectRoot,manifest),"utf8")) as {targets?:Record<string,unknown>}).targets;return targets===undefined?undefined:Object.hasOwn(targets,target);}catch{return undefined;}},summary=>{report.count({admittedOwners:summary.owners});process.stderr.write("[graph-closure] "+JSON.stringify({version:1,...summary})+"\n");},()=>farm?.ready()===true?farm.size:0,undefined,heavyAhead);
    },{signal:invocation?.control.signal,pinned:pin.pinned,onRound:async event=>{
      memoryReleaseV1.settled();
      const paths=event.paths??[],settled=event.settled===true,evicted=!settled&&scope?evictOwnerFactsReferencingV1(scope,paths):0,first=paths.slice(0,5).map(path=>path.startsWith(projectRoot)?path.slice(projectRoot.length+1):path);
      if(paths.length>0)process.stderr.write("[graph-settle] "+JSON.stringify({version:1,round:event.round,settled,paths:paths.length,first,evicted,text:graphSettleTextV1(event.round,paths.length,first.slice(0,3),evicted,settled)})+"\n");
      if(!settled&&paths.length===0)trust.current=new WeakSet();
      if(!settled&&paths.length>0)await awaitPlannerQuietV1({paths,signal:invocation?.control.signal});
    }})).catch(error=>publishPartialMemoV1(error)).finally(()=>Promise.all([reseed?.close(),segments?.release()])):undefined,found=captured?.value;
    if(selected&&remembered===undefined)timing("admission-discovery",discoveryStarted);
    if(isOwnerRegistryInvalidationV1(found))return found;
    let candidate=found,witnesses:readonly unknown[]=[];
    if(options.sourceRoot!==undefined&&found!==undefined){
      const held=found as BuildOwnerAdmissionV1,{kept,absent}=await buildGraphPresentMembersV1(projectRoot,held.files,invocation),{kept:observedKept,absent:observedAbsent}=await buildGraphPresentMembersV1(projectRoot,held.observedFiles??[],invocation),gone=[...absent,...observedAbsent];
      if(gone.length>0){
        candidate={...held,files:kept,...held.observedFiles===undefined?{}:{observedFiles:observedKept}};
        const named=gone.map(file=>join(projectRoot,file));
        if(scope){forgetOwnerFactsReferencingV1(scope,named);await forgetPersistedPathsV1(forgottenFile,named);}
        process.stderr.write("[graph-snapshot-members] "+JSON.stringify({version:1,dropped:gone.length,first:gone.slice(0,5)})+"\n");
      }
    }
    if(options.sourceRoot===undefined&&found!==undefined&&reconcile.size){
      const held=found as BuildOwnerAdmissionV1,affected=[...new Set([...held.files,...held.observedFiles??[]].filter(file=>reconcile.has(file)))];
      if(affected.length){
        const checked=await buildGraphWitnessedMembersV1(projectRoot,affected,invocation),gone=new Set(checked.absent);
        if(gone.size){
          const files=held.files.filter(file=>!gone.has(file)),directories=inventoryDirectoriesV1.get(held.files);
          if(directories!==undefined)inventoryDirectoriesV1.set(files,directories);
          candidate={...held,files,...held.observedFiles===undefined?{}:{observedFiles:held.observedFiles.filter(file=>!gone.has(file))}};
          witnesses=checked.observations;
          const named=checked.absent.map(file=>join(projectRoot,file));
          if(scope){forgetOwnerFactsReferencingV1(scope,named);await forgetPersistedPathsV1(forgottenFile,named);}
          process.stderr.write("[graph-live-members] "+JSON.stringify({version:1,witnessed:checked.absent.length,first:checked.absent.slice(0,5)})+"\n");
        }
      }
    }
    let admissionObservations=captured?.observations??[];
    if(witnesses.length){
      const builder=createPackedRowListBuilderV1(sharedPackedRowStoreV1());let count=0;
      for(const row of witnesses as readonly {kind:string;path:string;fact:unknown}[])builder.push(row.kind,row.path,row.fact);
      for(const row of admissionObservations as Iterable<{kind:string;path:string;fact:unknown}>){
        if(invocation&&count%4096===0)checkScriptInvocation(invocation);
        builder.push(row.kind,row.path,row.fact);
        if(++count%4096===0)await new Promise<void>(resolve=>setTimeout(resolve,0));
      }
      admissionObservations=builder.finish();
    }
    if(vouch!==undefined)process.stderr.write("[owner-vouch] "+JSON.stringify({version:1,phase:"end",...vouch.counts(),...report.outcomes(),journal:journal?.counts()??null})+"\n");
    if(remembered===undefined&&selected&&scope&&captured!==undefined&&!followUp){
      const publishStarted=performance.now();
      checkpoint?.flush();memoryReleaseV1.settled();
      report.count({observations:captured.observations.length});report.begin("memo-publish",{observations:captured.observations.length});
      if(invocation)checkScriptInvocation(invocation);let published:boolean|undefined;
      try{
        const store=sharedPackedRowStoreV1(),memo=packAdmissionMemoV1({format:loadedGraphAdmissionFormatV1,scope,admission:candidate as BuildOwnerAdmissionV1,observations:admissionObservations,owners:selectedAdmissionFactsV1.entries(scope).filter(entry=>usedSuffixes.has(entry.suffix)),store}),storedAt=Date.now();
        published=await writeAdmissionMemoV1(memoPath,memo,graphSnapshotPolicyV1.maximumSnapshotBytes);
        if(published&&trust.cut&&!journal?.hasExactCursor){const observations=packRowListV1(store,memo.observations);if(observations!==undefined)trust.cut.value={admission:memo.admission,observations,storedAt};}
        if(published&&journal?.hasExactCursor)await journal.seal(admissionMemoObservationDigestV1(memo),memo.observations as JournalRowsV1);
      }catch(error){if(invocation)checkScriptInvocation(invocation);process.stderr.write("[graph-memo] "+JSON.stringify({version:1,published:false,reason:String((error as Error)?.message??error).slice(0,200)})+"\n");}
      if(published===false)process.stderr.write("[graph-memo] "+JSON.stringify({version:1,published:false,reason:"over the snapshot limit",limit:graphSnapshotPolicyV1.maximumSnapshotBytes})+"\n");
      if(published===true&&segments!==undefined)await segments.compact();if(published===true&&scope&&producer.publishAfterReadV1!==undefined)void producer.publishAfterReadV1({workspace:projectRoot,root:join(dirname(path),"persist"),format:loadedGraphAdmissionFormatV1,registryDigest,scope,signal:invocation?.control.signal}).then(answer=>{if(answer.published&&answer.text)process.stderr.write("[graph-plan-seal] "+JSON.stringify({version:1,text:answer.text})+"\n");});
      if(published!==undefined)report.count({published});process.stderr.write("[graph-analysis] "+JSON.stringify({version:1,...observation.sourceAnalysisCountersV1()})+"\n");
      timing("admission-memo-write",publishStarted);
    }
    started=performance.now();
    report.begin("catalog");
    const admission=candidate as BuildOwnerAdmissionV1|undefined,files=admission?.files??buildGraphMembersV1(await workspaceBuildFilesV1(projectRoot,invocation,volatile,vanished)),counts={files:files.length,directories:inventoryDirectoriesV1.get(files)?.length??0};
    report.count(counts);timing("workspace-catalog-lookup",started,counts);started=performance.now();
    report.begin("membership-hash",counts);
    const feed=selected&&scope?await feedOf():undefined,membership=feed===undefined?undefined:await journalMembershipRecordsV1({feed,root:projectRoot,file:join(dirname(path),scope+".membership.json"),signal:invocation?.control.signal});
    const digest=await buildGraphMembershipV1(projectRoot,files,invocation,volatile,vanished,membership);
    if(membership!==undefined){if(!options.verifiedSelection)await membership.done();const seen=membership.counts();process.stderr.write("[graph-journal] "+JSON.stringify({version:1,phase:"membership-hash",reused:seen.reused,probed:seen.probed})+"\n");}
    timing("workspace-membership-hash",started);
    return {files,digest,admission,observations:admissionObservations};
  };
  let inventoryAttempts=0;
  const admissionCut:{value:AdmissionCutV1|undefined}={value:undefined};
  const settledInventory=async(orNothing:boolean):Promise<(Awaited<ReturnType<typeof inventory>>&{volatile?:InventoryVolatileV1})|undefined>=>{
    const started=performance.now(),trust={current:new WeakSet<object>(),cut:admissionCut},relative=(path:string)=>(path.startsWith(projectRoot)?path.slice(projectRoot.length+1):path).split("\\").join("/");
    let attemptStarted=performance.now(),note:{en:string;de:string}|undefined,report=createGraphInventoryAwaitReportV1(),attempts=0;
    const reconcile=new Set<string>();
    const settled=await settleInventoryRoundsV1({
      limits:{repairRounds:GRAPH_LIMITS_V1.repairRounds,volatileRounds:GRAPH_LIMITS_V1.inventoryVolatileRounds,inventoryRounds:GRAPH_LIMITS_V1.inventoryRounds},orNothing,lenient:true,pinned:pin.pinned,immutable:options.sourceRoot!==undefined,
      attempt:async(round,volatile,lenient)=>{
        attempts=round;report=createGraphInventoryAwaitReportV1();attemptStarted=performance.now();
        const value=await sliceReadStepV1("inventory",()=>inventory(report,round>1,trust,new Set([...volatile].map(relative)),lenient?path=>{(volatile as Set<string>).add(join(projectRoot,path));}:undefined,reconcile),{round:++inventoryAttempts},()=>({...report.read(),...(note&&{note})}));
        if(round>1)process.stderr.write("[graph-inventory] "+JSON.stringify({version:1,round,elapsedMilliseconds:Math.round(performance.now()-started),...report.outcomes(),text:graphInventoryTextV1(round,report.outcomes(),Math.round(performance.now()-started))})+"\n");
        memoryReleaseV1.settled();return value;
      },
      follow:error=>{const membership=buildGraphErrorCodeV1(error)==="BUILD_MEMBERSHIP_CHANGED";return {membership,paths:membership?membershipChangePathsV1(projectRoot,error):followedPathsV1(projectRoot,error)};},
      forget:async paths=>{if(!scope)return [];const dirty=forgetOwnerFactsReferencingV1(scope,paths);if(options.sourceRoot!==undefined&&paths.length>0)await forgetPersistedPathsV1(forgottenFile,paths);return dirty;},
      check:()=>{if(invocation)checkScriptInvocation(invocation);},
      pause:(round,membership)=>membership?Promise.resolve():new Promise<void>(accept=>setTimeout(accept,Math.min(round,8)*GRAPH_LIMITS_V1.editFollowPauseMilliseconds)),
      dirty:event=>{
        for(const path of event.paths)reconcile.add(relative(path));
        const first=event.paths.map(relative),text=graphDirtyTextV1(event.round,first,event.owners,event.streak),counts=report.outcomes(),elapsed=Math.round(performance.now()-attemptStarted);
        note={en:text.en.slice(0,480),de:text.de.slice(0,480)};
        process.stderr.write("[graph-retry] "+JSON.stringify({version:1,round:event.round,paths:event.paths.length,first:first.slice(0,5),dirtyOwners:event.owners.slice(0,16),dirtyCount:event.owners.length,streak:event.streak,...counts,elapsedMilliseconds:elapsed,text,retry:graphRetryTextV1(event.round,first[0]??"",event.paths.length,event.owners.length,counts,elapsed)})+"\n");
      },
    });
    if(settled.value===undefined)return undefined;
    if(settled.volatile.paths.length===0)return settled.value;
    const volatilePaths=settled.volatile.paths.map(relative),text=graphVolatileTextV1(volatilePaths,settled.volatile.owners);
    process.stderr.write("[graph-volatile] "+JSON.stringify({version:1,rounds:attempts,paths:volatilePaths.slice(0,16),pathCount:volatilePaths.length,owners:settled.volatile.owners.slice(0,16),ownerCount:settled.volatile.owners.length,text})+"\n");
    return {...settled.value,volatile:{paths:volatilePaths,owners:settled.volatile.owners}};
  };
  let initial;
  if(options.verifiedSelection){
    try { initial=await inventory(createGraphInventoryAwaitReportV1()); }
    catch(error) {
      if(error===verifiedSelectionMissV1||buildGraphErrorCodeV1(error)==="BUILD_MEMBERSHIP_CHANGED"||followedPathsV1(projectRoot,error).length>0)return undefined;
      throw error;
    }
  }else initial=(await settledInventory(false))!;
  if(isOwnerRegistryInvalidationV1(initial)){invalidated("owner-registry");return initial;}
  const {files,digest:before}=initial;
  if(selected&&scope&&!options.verifiedSelection)inventoryHandoverV1({heapBytes:()=>{(globalThis as {Bun?:{gc?:(force:boolean)=>void}}).Bun?.gc?.(true);return process.memoryUsage().heapUsed;},durable:()=>existsSync(memoPath),owners:files.length});
  let phaseStarted=performance.now();
  if(!options.verifiedSelection){await producer.libraryBootstrap;producer.prepareSourceAnalysesV1();(await import("../📥️inference/🗄️workspace-store/🟨️.mjs")).useWorkspaceAnalysisStoreV1(root);timing("source-parser-bootstrap",phaseStarted);}
  let cachedReceipt:any;try{cachedReceipt=JSON.parse(await readFile(authorityPath,"utf8"));}catch(error){if((error as NodeJS.ErrnoException).code!=="ENOENT"&&!(error instanceof SyntaxError))throw error;}
  if(cachedReceipt)try{
    phaseStarted=performance.now();timing("source-authority-read-parse",phaseStarted,{observations:cachedReceipt.observations?.length??0});phaseStarted=performance.now();
    let cachedObservations:readonly unknown[]|undefined;
    if(buildGraphProducerAuthorityV1(cachedReceipt,loadedGraphModuleAuthorityV1)&&cachedReceipt.membership===before){
      try{cachedObservations=decodeAuthorityObservationsV1(cachedReceipt.observations,sourceAuthoritySchema.definitions.ObservationKind.enum,check);}catch{check();}
    }
    timing("source-authority-schema",phaseStarted,{admitted:cachedObservations!==undefined});phaseStarted=performance.now();const factsHold=cachedObservations!==undefined&&await sliceReadStepV1("receipt-check",()=>buildGraphSourceFactsHoldV1(cachedObservations!,invocation));timing("source-authority-facts",phaseStarted,{holds:factsHold});
    if(factsHold){
      phaseStarted=performance.now();const source=await readFile(path,"utf8");timing("graph-file-read",phaseStarted,{bytes:Buffer.byteLength(source)});phaseStarted=performance.now();const digest=createHash("sha256").update(source).digest("hex");timing("graph-content-hash",phaseStarted);if(digest===cachedReceipt.graph){const graph=await image(source);if(selected&&JSON.stringify(graph.admission?.selection)!==JSON.stringify(options.selection))throw Error("Original selected publication scope differs");if(Array.isArray(initial.observations)?await buildGraphSourceFactsHoldV1([...initial.observations,...cachedObservations!],invocation):await buildGraphSourceFactsHoldV1(initial.observations,invocation)&&await buildGraphSourceFactsHoldV1(cachedObservations!,invocation))return graph;}
    }
  }catch(error){const code=buildGraphErrorCodeV1(error);if(code!=="ENOENT"&&code!=="closure-missing")throw error;check();}
  if(options.sealedOnly||options.verifiedSelection)return undefined;
  let captured!:{value:BuildGraphV1;observations:readonly unknown[]};
  let capturedBasis:Basis|undefined;
  const reuse=createPassReuseV1(options.takenMemo===undefined?{}:{memo:options.takenMemo});
  const leanBasis=(value:Basis):Basis=>({...value,observations:[]}),admissionDigests=new WeakMap<object,string>(),admissionDigest=(value:Basis)=>{const key=value.admission as object|undefined;if(key===undefined)return "";let digest=admissionDigests.get(key);if(digest===undefined){digest=createHash("sha256").update(JSON.stringify(key)).digest("hex");admissionDigests.set(key,digest);}return digest;};
  const held=options.sourceRoot!==undefined?initial as NonNullable<Awaited<ReturnType<typeof settledInventory>>>:undefined;
  let basis=leanBasis(initial as Basis),failedFacts:unknown[]=[],failedAuthority:unknown[]=[];initial=undefined as never;
  phaseStarted=performance.now();
  const discoverOnce=(on:Basis)=>observation.captureObservedSourceInputsV1(async()=>{
    for(const source of [...graphSelfUrlsV1(),new URL("../../🧬️schema/📣️publication.json",physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL)),new URL("../../🧬️schema/🔣️.json",physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL)),new URL("../../🧬️schema/📥️authority.json",physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL)),new URL("../../🔣️policy.json",physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL)),new URL("../../../⚡️caching/🔣️policy.json",physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL)),new URL("../../../🗂️workspaces/🔣️policy.json",physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL)),new URL("../../📤️arguments/🧬️schema/🔣️.json",physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL)),new URL("../../../⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🧬️schema/🔣️.json",physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL)),new URL("../../../../../../../🔨️modules/🏃️process/🏗️build/🎚️mode/🧬️schema/🔣️.json",physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL))])observation.observedFs.readFileSync(source);
    const admittedRegistry=readBuildOwnerRegistryV1(JSON.parse(producer.readBuildOwnerRegistrySourceV1(projectRoot)));if(JSON.stringify(admittedRegistry)!==JSON.stringify(registry))return ownerRegistryInvalidationV1;
    askOwnerRegistryV1(projectRoot,registry!,["digest"]);
    for(const source of [new URL("../../🧬️schema/🚪️selection.json",physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL)),new URL("../../🧬️schema/📋️owners.json",physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL)),new URL("../../🧬️schema/🚪️admission.json",physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL)),new URL("../🚪️admission/🟦️.ts",physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL))])observation.observedFs.readFileSync(source);
    return discoverBuildGraphV1(projectRoot,options.selection,registry!,invocation,phaseControl,on.files,on.admission,true,reuse.memo);
  },(rows:unknown[],authority:unknown[])=>{failedFacts=rows;failedAuthority=authority;});
  type Basis=Exclude<Awaited<ReturnType<typeof inventory>>,OwnerRegistryInvalidationV1>;
  const stale:{kind:string;path:string;fact:unknown}[]=[];let moved:string[]=[],staleCount=0,rounds=Math.max(reuse.carried.round,options.roundBudget?.used??0),previousStale="",refreshedSignature="",membershipMoved=false,admissionMoved=false;
  const deferred:{kind:string;path:string;fact:unknown}[]=[];let deferredCount=0;
  const collect=(row:{kind:string;path:string;fact:unknown})=>{if(pin.pinned(row.path)){deferredCount++;if(deferred.length<GRAPH_LIMITS_V1.sealStalePaths)deferred.push(row);return;}staleCount++;if(stale.length<GRAPH_LIMITS_V1.sealStalePaths)stale.push(row);},sameAdmission=(left:Basis,right:Basis)=>!selected||admissionDigest(left)===admissionDigest(right);
  const verify=async(rows:readonly unknown[],round:number)=>{
    deferred.length=0;deferredCount=0;
    const check=(exhaustive=false)=>{let verifiedRows=0;return sliceReadStepV1("facts-hold",()=>buildGraphSourceFactsHoldV1(rows,invocation,collect,count=>{verifiedRows=Math.max(verifiedRows,count);},false,exhaustive),{round},()=>({verifiedRows}));};
    let holds=await check();
    if(!holds&&staleCount===0&&deferredCount>0){deferred.length=0;deferredCount=0;holds=await check(true);}
    return holds||staleCount===0&&deferredCount>0;
  };
  const followed=(current:Awaited<ReturnType<typeof inventory>>|undefined)=>{rounds++;if(options.roundBudget)options.roundBudget.used=Math.max(options.roundBudget.used,rounds);if(current!==undefined&&!isOwnerRegistryInvalidationV1(current))basis=leanBasis(current);};
  const sealAtRegistryMoveV1=async()=>{
    if(captured===undefined||followBoundV1({round:rounds,limit:GRAPH_LIMITS_V1.repairRounds,sealable:true})!=="seal")return false;
    basis=capturedBasis!;stale.length=0;staleCount=0;await verify(captured.observations,rounds+1);membershipMoved=true;admissionMoved=false;
    process.stderr.write("[graph-repair] "+JSON.stringify({round:rounds+1,registry:"moved",sealed:true,staleCount})+"\n");return true;
  };
  for(;;){
    let evicted=false;stale.length=0;staleCount=0;deferred.length=0;deferredCount=0;reuse.boundary({round:rounds,moved});moved=[];
    let produced:Awaited<ReturnType<typeof discoverOnce>>;
    try{produced=await sliceReadStepV1("owners-round",()=>discoverOnce(basis),{round:rounds+1});}catch(error){
      if(invocation)checkScriptInvocation(invocation);if(buildGraphErrorCodeV1(error)==="BUILD_AUTHORITY_CHANGED"||held!==undefined)throw error;
      const current=await settledInventory(true);if(current!==undefined&&isOwnerRegistryInvalidationV1(current))throw error;
      const holds=await verify(failedFacts,rounds+1);
      if(stableOwnerFailureHoldsV1(error,holds)||holds&&current!==undefined&&current.digest===basis.digest&&sameAdmission(basis,current))throw error;
      const bound=followBoundV1({round:rounds,limit:GRAPH_LIMITS_V1.repairRounds,sealable:captured!==undefined});
      if(bound==="fail")throw churnOfFailureV1(stale[0]?.path,error);
      if(bound==="seal"){
        basis=capturedBasis!;stale.length=0;staleCount=0;await verify(captured.observations,rounds+1);
        membershipMoved=current===undefined||current.digest!==basis.digest;admissionMoved=current!==undefined&&!sameAdmission(basis,current);
        process.stderr.write("[graph-repair] "+JSON.stringify({round:rounds+1,failure:true,sealed:true,staleCount,membershipMoved,admissionMoved,cause:String((error as Error)?.message??error).slice(0,200)})+"\n");break;
      }
      process.stderr.write("[graph-repair] "+JSON.stringify({round:rounds+1,failure:true,stale:stale.map(row=>row.path)})+"\n");moved=[...stale.map(row=>row.path),...followedPathsV1(projectRoot,error)];if(scope){evictOwnerFactsReferencingV1(scope,moved);await forgetPersistedPathsV1(forgottenFile,moved);}followed(current);continue;
    }
    if(isOwnerRegistryInvalidationV1(produced.value)){if(await sealAtRegistryMoveV1())break;invalidated("owner-registry",{before:basis.digest});return produced.value;}
    if(rounds===0)timing("graph-original-inference",phaseStarted,{observations:produced.observations.length});
    const current=held??await settledInventory(true);
    if(current!==undefined&&isOwnerRegistryInvalidationV1(current)){if(await sealAtRegistryMoveV1())break;invalidated("owner-registry",{before:basis.digest});return current;}
    const observed=distinctObservationRowsV1((current?.observations??[]) as readonly observationV1.SourceObservationV1[],produced.observations),holds=held!==undefined||await verify(observed,rounds+1);
    membershipMoved=current===undefined||current.digest!==basis.digest;admissionMoved=current!==undefined&&!sameAdmission(basis,current);
    captured={value:produced.value as BuildGraphV1,observations:observed};
    capturedBasis=basis;
    if(holds&&!membershipMoved&&!admissionMoved)break;
    const pinnedDrift=deferredCount>0||(current?.volatile?.paths??[]).some(each=>pin.pinned(join(projectRoot,each)));
    if(pinnedDrift&&staleCount===0){const paths=[...new Set([...deferred.map(row=>row.path),...(current?.volatile?.paths??[]).map(each=>join(projectRoot,each)).filter(pin.pinned)])],text=planPinDeferredTextV1(paths,new Set(deferred.map(row=>row.path)).size,projectRoot);process.stderr.write("[graph-pin] "+JSON.stringify({version:1,round:rounds+1,paths:paths.length,first:paths.slice(0,5).map(each=>each.slice(projectRoot.length+1)),membershipMoved,admissionMoved,text})+"\n");break;}
    const signature=JSON.stringify(stale.map(row=>[row.path,row.fact]).sort());
    if(staleCount>0&&!membershipMoved&&!admissionMoved&&refreshedSignature!==signature){
      const idle=stale.map(row=>row.path);
      if(idleChangeV1({moved:idle,forgotten:paths=>{evicted=true;return(scope?evictOwnerFactsReferencingV1(scope,paths):0)+reuse.references(paths);}})){const first=idle.slice(0,5).map(each=>each.startsWith(projectRoot)?each.slice(projectRoot.length+1):each);process.stderr.write("[graph-idle] "+JSON.stringify({version:1,round:rounds+1,paths:idle.length,first,text:idleChangeTextV1(rounds+1,idle.length,first)})+"\n");break;}
    }
    if(staleCount>0&&!membershipMoved&&!admissionMoved&&signature===previousStale){
      if(refreshedSignature!==signature){refreshedSignature=signature;moved=stale.map(row=>row.path);if(scope){if(!evicted)evictOwnerFactsReferencingV1(scope,moved);await forgetPersistedPathsV1(forgottenFile,moved);}process.stderr.write("[graph-retry] "+JSON.stringify({version:1,reason:"refresh-facts",stale:stale.slice(0,8).map(row=>row.path),staleCount})+"\n");followed(current);continue;}
      process.stderr.write("[graph-retry] "+JSON.stringify({version:1,reason:"unrefreshed-facts",stale:stale.map(row=>row.path)})+"\n");throw observation.staleSourceFactsErrorV1(stale);
    }
    if(followBoundV1({round:rounds,limit:GRAPH_LIMITS_V1.repairRounds,sealable:true})==="seal")break;
    previousStale=signature;const repairStarted=performance.now();process.stderr.write("[graph-repair] "+JSON.stringify({round:rounds+1,stale:stale.slice(0,8).map(row=>row.path),staleCount,membershipMoved,admissionMoved})+"\n");moved=stale.map(row=>row.path);if(scope){if(!evicted)evictOwnerFactsReferencingV1(scope,moved);await forgetPersistedPathsV1(forgottenFile,moved);}followed(current);timing("graph-repair",repairStarted,{round:rounds,holds});
  }
  const verdict=sealVerdictV1({rounds,staleCount:staleCount+deferredCount,stale:[...stale,...deferred],membershipMoved,admissionMoved,projects:captured.value.projects as never,rows:captured.observations as never});
  reportSealV1(verdict);process.stderr.write("[graph-seal] "+JSON.stringify({version:1,mode:verdict.mode,rounds,sealedWithLaterChanges:verdict.sealedWithLaterChanges,laterChangedOwners:verdict.laterChangedOwners,membershipMoved,admissionMoved,owners:Object.keys(verdict.owners).length})+"\n");
  const publishStarted=performance.now(),compact=captured.value;
  const sealAndPublish=async()=>{
    const source=JSON.stringify(compact),digest=createHash("sha256").update(source).digest("hex"),authorityHead=JSON.stringify({version:sourceAuthoritySchema.properties.version.const,module:loadedGraphModuleAuthorityV1,membership:basis.digest,graph:digest,seal:verdict}).slice(0,-1)+',"observations":',authority=authorityHead+encodeAuthorityObservationsV1(captured.observations as readonly observationV1.SourceObservationV1[],graphSnapshotPolicyV1.maximumSnapshotBytes-Buffer.byteLength(authorityHead)-1,check)+"}",graphBytes=Buffer.byteLength(source),authorityBytes=Buffer.byteLength(authority);
    timing("graph-serialize",publishStarted,{graphBytes,authorityBytes});if(graphBytes>graphSnapshotPolicyV1.maximumSnapshotBytes||authorityBytes>graphSnapshotPolicyV1.maximumSnapshotBytes)throw Error("Build graph cache exceeds its finite publication limit: "+graphBytes+" graph bytes, "+authorityBytes+" authority bytes, "+graphSnapshotPolicyV1.maximumSnapshotBytes+" allowed");
    await mkdir(dirname(path),{recursive:true});
    const temporary=path+"."+randomUUID(),receipt=authorityPath+"."+randomUUID();try{await sliceReadStepV1("seal",async()=>{await writeFile(temporary,source,{flag:"wx"});await writeFile(receipt,authority,{flag:"wx"});});if(invocation)checkScriptInvocation(invocation);timing("graph-publication",publishStarted);process.stderr.write("[graph-phase] "+JSON.stringify({summary:phaseRows.map(row=>[row.phase,row.milliseconds])})+"\n");await sliceReadStepV1("seal",()=>critical(async()=>{await rename(temporary,path);await rename(receipt,authorityPath);}));}finally{await Promise.all([rm(temporary,{force:true}),rm(receipt,{force:true})]);}
  };
  await sealAndPublish();captured={value:compact,observations:[]};
  const expandStarted=performance.now();let graph:BuildGraphV1;
  try{graph=readBuildGraphV1(await sliceReadStepV1("seal",()=>portableInputs(root,compact,invocation,phaseControl)));}catch(error){await Promise.all([rm(path,{force:true}),rm(authorityPath,{force:true})]);throw error;}
  timing("graph-expansion",expandStarted);
  return rebaseGraphScriptsV1(graph,projectRoot,laneRoots);
}

/** 🧲️ The attempt of a selected scope offered through the fleet: a sealed generation of another machine whose owners hold here is installed, this machine's own sealed result is published.
 * @see ./🤝️selected-exchange/🔌️attempt/🟦️.ts */
function selectedThroughFleetV1<G>(input:{root:string;invocation:ScriptInvocation;scope:string;staging:string;attempt:()=>Promise<G|undefined>}):Promise<G|undefined>{
  return loadSelectedThroughFleetV1({root:input.root,scope:input.scope,path:join(input.staging,input.scope+".json"),authorityPath:join(input.staging,input.scope+".authority.json"),attempt:input.attempt,sealed:value=>value!==undefined&&!isOwnerRegistryInvalidationV1(value),holds:rows=>buildGraphSourceFactsHoldV1(rows,input.invocation),facts:selectedAdmissionFactsV1,module:loadedGraphModuleAuthorityV1,verdict:({projects,rows})=>sealVerdictV1({rounds:0,staleCount:0,stale:[],membershipMoved:false,admissionMoved:false,projects:projects as never,rows:rows as never}),signal:input.invocation?.control.signal});
}


/** 🔓️ Serves a current sealed graph to any number of shared readers: only a cache-store reader is held, the graph writer and its exclusive lease are never requested, so readers never queue behind a builder that is still inferring. */
async function readSealedBuildGraphV1(root:string,invocation:ScriptInvocation,phaseControl:ResourceLeaseControl,options:{selection:BuildGraphSelectionV1;reuse?:boolean;sourceRoot?:string},registry:BuildOwnerRegistryV1):Promise<BuildGraphV1|OwnerRegistryInvalidationV1|undefined> {
  requireIssuedResourceControlInvocationV1(phaseControl,invocation);checkResourceLeaseControl(phaseControl);checkScriptInvocation(invocation);
  return withOwnerRegistryCustodyV1<BuildGraphV1|OwnerRegistryInvalidationV1|undefined>(phaseControl.signal,contain=>withRepositoryCacheStoreV1(root,"graph",invocation,phaseControl,async(store,actualControl)=>{await store.recheck();checkResourceLeaseControl(actualControl);return contain(()=>loadBuildGraphAttemptV1(root,invocation,actualControl,{...options,sealedOnly:true},registry,undefined));}));
}

/** 🔏️ Reuses a selected publication only after its complete durable authority revalidates in a shared store reader. */
async function readVerifiedBuildGraphSelectionV1(root:string,invocation:ScriptInvocation,phaseControl:ResourceLeaseControl,selection:BuildGraphSelectionV1,sourceRoot?:string):Promise<BuildGraphV1|undefined>{
 requireIssuedResourceControlInvocationV1(phaseControl,invocation);checkResourceLeaseControl(phaseControl);checkScriptInvocation(invocation);
 if(selection.kind!=="tasks"||!graphSliceReadSelectedV1())return undefined;
 selection=readBuildGraphSelectionV1(selection);
 const scope=buildGraphScopeKeyV1(selection,sourceRoot);
 return withOwnerRegistryCustodyV1<BuildGraphV1|undefined>(phaseControl.signal,contain=>withRepositoryBuildGraphSelectionV1(root,invocation,phaseControl,scope,async(store:RepositoryCacheStoreV1,control:ResourceLeaseControl)=>{
  const base=requireNativeStoragePathV1(store.root,join(store.root,"selected",scope));
  const statuses=await Promise.all([".json",".authority.json",".admission.json"].map(suffix=>lstat(base+suffix).catch((error:unknown)=>{
   if(buildGraphErrorCodeV1(error)==="ENOENT")return undefined;
   throw error;
  })));
  if(statuses.some(status=>!status?.isFile()||status.isSymbolicLink())||statuses.reduce((bytes,status)=>bytes+(status?.size??0),0)>graphSnapshotPolicyV1.maximumSnapshotBytes)return contain(async()=>undefined);
  await store.recheck();checkResourceLeaseControl(control);
  const producer=await import("../📥️inference/🟨️.mjs"),registry=readBuildOwnerRegistryV1(JSON.parse(producer.readBuildOwnerRegistrySourceV1(buildGraphAuthorityRootV1(root,sourceRoot))));
  return contain(async()=>{
   const graph=await loadBuildGraphAttemptV1(root,invocation,control,{selection,verifiedSelection:true,sourceRoot},registry,scope);
   await store.recheck();checkResourceLeaseControl(control);checkScriptInvocation(invocation);
   return graph!==undefined&&!isOwnerRegistryInvalidationV1(graph)?graph:undefined;
  });
 },{shared:true}));
}


/** 🔌️ Requires the pinned selected view to carry exactly the requested canonical external roots. */
export function requireBuildGraphExternalInputsV1(graph:BuildGraphV1,inputs:readonly string[]):readonly string[]{const requested=[...new Set(readGenerationExternalInputsV1(inputs).map(name=>{const key=resolveGenerationExternalInputV1(graph.externalNodes,name);if(key===undefined)throw Error("Pinned build graph lacks external input: "+name);return key;}))].sort();if(JSON.stringify(requested)!==JSON.stringify(graph.admission?.externalInputs??[]))throw Error("Original selected external input admission required");return requested;}


export {pendingOwnerRootsV1,vanishedOwnerRootsV1,adoptPendingBuildOwnersV1} from "./🧭️registry-follow/🟦️.ts";

/** 🏷️ Renders the exact owner from the current retained generation closure. */
export function readCurrentBuildProjectV1(root:string,invocation:ScriptInvocation,control:ResourceLeaseControl,name:string,render:boolean,assembleCurrent?: (source:import("../🕰️generations/🔌️load/🟨️.mjs").GenerationAssemblyV1,control:unknown)=>Promise<boolean>){
 return withCurrentBuildGraphV1(root,invocation,control,async host=>(await loadGenerationGraphV1(host,{policy:"current",closure:[name],sealedOnly:true,assembleCurrent,async project(graph,actual){
  const reader=actual as ResourceLeaseControl;
  const record=Object.hasOwn(graph.projects,name)?graph.projects[name]:undefined;
  const {nativeBuildProjectDocumentV1}=await import("../🔍️projection/📡️worker/🟦️.ts");
  const document=record&&render?await nativeBuildProjectDocumentV1(root,record,invocation,reader):undefined;
  checkResourceLeaseControl(reader);checkScriptInvocation(invocation);
  return{record,document,unavailable:graph.unavailable??[]};
 }})).graph);
}

/** 🖼️ Checks current availability before waiting for assembly capacity, then projects under a new authenticated reader. */
export async function projectCurrentBuildGraphV1<T>(root:string,invocation:ScriptInvocation,control:ResourceLeaseControl,body:(graph:BuildGraphV1,reader:ResourceLeaseControl)=>Promise<T>,options:Readonly<{stdoutOnly?:boolean;assembleCurrent?:(source:import("../🕰️generations/🔌️load/🟨️.mjs").GenerationAssemblyV1,control:unknown)=>Promise<boolean>}>={}){
 let openedWriter=false;
 const observeWriter=(host:ReturnType<typeof generationHostV1>)=>({...host,
  withBuilder<T>(...args:Parameters<typeof host.withBuilder<T>>):Promise<T>{
   openedWriter=true;
   return host.withBuilder(...args);
  }
 });
 await withCurrentBuildGraphV1(root,invocation,control,host=>loadGenerationGraphV1(observeWriter(host),{policy:"current",headOnly:true}));
 const {withBuildCapacityV1,requireRanHereV1}=await import("../../🌡️host-capacity/🟦️.ts");
 return requireRanHereV1(await withBuildCapacityV1(["graph","--graph-policy=current"],process.env,()=>withCurrentBuildGraphV1(root,invocation,control,async host=>(await loadGenerationGraphV1(observeWriter(host),{policy:"current",assembleCurrent:options.assembleCurrent,async project(graph,actual){
  const reader=actual as ResourceLeaseControl,result=await body(graph,reader);
  checkResourceLeaseControl(reader);checkScriptInvocation(invocation);
  return result;
 }})).graph),{admitDeferred:true,control,repositoryRoot:root,settledRead:()=>options.stdoutOnly===true&&!openedWriter}));
}

/** 🕸️ Loads the graph and follows the owner registry when inference started before a peer added, moved or removed a native owner.
 * @see ./🧭️registry-follow/🟦️.ts */
export async function loadBuildGraphV1(root:string,invocation:ScriptInvocation,phaseControl:ResourceLeaseControl,options:BuildGraphLoadOptionsV1):Promise<BuildGraphV1> {
  if(options.graph?.overlayOnly){
    requireIssuedResourceControlInvocationV1(phaseControl,invocation);checkResourceLeaseControl(phaseControl);checkScriptInvocation(invocation);
    const selection=readBuildGraphSelectionV1(options.selection);
    if(options.reuse||options.baseline||options.graph.policy!=="fresh"||options.graph.sealedOnly||options.graph.lean||options.graph.closure!==undefined||selection.kind!=="tasks")throw Error("Fresh selected overlay invocation required");
    return withImplementationPinV1(async()=>{const graph=await loadBuildGraphSliceV1(root,invocation,phaseControl,{...options,selection});checkResourceLeaseControl(phaseControl);checkScriptInvocation(invocation);return graph;});
  }
  const attempt=(carried?:RegistryCarryV1)=>loadBuildGraphOnceV1(root,invocation,phaseControl,carried===undefined?options:{...options,takenMemo:carried.takenMemo,roundBudget:carried.budget});
  if(options.reuse)return attempt();
  return settleOwnerRegistryV1(root,attempt,{aborted:()=>invocation?.control.signal.aborted===true,say:line=>{process.stderr.write(line);},sourceRoot:options.sourceRoot});
}


/** 🔪️ Whether a selection other than `all` is read over its owner closure alone, which is the behaviour of a selected read; `SEMIO_BUILD_GRAPH_SLICE_READ=generation` restores the cut from the generation of the whole workspace (staged rollout only). */
export function graphSliceReadSelectedV1(environment:Readonly<Record<string,string|undefined>>=process.env):boolean{return environment.SEMIO_BUILD_GRAPH_SLICE_READ!=="generation";}

async function loadBuildGraphOnceV1(root:string,invocation:ScriptInvocation,phaseControl:ResourceLeaseControl,options:BuildGraphLoadOptionsV1):Promise<BuildGraphV1> {
  if(options.selection?.kind&&!options.baseline&&!options.reuse&&invocation){
    clearPinnedAuthorityV1();
    if(options.selection.kind==="all")return withImplementationPinV1(()=>loadBuildGraphFromSourceV1(root,invocation,phaseControl,options));
    if(graphSliceReadSelectedV1()||!buildGraphGenerationReadV1(options))return withImplementationPinV1(async()=>(await readSealedSelectedGraphV1(root,invocation,phaseControl,options))??loadBuildGraphFromSourceV1(root,invocation,phaseControl,{...options,baseline:true}));
    return withImplementationPinV1(async()=>{
      const sliced=await loadBuildGraphSliceV1(root,invocation,phaseControl,options);
      if(process.env.SEMIO_BUILD_GRAPH_VERIFY==="1")requireSelectedSubgraphV1(sliced,await loadBuildGraphFromSourceV1(root,invocation,phaseControl,options));
      return sliced;
    });
  }
  return loadBuildGraphFromSourceV1(root,invocation,phaseControl,options);
}


/** 🔭️ Serves a selected scope from the newest sealed generation alone: the closure of the selected projects is read through a shared store reader, verified against the live owner registry, the source observations and the toolchain of that generation, and walked through the task prerequisites; no graph writer, no whole graph and no cache inventory take part. Any refusal (nothing sealed, a stale or retired cut, a moved registry, an unknown project, a nested pin) answers undefined and the caller builds or waits for a valid generation as before; a cancellation always propagates.
 * @see ../🔭️sealed-selection/🟦️.ts */
async function readSealedSelectedGraphV1(root:string,invocation:ScriptInvocation,phaseControl:ResourceLeaseControl,options:BuildGraphLoadOptionsV1):Promise<BuildGraphV1|undefined> {
  const selection=readBuildGraphSelectionV1(options.selection);
  if(selection.kind==="all"||options.reuse||options.baseline||!buildGraphGenerationReadV1(options)||options.graph?.overlayOnly||boundGenerationPinV1()!==undefined||process.env.SEMIO_BUILD_GRAPH_SEALED_SELECTION==="off")return undefined;
  const readRegistry=async()=>{const producer=await import("../📥️inference/🟨️.mjs");return readBuildOwnerRegistryV1(JSON.parse(producer.readBuildOwnerRegistrySourceV1(buildGraphAuthorityRootV1(root,options.sourceRoot))));};
  let roots:readonly string[]=[];
  let answer:Awaited<ReturnType<typeof readSealedSelectionV1<BuildGraphV1>>>;
  try{
    const registry=await readRegistry();
    roots=selection.kind==="tasks"||selection.kind==="closure"?[...new Set((selection.kind==="tasks"?selection.tasks:selection.roots).map(task=>task.project))]:selectLiteralBuildProjectsV1(registry.owners,selection.projects,selection.exclude);
    const requested=selection.kind==="tasks"?selection.tasks:selection.kind==="closure"?selection.roots:[];
    const tasks=[...new Set(requested.map(({project,target,configuration})=>{
      const task=project+":"+target;
      return configuration==="prototype"||configuration==="release"?task+":"+configuration:task;
    }))];
    answer=await readSealedSelectionV1({
      selection,roots,registry,registryAgain:readRegistry,signal:invocation.control.signal,
      load:async()=>(await loadGenerationGraphV1(generationHostV1(root,invocation,phaseControl,registry,options.graph?.compact===true),{policy:"fresh",sealedOnly:true,selection,slice:{selection,roots,providers:registry.catalogProviders.map(({consumerRoots,sourcePath})=>({consumerRoots,sourcePath}))},externalInputs:options.graph?.externalInputs})).graph as BuildGraphV1,
      prerequisites:async(graph,mode)=>{
        if(tasks.length===0)return [];
        const {selectedBuildPrerequisitesV1}=await import("../../🧭️selection/📥️closure/🟦️.ts");
        const excludeDependencies=selection.kind==="tasks"&&selection.excludeDependencies===true;
        return (await selectedBuildPrerequisitesV1(graph,{version:1,tasks,mode,excludeDependencies,maximumTasks:65536},invocation)).map(row=>row.project);
      },
    });
  }
  catch(error){
    checkScriptInvocation(invocation);checkResourceLeaseControl(phaseControl);
    process.stderr.write("[graph-sealed-selection] "+JSON.stringify({version:1,fault:String((error as Error)?.message??error).slice(0,300)})+"\n");return undefined;
  }
  checkScriptInvocation(invocation);checkResourceLeaseControl(phaseControl);
  if(answer.kind==="refused"){process.stderr.write("[graph-sealed-selection] "+JSON.stringify({version:1,refused:answer.reason,roots:roots.length})+"\n");return undefined;}
  process.stderr.write("[graph-sealed-selection] "+JSON.stringify({version:1,served:true,roots:roots.length,projects:Object.keys(answer.graph.projects).length,prerequisites:answer.prerequisites})+"\n");
  return answer.graph;
}


/** 🍰️ Derives the graph of a selected scope (tasks or literal owners) from the newest sealed generation: the closure of the selected projects is read, verified and, under a fresh policy, refreshed incrementally. The generation is the only source of a graph: when none is usable it is built first, and a selected project the generation does not know refuses. */
async function loadBuildGraphSliceV1(root:string,invocation:ScriptInvocation,phaseControl:ResourceLeaseControl,options:BuildGraphLoadOptionsV1):Promise<BuildGraphV1> {
  const producer=await import("../📥️inference/🟨️.mjs"),registry=readBuildOwnerRegistryV1(JSON.parse(producer.readBuildOwnerRegistrySourceV1(buildGraphAuthorityRootV1(root,options.sourceRoot)))),selection=readBuildGraphSelectionV1(options.selection);
  if(selection.kind==="all")throw Error("Selected build graph scope required");
  const roots=selection.kind==="tasks"||selection.kind==="closure"?[...new Set((selection.kind==="tasks"?selection.tasks:selection.roots).map(task=>task.project))]:selectLiteralBuildProjectsV1(registry.owners,selection.projects,selection.exclude);
  const loaded=await loadGenerationGraphV1(generationHostV1(root,invocation,phaseControl,registry,options.graph?.compact===true),{policy:options.graph?.policy??"fresh",selection,slice:{selection,roots,providers:registry.catalogProviders.map(({consumerRoots,sourcePath})=>({consumerRoots,sourcePath}))},externalInputs:options.graph?.externalInputs,pin:options.graph?.overlayOnly?undefined:boundGenerationPinV1(),overlayOnly:options.graph?.overlayOnly});options.onStats?.(loaded.stats);return loaded.graph as BuildGraphV1;
}


/** 🔭️ Names the first difference between a generation slice and the selected graph a full selected inference produced, in both directions: every selected project is equal, the dependencies among the selected projects are the same set, and every selected external node is equal; the slice may hold more projects. The oracle of `SEMIO_BUILD_GRAPH_VERIFY=1` for selected scopes. */
function requireSelectedSubgraphV1(slice:BuildGraphV1,selected:BuildGraphV1):void{
  const same=(left:unknown,right:unknown)=>canonicalGenerationJsonV1(left)===canonicalGenerationJsonV1(right),chosen=new Set(Object.keys(selected.projects));
  for(const[name,project]of Object.entries(selected.projects)){if(!slice.projects[name])throw Error(`Graph slice lacks the selected project ${name}`);if(!same(slice.projects[name],project))throw Error(`Graph slice differs from the selected graph at project ${name}`);}
  const inside=(edge:{source:string;target:string})=>chosen.has(edge.source)&&(chosen.has(edge.target)||selected.externalNodes?.[edge.target]!==undefined||slice.externalNodes?.[edge.target]!==undefined);
  const mine=new Set(slice.dependencies.filter(inside).map(edge=>canonicalGenerationJsonV1(edge))),theirs=new Set(selected.dependencies.map(edge=>canonicalGenerationJsonV1(edge)));
  for(const edge of theirs)if(!mine.has(edge))throw Error("Graph slice lacks a selected dependency: "+edge);
  for(const edge of mine)if(!theirs.has(edge))throw Error("Graph slice adds a dependency the selected graph lacks: "+edge);
  for(const[key,node]of Object.entries(selected.externalNodes??{}))if(!same(slice.externalNodes?.[key],node))throw Error(`Graph slice differs from the selected graph at external node ${key}`);
}


type BuildGraphLoadOptionsV1={selection:BuildGraphSelectionV1;reuse?:boolean;baseline?:boolean;takenMemo?:TakenMemoV1;roundBudget?:RoundBudgetV1;sourceRoot?:string;onStats?:(stats:GenerationLoadStatsV1)=>void;graph?:{policy?:"fresh"|"current";closure?:readonly string[];sealedOnly?:boolean;lean?:boolean;compact?:boolean;externalInputs?:readonly string[];overlayOnly?:boolean}};


/** 🪞️ Reads the graph with the project source in `options.sourceRoot` (a held snapshot) while every store, cache and publication stays that of `root`, the original workspace; without one the project source is the workspace itself, a read that follows the moving tree.
 * @see ../../📥️inputs/💾️storage/🟨️.mjs `withBuildGraphProjectSourceV1` */
function loadBuildGraphFromSourceV1(root:string,invocation:ScriptInvocation,phaseControl:ResourceLeaseControl,options:BuildGraphLoadOptionsV1):Promise<BuildGraphV1> {
  return options.sourceRoot===undefined?loadBuildGraphUnpinnedV1(root,invocation,phaseControl,options):withBuildGraphProjectSourceV1(root,options.sourceRoot,()=>loadBuildGraphUnpinnedV1(root,invocation,phaseControl,options));
}

/** 🕸️ Loads the graph with the strict self-checks of the loaded implementation; the generation path runs pinned and completes with what it loaded. A moved owner registry is adopted (the authority snapshot is dropped and the registry read once more, its owners are inferred or served by their own records) and never ends the read: under the pin the next registry read is fixed again, so the loop has no count to give up at and ends with the first candidate that holds. */
async function loadBuildGraphUnpinnedV1(root:string,invocation:ScriptInvocation,phaseControl:ResourceLeaseControl,options:BuildGraphLoadOptionsV1):Promise<BuildGraphV1> {
  requireIssuedResourceControlInvocationV1(phaseControl,invocation);checkResourceLeaseControl(phaseControl);checkScriptInvocation(invocation);
  options={...options,selection:readBuildGraphSelectionV1(options.selection),roundBudget:options.roundBudget??{used:0}};
  if(options.reuse)return withRepositoryBuildGraphPublicationV1(root,phaseControl,async graph=>{checkScriptInvocation(invocation);if(!graph.admission||JSON.stringify(readBuildGraphSelectionV1(graph.admission.selection))!==JSON.stringify(readBuildGraphSelectionV1(options.selection)))throw Error("Original selected build graph admission required");if(options.graph?.externalInputs!==undefined)requireBuildGraphExternalInputsV1(graph,options.graph.externalInputs);return graph;});
  if(!invocation)throw Error("Original build graph producer invocation required");
  if(options.selection.kind==="all"&&buildGraphGenerationReadV1(options)){
    const producer=await import("../📥️inference/🟨️.mjs"),registry=readBuildOwnerRegistryV1(JSON.parse(producer.readBuildOwnerRegistrySourceV1(buildGraphAuthorityRootV1(root,options.sourceRoot))));
    const loadedAll=await loadGenerationGraphV1(generationHostV1(root,invocation,phaseControl,registry),{policy:options.graph?.policy??"fresh",closure:options.graph?.closure,sealedOnly:options.graph?.sealedOnly,lean:options.graph?.lean,externalInputs:options.graph?.externalInputs,pin:boundGenerationPinV1()});
    options.onStats?.(loadedAll.stats);const graph=loadedAll.graph as BuildGraphV1;
    if(process.env.SEMIO_BUILD_GRAPH_VERIFY==="1"&&!options.graph?.closure&&!options.graph?.lean)requireEqualBuildGraphsV1(graph,await loadBuildGraphV1(root,invocation,phaseControl,{selection:options.selection,baseline:true}));
    checkScriptInvocation(invocation);return graph;
  }
  if(options.selection.kind==="tasks"||options.selection.kind==="closure"){
    const selected=await readVerifiedBuildGraphSelectionV1(root,invocation,phaseControl,options.selection,options.sourceRoot);
    if(selected!==undefined)return selected;
  }
  for(;;){
    checkScriptInvocation(invocation);checkResourceLeaseControl(phaseControl);
    const registry=await sliceReadStepV1("registry-read",async()=>{const producer=await import("../📥️inference/🟨️.mjs");checkResourceLeaseControl(phaseControl);return readBuildOwnerRegistryV1(JSON.parse(producer.readBuildOwnerRegistrySourceV1(buildGraphAuthorityRootV1(root,options.sourceRoot))));}),scope=options.selection.kind!=="all"?buildGraphScopeKeyV1(options.selection,options.sourceRoot):undefined;
    if(scope===undefined){const sealed=await readSealedBuildGraphV1(root,invocation,phaseControl,options,registry);if(sealed&&!isOwnerRegistryInvalidationV1(sealed)){checkScriptInvocation(invocation);return sealed;}}
    const graph=await sliceReadWaitStepV1("graph-state",leave=>withOwnerRegistryCustodyV1<BuildGraphV1|OwnerRegistryInvalidationV1|undefined>(phaseControl.signal,contain=>withBuildGraphStateV1(root,invocation,phaseControl,async(store,actualControl,critical)=>{
      const staging=scope?join(store.root,"selected"):store.root;await store.recheck();checkResourceLeaseControl(actualControl);requireNativeStoragePathV1(store.root,staging);await mkdir(staging,{recursive:true});checkResourceLeaseControl(actualControl);const selectedStage=scope?new RegExp("^"+scope+"(?:\\.authority)?\\.json\\.[a-f0-9-]{36}$","u"):undefined;
      await critical(async()=>{const staged=await readdir(staging);checkResourceLeaseControl(actualControl);for(const name of staged){if(!(selectedStage?.test(name)??/^(?:canonical|authority)\.json\.[a-f0-9-]{36}$/u.test(name)))continue;await store.recheck();checkResourceLeaseControl(actualControl);const path=join(staging,name),status=await lstat(path);checkResourceLeaseControl(actualControl);if(!status.isFile()||status.isSymbolicLink()||status.nlink!==1||status.size>graphSnapshotPolicyV1.maximumSnapshotBytes)throw Error("Owned bounded graph staging file required");await rm(path);checkResourceLeaseControl(actualControl);}});
      checkResourceLeaseControl(actualControl);await store.recheck();leave();const attempt=()=>loadBuildGraphAttemptV1(root,invocation,actualControl,options,registry,scope,critical);
      return contain(()=>scope===undefined?attempt():selectedThroughFleetV1({root,invocation,scope,staging,attempt}));
    },scope)));
    checkScriptInvocation(invocation);checkResourceLeaseControl(phaseControl);
    if(graph&&!isOwnerRegistryInvalidationV1(graph))return graph;
    clearPinnedAuthorityV1();process.stderr.write("[graph-repair] "+JSON.stringify({version:1,registry:"adopted"})+"\n");
    await advanceScriptInvocation(invocation,"build:refresh","running");
  }
}
