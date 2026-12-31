import {createHash,randomUUID} from "node:crypto";
import {appendFile,link,mkdir,open,readdir,readFile,rename,rm,stat,unlink,utimes,writeFile} from "node:fs/promises";
import {join} from "node:path";
import {requireRemoteCacheShapeV1} from "../🟦️.ts";
import type {CasStoreV1} from "../../🗄️cas/🗃️store/🟦️.ts";
import type {RemoteCacheBlobRowV1,RemoteCacheDropV1} from "../🧹️collector/🟦️.ts";
import {entryReusedV1,keepValueV1,acquireRemoteCacheLockV1,planRemoteCacheBlobBoundV1,planRemoteCacheCollectionV1,REMOTE_CACHE_COLLECTOR_LOCK_V1,removeRemoteCacheEntryV1,walkRemoteCacheDirectoryV1,type RemoteCacheStepV1} from "../🧹️collector/🟦️.ts";
import {parseRemoteCacheActionResultV1} from "../🔬️action-result/🟦️.ts";
import {RemoteCacheLedgerV1,type RemoteCacheRetentionStatusV1} from "../🧾️ledger/🟦️.ts";
import {judgeRemoteCacheVersionsV1,type RemoteCacheVersionRowV1,type RemoteCacheVersionsV1} from "../🏷️retention/🔢️versions/🟦️.ts";
import {RemoteCacheDroppedKeysV1} from "../🪦️dropped-keys/🟦️.ts";
import {RemoteCacheEndedOutputV1,type RemoteCacheEndedOutputRulesV1} from "../🔚️ended-output/🟦️.ts";
import {readCasPinsV1} from "../../🗄️cas/📌️pins/🟦️.ts";
import {casStoredV1,readCasPackedV1} from "../../🗄️cas/🗜️packed/🟦️.ts";
import {casSpaceTakenV1} from "../../🗄️cas/📏️space/🟦️.ts";
import {requireCasWholeV1,writeCasChunkV1} from "../../🗄️cas/🗃️store/✍️write/🟦️.ts";
import {type RemoteCacheUploadDemandV1,foldPinFingerprintV1,planRemoteCachePinsV1,remoteCacheOwnHolderV1,remoteCachePinPassDueV1,REMOTE_CACHE_PIN_FINGERPRINT_SEED_V1,type RemoteCachePinSourceV1} from "../⚖️pin-budget/🟦️.ts";
import {createCasSlicerV1,sortSlicedV1,type CasSlicerV1} from "../../🗄️cas/⏳️slices/🟦️.ts";
import {readCasHeldCachedV1} from "../../🗄️cas/🫂️holders/🟦️.ts";
import {readRemoteCacheReferencesV1,removeRemoteCacheMetaV1,walkRemoteCacheMetaV1,writeRemoteCacheMetaV1,type RemoteCacheMetaV1} from "../🏷️retention/🟦️.ts";
import {RemoteCacheDigestMapV1,RemoteCacheIndexV1} from "../🗂️index/🟦️.ts";
import {remoteCacheScanIsFullV1,readRemoteCacheSnapshotV1,sweepRemoteCacheLeftoversV1,REMOTE_CACHE_SNAPSHOT_POLICY_V1,writeRemoteCacheSnapshotV1,type RemoteCacheSnapshotRowV1} from "../📸️snapshot/🟦️.ts";
import {protectedKindV1,requireSlotShapeV1,SLOT_GRACE_MILLISECONDS_V1,type DeclarationV1,type StaleCauseV1,type StalenessModeV1,type TombstoneV1} from "../../🪢️slots/🟦️.ts";
import {judgeStalenessIndexV1,stalenessOnArrivalV1,stalenessReportV1,type StalenessReasonV1,type StalenessVerdictV1,type TreeDigestsV1} from "../🏷️retention/🍂️staleness/🟦️.ts";
import {reclaimCasObjectsV1} from "../../🗄️cas/🪦️reclaim/🟦️.ts";
import {REMOTE_CACHE_ORPHANS_V1,remoteCacheOrphanTrackedV1,remoteCacheOrphansDueV1} from "../🧽️orphans/🟦️.ts";
import {CasCapRefusalV1} from "../../🗄️cas/🚦️guard/🟦️.ts";
import {casSettledWithinV1} from "../../🗄️cas/🪩️settled/🟦️.ts";
import {remoteCacheFileBudgetOfMachineV1,remoteCacheWidthV1} from "../📏️fd-budget/🟦️.ts";
import {ownProcessIdentityV1,processHolderAliveV1} from "../../../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts";
import {followAbort,withDeadline} from "../../../../../../../🔨️modules/⏳️async/📦️packages/🟦️typescript/🔔️event-wait/🟦️.ts";

/** 🗂️ Names the three keyspaces one store partitions: Bazel action results, Bazel content blobs and Nx task archives; the only place that spells them, so every other module reads them from here. */
export const REMOTE_CACHE_KINDS_V1={ac:"ac",cas:"cas",nx:"nx"} as const;

/** 🧺️ One keyspace name of {@link REMOTE_CACHE_KINDS_V1}. */
export type RemoteCacheKindV1=typeof REMOTE_CACHE_KINDS_V1[keyof typeof REMOTE_CACHE_KINDS_V1];

/** 📮️ Reports why one write ended: stored, replaced an older value, found an equal or protected value, or was refused. */
export type RemoteCachePutOutcomeV1="created"|"replaced"|"exists"|"digest-mismatch"|"length-mismatch"|"too-large"|"capacity"|"unavailable"|"aborted";

/** 🛡️ The retention law of one store: entries younger than `minimumAgeMilliseconds` are the last to leave when the budget is used and a put is never refused for retention (only an entry larger than the whole bound is, as `too-large`; the minimum age is a target that the status reports as funded or not), the budget is derived from the measured put volume over `targetHours`, `consistencyBatch` entries per collection are checked for blobs that left the host store and every drop is logged until the drop log reaches `dropLogBytes`.
 * @see ../🧾️ledger/🟦️.ts */
export type RemoteCacheRetentionOptionsV1=Readonly<{minimumAgeMilliseconds:number;targetHours:number;consistencyBatch:number;dropLogBytes:number;versionsPerSlot?:number}>;

const hostPutFailureV1=(error:unknown):RemoteCachePutOutcomeV1=>{const row=error as {code?:unknown;key?:unknown}|null;return error instanceof CasCapRefusalV1||row?.code==="ENOSPC"||row?.code==="EDQUOT"||(typeof row?.key==="string"&&row.key.endsWith("disk.low-space"))?"capacity":"unavailable";};

/** 🚨️ The shortest time between two collections that a capacity refusal of the host store asks for: the refusal says the store is at its cap in force, the next upload of the same unit comes seconds later (`retry-after`), so the room is made now and not when the admitted bytes next reach their trigger (five percent of the bound, at most every thirty seconds). */
const CAPACITY_RELIEF_MILLISECONDS_V1=5000;

/** 🪪️ How long after a capacity refusal a write first waits for the relief that refusal started (backpressure), and the longest it waits: the wait ends with the relief, the write's own signal or this bound, then the write goes on and is refused (507) only if the room still is not there. */
export const CAPACITY_PRESSURE_WINDOW_MILLISECONDS_V1=30000;
export const CAPACITY_RELIEF_WAIT_MILLISECONDS_V1=8000;
/** ⏱️ How long one collection may plan and remove before it ends where it is: what it removed stays removed, the rest is left to the next one. A crawling collection must not hold every write that waits for room, and no restart is needed to end it. */
export const COLLECTION_BUDGET_MILLISECONDS_V1=300000;
/** 💤️ The rest before the collection that follows one cut at its budget. */
export const COLLECTION_REST_MILLISECONDS_V1=30000;
/** ✂️ Ends the planning of a collection that used up its budget. */
class CollectionBudgetSpentV1 extends Error{}

/** 🪜️ The fewest entries an index budget allows and the bytes one row is taken to cost before the index measured its own. */
const ENTRY_CAP_FLOOR_V1=1024,ROW_BYTES_BEFORE_MEASURED_V1=1200,TOMBSTONE_ROW_BYTES_V1=96,CAUSE_BYTES_V1=96,TOMBSTONES_WITHOUT_BUDGET_V1=200000;

/** 🔌️ What the store tells the provenance of its server: who put an entry (for the drop rows) and that an entry left (on every removal: eviction, collection, retirement, a superseded or vanished file), so the provenance holds no row of an entry the store no longer has. */
export type RemoteCacheOriginsV1=Readonly<{origin(namespace:string,kind:string,key:string):string|undefined;forget(namespace:string,kind:string,key:string):void}>;

/** 📌️ The shortest time between two writes of the pins a restart inherits (the pins are written at every pin pass that is due, and always at the close). */
const PINS_PERSIST_MILLISECONDS_V1=30000;
/** 📍️ How many blobs a pin pass measures at once (bounded by the file budget): a pass over the persisted pins of a predecessor is tens of thousands of stats, which one after the other took minutes on a loaded host and held back the start of the service that hosts the endpoint. */
const PIN_MEASURE_WIDTH_V1=64;

/** 🧮️ How long the count of the entries stored in the last 24 h is reused while no slot changed: the count walks every sidecar, so a status read for nothing but the bound of an entry never pays for it (the age window moves slowly). */
const PRESENT_REFRESH_MILLISECONDS_V1=5000;

/** 📡️ Progress and housekeeping events of one store, published to the caller without any logging dependency. */
export type RemoteCacheStoreEventV1=Readonly<{stage:"scan";entries:number;bytes:number}>|Readonly<{stage:"evict";entries:number;bytes:number}>|Readonly<{stage:"reclaim";entries:number;bytes:number}>|Readonly<{stage:"ready";entries:number;bytes:number}>|Readonly<{stage:"work";entries:number;bytes:number;phase?:string}>;

/** 🥀️ How a store judges staleness: the mode (`off`, `dry-run` only records, `enforce` retires and refuses), the digests of the synchronized tree, the toolchain identities that are the fleet's (`undefined` judges none), how many examples a report keeps, the milliseconds after which an entry that looks stale on arrival is looked at again and the manifest names of an action result that carry a declaration. */
export type RemoteCacheStalenessOptionsV1=Readonly<{mode:StalenessModeV1;tree:TreeDigestsV1;toolchains?:()=>ReadonlySet<string>|undefined;examples:number;recheckMilliseconds:number;manifestNames:readonly string[]}>;

/** 🧱️ Authors the finite bounds of one store: total bytes, bytes per entry and the idle age after which an entry without a slot is dropped (0 keeps entries until space is needed), the grace in milliseconds that protects entries of builds in flight (default ten minutes), the staleness policy (absent judges nothing), the bytes the index may take in memory (`indexBytes`: the store holds at most as many entries as rows of the measured size of its index fit, the least valuable leave first), the predicate of entries an active claim holds, the bounds of dropping ended output (`endedOutput`, the authored policy by default) and a hook that tests use to simulate a crash between the steps of a removal. */
export type RemoteCacheStoreOptionsV1=Readonly<{endedOutput?:RemoteCacheEndedOutputRulesV1;collectionBudgetMilliseconds?:number;collectionRestMilliseconds?:number;roomWaitMilliseconds?:number;afterCollection?:()=>void;indexBytes?:number;identity?:string;fileBudget?:number;scanRetryMilliseconds?:number;fullScanMilliseconds?:number;snapshotMilliseconds?:number;writeBudgetMilliseconds?:number;directory:string;startupScan?:"await"|"background";sliceMilliseconds?:number;slicer?:()=>CasSlicerV1;closeMilliseconds?:number;maximumBytes:number;maximumEntryBytes:number;maximumAgeMilliseconds:number;host?:CasStoreV1;blobBoundBytes?(upload?:RemoteCacheUploadDemandV1):Promise<number|undefined>|number|undefined;graph?:Readonly<{sharePercent:number;supersedeGraceMilliseconds:number}>;graceMilliseconds?:number;retention?:RemoteCacheRetentionOptionsV1;claimed?:(namespace:string,kind:RemoteCacheKindV1,key:string)=>boolean;staleness?:RemoteCacheStalenessOptionsV1;onStep?:(point:RemoteCacheStepV1)=>void;signal?:AbortSignal;onEvent?:(event:RemoteCacheStoreEventV1)=>void}>;

/** 📌️ What the last pin pass pinned: bytes and objects against the ceiling (the blob bound), the blobs each source lost to the ceiling and the blobs the host store does not hold. */
export type RemoteCachePinStatsV1=Readonly<{bytes:number;objects:number;ceilingBytes:number|null;dropped:Readonly<Record<RemoteCachePinSourceV1,number>>;absent:number}>;

/** 📏️ Describes the current fill of one store: entries, bytes, bounds, retention and the last pin pass. */
export type RemoteCacheStoreUsageV1=Readonly<{entries:number;bytes:number;reservedBytes:number;maximumBytes:number;maximumEntryBytes:number;slotted:number;retained?:RemoteCacheRetentionStatusV1;evictedEntries:number;evictedBytes:number;pins:RemoteCachePinStatsV1|null;blobs:Readonly<{referencedBytes:number|null;boundBytes:number|null;evictedBytes:number;heldSharedBytes:number;graph:Readonly<{protectedEntries:number;protectedBytes:number;reservedBytes:number|null;evictedEntries:number;supersededBytes:number}>}>}>;

/** 🪢️ What a write says about its entry: the slot id (a dedupe hint), for action results the blobs they reference (Nx entries reference their host store body) and what the entry declared it was built from. */
export type RemoteCachePutSlotV1=Readonly<{slot:string;refs?:readonly string[];declaration?:DeclarationV1}>;

/** 📤️ One stored value ready to be streamed. */
export type RemoteCacheEntryV1=Readonly<{path:string;size:number;packed?:boolean}>;

/** 🔑️ Names how a write treats an existing value: `replace` overwrites, `keep` refuses to overwrite and `content` is idempotent because the key is the content digest. */
export type RemoteCachePutModeV1="replace"|"keep"|"content";

/** 🎟️ One entry brought back to current by `claim`. */
export type RemoteCacheClaimOutcomeV1="claimed"|"missing";

const NAMESPACE=/^[a-z0-9][a-z0-9._-]{0,63}$/u,KEYS:Readonly<Record<RemoteCacheKindV1,RegExp>>={ac:/^[0-9a-f]{64}$/u,cas:/^[0-9a-f]{64}$/u,nx:/^[a-z0-9_-]{1,128}$/u};


/** 🔎️ Admits only namespaces and keys that map to exactly one portable file name. */
export function requireRemoteCacheAddressV1(namespace:string,kind:RemoteCacheKindV1,key:string):void{
 if(!NAMESPACE.test(namespace))throw Error("Lowercase remote cache namespace required");
 if(!KEYS[kind]?.test(key))throw Error(`Remote cache key for ${kind} required`);
}

/** 🏛️ Stores remote cache values as files in a bounded directory with atomic writes, content verification and least-recently-used eviction; one process owns a directory at a time, other processes may only collect it. Everything it knows of its entries lives in one compact {@link RemoteCacheIndexV1} (keys, columns and digest ids, no JavaScript object per entry) and every blob it follows for its pins is a digest id of that index, so the retained set grows with the entries alone and the entries are bounded by `indexBytes`.
 * @see ../🗂️index/🟦️.ts */
export class RemoteCacheStoreV1{
 private readonly index=new RemoteCacheIndexV1();
 private readonly inflight=new Set<string>();
 private evictedEntries=0;
 private evictedBytes=0;
 private evictedBlobBytes=0;
 private relievedAt=0;
 private reliefDemand:RemoteCacheUploadDemandV1|undefined;
 private relief:Promise<void>|undefined;
 private room:Readonly<{task:Promise<void>;untilMs:number}>|undefined;
 private resume:ReturnType<typeof setTimeout>|undefined;
 private pressureUntil=0;
 private referencedBlobBytes:number|null=null;
 private lastBound:number|null=null;
 private protectedRows=new Set<number>();
 private protectedBytes=0;
 private graphEvicted=0;
 private heldSharedBytes=0;
 private lastPinned=new RemoteCacheDigestMapV1(this.index.digests);
 private readonly overlap=new RemoteCacheDigestMapV1(this.index.digests);
 private readonly released=new RemoteCacheDigestMapV1(this.index.digests);
 private readonly fresh=new RemoteCacheDigestMapV1(this.index.digests);
 private readonly adopted=new RemoteCacheDigestMapV1(this.index.digests);
 private readonly superseded=new RemoteCacheDigestMapV1<number>(this.index.digests);
 private pinStats:RemoteCachePinStatsV1|null=null;
 private blobPlanned:{fingerprint:number;writtenAt:number}|undefined;
 private pinWritten:{fingerprint:number;writtenAt:number}|undefined;
 private heapRead:(()=>number)|undefined;
 private readonly phaseHeap=new Map<string,{beforeBytes:number;afterBytes:number;milliseconds:number;atMs:number}>();
 private admitted=0;
 private readonly created=new Map<string,number>();
 private orphansAt=0;
 private lastTrigger=0;
 private reserved=0;
 private clock=0;
 private readonly ledger:RemoteCacheLedgerV1|undefined;
 private readonly dropped=new RemoteCacheDroppedKeysV1(20000);
 private readonly endedOutput:RemoteCacheEndedOutputV1;
 private scanned=false;
 private indexing:Promise<void>=Promise.resolve();
 private fullScanAt=0;
 private restored=false;
 private snapshotAt=0;
 private pinsPersistedAt=0;
 private presentAt=0;
 private present=0;
 private judgedRows=0;
 private queuedCollect:Promise<void>|undefined;
 private queuedNeed=0;
 private queuedUpload:RemoteCacheUploadDemandV1|undefined;
 private readonly closing=new AbortController();
 private cursor=0;
 private pinTimer:ReturnType<typeof setTimeout>|undefined;
 private origins:RemoteCacheOriginsV1|undefined;
 private collecting:Promise<void>=Promise.resolve();
 private report:ReturnType<typeof stalenessReportV1>|undefined;
 private readonly refused:Record<string,number>={};
 private readonly retired=new RemoteCacheDigestMapV1<StaleCauseV1>(this.index.digests);
 private readonly causes=new Map<string,StaleCauseV1>();
 private causeBytes=0;
 private readonly writing=join(".tmp",`${process.pid}-${ownProcessIdentityV1().startMs}-${randomUUID()}`);
 private options:RemoteCacheStoreOptionsV1; private constructor(options:RemoteCacheStoreOptionsV1){this.options=options;this.endedOutput=new RemoteCacheEndedOutputV1(options.endedOutput);this.ledger=options.retention===undefined?undefined:new RemoteCacheLedgerV1({clock:()=>Date.now()});}
 /** 🫀️ A slicer whose every real yield of the event loop is announced as a `work` event: a collection that takes minutes shows progress to the launcher that watches the index read, and a loop that never yields shows none. */
 private slice():CasSlicerV1{
  const inner=this.options.slicer?.()??createCasSlicerV1(this.options.sliceMilliseconds??8),announce=this.options.onEvent;
  if(announce===undefined)return inner;
  return Object.freeze({turn:()=>{const yielded=inner.turn();if(yielded!==undefined)announce({stage:"work",entries:this.index.size,bytes:this.index.bytes});return yielded;},longestMilliseconds:()=>inner.longestMilliseconds(),turns:()=>inner.turns()});
 }
 private forget(relative:string):void{const row=this.index.remove(relative);if(row>=0)this.protectedRows.delete(row);if(this.origins===undefined)return;const[namespace,kind,,key]=relative.split("/");if(namespace!==undefined&&kind!==undefined&&key!==undefined)this.origins.forget(namespace,kind,key);}
 /** 🪦️ Holds the tombstone of one retired blob as a digest id of the index, its cause shared by every blob it retired, the newest last. */
 private tombstone(blob:string,cause:StaleCauseV1):void{
  const name="path" in cause?`${cause.path}\u0000${cause.sha256}`:`\u0001${cause.toolchain}`;let held=this.causes.get(name);
  if(held===undefined){held=cause;this.causes.set(name,held);this.causeBytes+=name.length*2+CAUSE_BYTES_V1;}
  const id=this.index.digests.find(blob);if(id>=0)this.retired.delete(id);this.retired.add(blob,held);
 }
 /** ✂️ Keeps the newest tombstones the budget allows (one per entry the cap admits) and the causes they still name. */
 private trimTombstones():void{
  const limit=this.entryCap??TOMBSTONES_WITHOUT_BUDGET_V1;
  for(const id of this.retired.ids()){if(this.retired.size<=limit)break;this.retired.delete(id);}
  const used=new Set<StaleCauseV1>();for(const [,cause] of this.retired.entries())used.add(cause);
  for(const [name,cause] of this.causes)if(!used.has(cause)){this.causes.delete(name);this.causeBytes-=name.length*2+CAUSE_BYTES_V1;}
 }
 /** 🔍️ The tombstones as the judge reads them: the cause of a blob named by its hex digest and every distinct cause. */
 private get tombstones():Readonly<{get(blob:string):StaleCauseV1|undefined;values():Iterable<StaleCauseV1>}>{const retired=this.retired,digests=this.index.digests;return {get:blob=>{const id=digests.find(blob);return id<0?undefined:retired.get(id);},values:()=>this.causes.values()};}
 private isGraph(relative:string):boolean{const row=this.index.row(relative);return row>=0&&protectedKindV1(this.index.declaredKindOf(row));}
 /** 🪙️ The most bytes one entry may hold (a constant of the store, so a request reads it without a census). */
 get maximumEntryBytes():number{return this.options.maximumEntryBytes;}
 get blobBoundBytes():number|null{return this.lastBound;}
 private get grace():number{return this.options.graceMilliseconds??SLOT_GRACE_MILLISECONDS_V1;}
 private storedClock=0;
 private stamp():number{return this.storedClock=Math.max(Date.now(),this.storedClock+1);}
 /** 🧢️ The most entries the index budget allows now: the budget over the measured bytes of one row plus one tombstone with its share of the causes (the store keeps at most one tombstone per entry the cap admits, so index and tombstones together stay within the budget; `undefined` without a budget). */
 get entryCap():number|undefined{
  const budget=this.options.indexBytes;if(budget===undefined)return undefined;
  const row=this.index.size===0?ROW_BYTES_BEFORE_MEASURED_V1:Math.max(256,this.index.footprintBytes/this.index.size),tombstone=TOMBSTONE_ROW_BYTES_V1+(this.retired.size===0?CAUSE_BYTES_V1:this.causeBytes/this.retired.size);
  return Math.max(ENTRY_CAP_FLOOR_V1,Math.floor(budget/(row+tombstone)));
 }

 /** 🚪️ Opens the directory, drops the partial writes of dead processes and indexes the stored values, publishing progress and stopping when cancelled. With `startupScan: "background"` it answers at once and reads the directory behind (`indexed`): reads and writes work from the first moment, and no collection runs before the index is complete, so a successor of a hand-over listens in seconds and never judges or evicts on a partial index. */
 static async open(options:RemoteCacheStoreOptionsV1):Promise<RemoteCacheStoreV1>{
  requireRemoteCacheShapeV1("StoreBounds",Object.fromEntries(Object.entries({maximumBytes:options.maximumBytes,maximumEntryBytes:options.maximumEntryBytes,maximumAgeMilliseconds:options.maximumAgeMilliseconds}).filter(([,value])=>value!==undefined)),"Finite remote cache bounds required");
  if(options.maximumEntryBytes>options.maximumBytes)throw Error("Finite remote cache bounds required: an entry cannot exceed the store");
  const store=new RemoteCacheStoreV1(options);
  await mkdir(store.root,{recursive:true});await mkdir(join(store.root,".tmp"),{recursive:true});
  try{for(const row of JSON.parse(await readFile(join(store.root,".retention","retired.json"),"utf8")) as unknown[]){try{requireSlotShapeV1("Tombstone",row,"tombstone");const{blob,...cause}=row as TombstoneV1;store.tombstone(blob,cause as StaleCauseV1);}catch{}}store.trimTombstones();}catch{}
  for(const name of await readdir(join(store.root,".tmp")))if(!/^\d+-\d+-/u.test(name)||!processHolderAliveV1({pid:Number.parseInt(name,10),startMs:Number(name.split("-")[1])}))await rm(join(store.root,".tmp",name),{recursive:true,force:true});
  await mkdir(store.temporary,{recursive:true});
  await sweepRemoteCacheLeftoversV1(join(store.root,".retention"),pid=>{try{process.kill(pid,0);return true;}catch(error){return (error as NodeJS.ErrnoException).code==="EPERM";}});
  if(store.ledger)try{store.ledger.restore(JSON.parse(await readFile(join(store.root,".retention","ledger.json"),"utf8")));}catch{}
  try{store.dropped.restore(JSON.parse(await readFile(join(store.root,".retention","dropped.json"),"utf8")));}catch{}
  if(options.host&&options.retention)try{await store.restorePins();}catch{}
  const ready=():void=>{options.onEvent?.({stage:"ready",entries:store.index.size,bytes:store.index.bytes});};
  if(options.startupScan==="await"){await store.restoreSnapshot();await store.scan(32,store.restored);await store.saveSnapshot();ready();void store.exclusively(()=>store.collect()).catch(()=>undefined);return store;}
  const scanned=store.exclusively(async()=>{await store.restoreSnapshot();await store.refresh(options.startupScan==="background"?4:32);}).then(ready);
  store.indexing=scanned.catch(()=>undefined);
  if(options.startupScan!=="background")await scanned;
  return store;
 }

 /** ⌛️ Settles once the first read of the directory ended (at once unless the store opened with a background scan). */
 indexed():Promise<void>{return this.indexing;}

 /** 📁️ The versioned root below the store directory. */
 get root():string{return join(this.options.directory,"v1");}
 private get temporary():string{return join(this.root,this.writing);}
 private relative(namespace:string,kind:RemoteCacheKindV1,key:string):string{return `${namespace}/${kind}/${key.slice(0,2)}/${key}`;}
 private path(relative:string):string{return join(this.root,...relative.split("/"));}
 private checkpoint():void{this.options.signal?.throwIfAborted();this.closing.signal.throwIfAborted();}
 private stopping():boolean{return this.options.signal?.aborted===true||this.closing.signal.aborted;}
 /** 🔁️ Records that a collection ended at its budget and starts the next one after a rest. */
 private async resumeLater():Promise<void>{
  await this.journal([{version:1,atMs:Date.now(),kind:"collection-cut",remaining:this.index.size,bytes:this.index.bytes}]);
  if(this.resume!==undefined||this.stopping())return;
  this.resume=setTimeout(()=>{this.resume=undefined;if(!this.stopping())void this.collect().catch(()=>undefined);},this.options.collectionRestMilliseconds??COLLECTION_REST_MILLISECONDS_V1);this.resume.unref?.();
 }
 /** 🚪️ A write over the bound waits for the collection that makes room, at most `roomWaitMilliseconds` from the first write that waited for it: after that every further write is judged at once, so a long collection refuses writes promptly instead of holding them. */
 private async makeRoom(extra:number):Promise<void>{
  const task=this.collect(extra),at=Date.now();
  if(this.room?.task!==task)this.room={task,untilMs:at+(this.options.roomWaitMilliseconds??CAPACITY_RELIEF_WAIT_MILLISECONDS_V1)};
  let timer:ReturnType<typeof setTimeout>|undefined;
  await casSettledWithinV1(task,new Promise<void>(accept=>{timer=setTimeout(accept,Math.max(0,this.room!.untilMs-at));timer.unref?.();}));
  clearTimeout(timer);
 }
 private tick():number{return this.clock=Math.max(Date.now(),this.clock+1);}


 private referenced(namespace:string,kind:RemoteCacheKindV1):boolean{return kind===REMOTE_CACHE_KINDS_V1.nx&&this.options.host!==undefined;}
 private async reference(relative:string):Promise<string|undefined>{
  const path=this.path(relative);let text;try{text=await readFile(path,"utf8");}catch{return undefined;}
  try{const row=JSON.parse(text) as {hash?:unknown};if(typeof row.hash==="string"&&/^[0-9a-f]{64}$/u.test(row.hash))return row.hash;}catch{}
  await unlink(path).catch(()=>undefined);return undefined;
 }
 private async resolve(namespace:string,kind:RemoteCacheKindV1,key:string):Promise<RemoteCacheEntryV1|undefined>{
  const relative=this.relative(namespace,kind,key),hash=await this.reference(relative);
  if(hash===undefined)return undefined;
  const entry=await this.options.host!.open(hash);
  if(entry===undefined){await unlink(this.path(relative)).catch(()=>undefined);return undefined;}
  const now=this.tick()/1000,row=this.index.row(relative);if(row>=0)this.index.touch(row,this.clock);
  void utimes(this.path(relative),now,now).catch(()=>{});
  return Object.freeze({path:entry.path,size:entry.size,packed:entry.packed});
 }

 /** 🔒️ Runs a full scan only while no other process of this directory scans (the successor of a handover and the process it replaces never scan at the same time): the collector lock is the turn, taken again every `scanRetryMilliseconds` until it is free. */
 async exclusively(work:()=>Promise<void>):Promise<void>{
  for(;;){
   this.checkpoint();
   const lock=await acquireRemoteCacheLockV1(this.root,REMOTE_CACHE_COLLECTOR_LOCK_V1);
   if(!lock.held){try{await work();}finally{await lock.release();}return;}
   await new Promise<void>(done=>{const wait=setTimeout(done,this.options.scanRetryMilliseconds??2000);wait.unref();});
  }
 }

 /** 🗺️ Reads the files on disk into the index and the sidecars into its rows, without collecting, as a mark and sweep: every file found marks its row (new files become rows), every row no file marked and nobody used since the scan began leaves; the sidecars follow the same way. Nothing is gathered beside the index, so a scan of half a million entries allocates its file names and nothing that lives on. An `incremental` scan trusts the rows and sidecars this process holds (it is the only writer of its directory, a collector only removes): it lists the names, drops what is gone and reads only what is new; a full scan reads every file again and runs at the start and every `fullScanMilliseconds`. */
 async scan(requested:number=4,incremental:boolean=false):Promise<void>{
  const width=remoteCacheWidthV1(requested,this.options.fileBudget??remoteCacheFileBudgetOfMachineV1()),index=this.index,began=Date.now();
  let found=new Uint8Array(Math.max(1024,index.extent*2)),read=new Uint8Array(found.length),visited=0;
  const mark=(marks:Uint8Array<ArrayBuffer>,row:number):Uint8Array<ArrayBuffer>=>{if(row>=marks.length){const next=new Uint8Array(Math.max(row+1,marks.length*2));next.set(marks);marks=next;}marks[row]=1;return marks;};
  const pass=index.pause();
  try{
   const known=incremental?{get:(key:string)=>{const row=index.row(key);return row<0?undefined:{size:index.sizeOf(row),accessed:index.accessedOf(row)};}}:undefined;
   await walkRemoteCacheDirectoryV1(this.root,(key,size,accessed)=>{
    let row=index.row(key);
    if(row<0)row=index.upsert(key,size,accessed);else if(!incremental&&index.accessedOf(row)<began)index.upsert(key,size,accessed);
    this.clock=Math.max(this.clock,index.accessedOf(row));found=mark(found,row);
   },{concurrency:width,...this.options.signal?{signal:this.options.signal}:{},...known===undefined?{}:{known},onProgress:(_stage,entries,bytes)=>this.options.onEvent?.({stage:"scan",entries,bytes})});
   for(const row of index.rows())if(found[row]!==1&&index.accessedOf(row)<began)this.forget(index.key(row));
   await walkRemoteCacheMetaV1(this.root,{has:(key:string)=>index.row(key)>=0},(key,meta)=>{
    if(++visited%512===0)this.options.onEvent?.({stage:"scan",entries:index.size,bytes:index.bytes});
    const row=index.row(key);if(row<0)return;
    read=mark(read,row);if(meta===undefined||(index.storedAtOf(row)??0)>=began)return;
    index.setMeta(row,meta);this.storedClock=Math.max(this.storedClock,meta.storedAt);
   },this.options.signal,width,incremental?(key:string)=>{const row=index.row(key);return row>=0&&index.hasMeta(row);}:undefined);
   if(!incremental)for(const row of index.rows())if(index.hasMeta(row)&&read[row]!==1&&(index.storedAtOf(row)??0)<began)index.clearMeta(row);
  }finally{index.resume(pass);}
  this.scanned=true;if(!incremental)this.fullScanAt=began;
 }

 /** 🔃️ Scans the directory and collects what exceeds the bounds. */
 async refresh(requested:number=4):Promise<void>{
  const now=Date.now(),full=remoteCacheScanIsFullV1(this.scanned||this.restored,now-this.fullScanAt,this.options.fullScanMilliseconds);
  await this.scan(requested,!full);await this.collect();await this.saveSnapshot();
 }

 private get snapshotPath():string{return join(this.root,".retention",REMOTE_CACHE_SNAPSHOT_POLICY_V1.fileName);}
 /** 📸️ Takes in the snapshot the last run left (the rows and sidecars of its index) as the first walk of the directory, so the scan that follows lists the names and reads only what changed; a snapshot that does not read whole is dropped row by row and the scan reads everything as before. A snapshot older than the full scan interval is taken in for its rows and a full scan follows at once. */
 private async restoreSnapshot():Promise<void>{
  if((this.options.snapshotMilliseconds??REMOTE_CACHE_SNAPSHOT_POLICY_V1.intervalMilliseconds)<=0||this.restored||this.scanned)return;
  const index=this.index,added:string[]=[],slicer=this.slice();
  const pass=index.pause();
  try{
   const read=await readRemoteCacheSnapshotV1(this.snapshotPath,row=>{
    if(index.row(row.key)>=0)return;
    const id=index.upsert(row.key,row.size,row.accessed);added.push(row.key);
    this.clock=Math.max(this.clock,row.accessed);
    if(row.meta!==undefined){index.setMeta(id,row.meta);this.storedClock=Math.max(this.storedClock,row.meta.storedAt);}
   },{...this.options.signal?{signal:this.options.signal}:{},turn:async()=>{await slicer.turn();}});
   if(!read.ok){for(const key of added)this.forget(key);return;}
   this.restored=true;this.fullScanAt=read.savedAt;this.options.onEvent?.({stage:"scan",entries:index.size,bytes:index.bytes});
  }catch{for(const key of added)this.forget(key);}
  finally{index.resume(pass);}
 }
 /** 💾️ Writes the snapshot of the index (at most every `snapshotMilliseconds`, always at the close) once a scan completed it, so the next start reads only what changed; a failed write leaves the previous snapshot. */
 private async saveSnapshot(final:boolean=false):Promise<void>{
  const every=this.options.snapshotMilliseconds??REMOTE_CACHE_SNAPSHOT_POLICY_V1.intervalMilliseconds,now=Date.now();
  if(every<=0||!this.scanned||(!final&&(this.stopping()||now-this.snapshotAt<every)))return;
  this.snapshotAt=now;
  const index=this.index,slicer=this.slice(),rows=function*():Generator<RemoteCacheSnapshotRowV1>{for(const row of index.rows()){if(!index.alive(row))continue;const meta=index.meta(row);yield {key:index.key(row),size:index.sizeOf(row),accessed:index.accessedOf(row),...meta===undefined?{}:{meta}};}};
  try{await writeRemoteCacheSnapshotV1(this.snapshotPath,this.fullScanAt>0?this.fullScanAt:now,rows(),{...final||this.options.signal===undefined?{}:{signal:this.options.signal},turn:async()=>{await slicer.turn();}});}catch{}
 }

 /** 🔬️ Measures the heap around each scheduled phase of a pass (before and after, in bytes, with the duration) once a reader is given: the retained set of every phase is read without a restart from the facts file. */
 observeHeap(read:()=>number):void{this.heapRead=read;}
 phases():Readonly<Record<string,Readonly<{beforeBytes:number;afterBytes:number;milliseconds:number;atMs:number}>>>{return Object.freeze(Object.fromEntries(this.phaseHeap));}
 private async phase<T>(name:string,run:()=>Promise<T>|T):Promise<T>{
  const read=this.heapRead,announce=():void=>{this.options.onEvent?.({stage:"work",entries:this.index.size,bytes:this.index.bytes,phase:name});};
  announce();
  try{
   if(read===undefined)return await run();
   const beforeBytes=read(),began=performance.now();
   try{return await run();}finally{this.phaseHeap.set(name,{beforeBytes,afterBytes:read(),milliseconds:Math.round(performance.now()-began),atMs:Date.now()});}
  }finally{announce();}
 }
 /** 🫧️ Gives back what the index holds beyond its rows (the holes its lists left), the memory a server gives back under pressure; nothing a read or a write needs goes. */
 shed():void{this.index.shrink();}
 /** 🧲️ How many rows every structure of the store holds right now and the bytes the index takes (the retained set of the process, read without a restart): the governor's facts file carries it beside the heap statistics of the runtime. */
 memoryRows():Readonly<Record<string,number>>{return Object.freeze({index:this.index.size,slotted:this.index.slotted,digests:this.index.digests.count,rowExtent:this.index.extent,rowsParked:this.index.parked,digestExtent:this.index.digests.extent,pathExtent:this.index.paths.extent,indexBytes:this.index.footprintBytes,entryCap:this.entryCap??-1,protected:this.protectedRows.size,superseded:this.superseded.size,created:this.created.size,released:this.released.size,fresh:this.fresh.size,pinned:this.lastPinned.size,retired:this.retired.size,causes:this.causes.size,tombstoneBytes:this.retired.size*TOMBSTONE_ROW_BYTES_V1+this.causeBytes,inflight:this.inflight.size,adopted:this.adopted.size,overlap:this.overlap.size,phases:this.phaseHeap.size});}

 /** 🔗️ Links the provenance of the server: a drop row says who put what was dropped, and every entry that leaves the store leaves the provenance with it. */
 useOrigins(origins:RemoteCacheOriginsV1):void{this.origins=origins;}
 /** 🧾️ Whether the store holds an entry now. */
 contains(namespace:string,kind:RemoteCacheKindV1,key:string):boolean{return this.index.row(this.relative(namespace,kind,key))>=0;}

 /** 📐️ The bytes the retention target needs: the measured put volume of the window per hour times the target hours (0 without a retention law or measurement). */
 retentionNeedBytes():number{const retention=this.options.retention;return retention===undefined||this.ledger===undefined?0:this.ledger.status({present:0,minimumAgeSeconds:0,targetHours:retention.targetHours,boundBytes:null}).needBytes;}
 private retentionStatus():{retained?:RemoteCacheRetentionStatusV1}{
  const retention=this.options.retention;if(retention===undefined||this.ledger===undefined)return {};
  const at=Date.now();
  if(at-this.presentAt>PRESENT_REFRESH_MILLISECONDS_V1){const since=at-86400000,index=this.index;let present=0;index.eachRow(row=>{if((index.storedAtOf(row)??-1)>=since)present++;});this.present=present;this.presentAt=at;}
  return {retained:this.ledger.status({present:this.present,minimumAgeSeconds:Math.floor(retention.minimumAgeMilliseconds/1000),targetHours:retention.targetHours,boundBytes:this.lastBound})};
 }

 /** 🪝️ Checks every action result for blobs that left the host store and, with `repair`, drops each one (nothing but the entry goes: its blobs are gone already); answers how many results were checked and which were dangling. */
 async verifyConsistency(repair:boolean,signal?:AbortSignal):Promise<Readonly<{checked:number;dangling:readonly string[];repaired:number}>>{
  const host=this.options.host,dangling:string[]=[],index=this.index;let checked=0,repaired=0;
  if(host===undefined)return {checked,dangling,repaired};
  const pass=index.pause();
  try{
   for(const row of index.rows()){
    if(!index.alive(row)||index.keyspaceOf(row)!=="ac")continue;
    signal?.throwIfAborted();checked++;
    const refs=await this.entryRefIds(row);
    if(refs.length>0&&!(await host.has(Array.from(refs,id=>index.digests.hex(id)))).every(Boolean))dangling.push(index.key(row));
   }
  }finally{index.resume(pass);}
  if(repair)for(const key of dangling){const[namespace,,,name]=key.split("/");await this.remove(namespace!,"ac",name!);repaired++;}
  return {checked,dangling,repaired};
 }

 /** 📏️ Sets the byte bound of a running store (the sizing of the policy recomputes it from the disk); a bound below what the store holds starts a collection that evicts down to it. Refuses a bound under two entries. */
 retune(maximumBytes:number):void{
  if(!Number.isSafeInteger(maximumBytes)||maximumBytes<this.options.maximumEntryBytes*2)throw Error("Finite remote cache bounds required: the store holds at least two entries");
  if(maximumBytes===this.options.maximumBytes)return;
  this.options={...this.options,maximumBytes};
  if(this.index.bytes+this.reserved>maximumBytes)void this.collect().catch(()=>undefined);
 }

 /** 📊️ Reports the current fill. */
 usage():RemoteCacheStoreUsageV1{return Object.freeze({entries:this.index.size,bytes:this.index.bytes,reservedBytes:this.reserved,maximumBytes:this.options.maximumBytes,maximumEntryBytes:this.options.maximumEntryBytes,slotted:this.index.slotted,...this.retentionStatus(),pins:this.pinStats,evictedEntries:this.evictedEntries,evictedBytes:this.evictedBytes,blobs:{referencedBytes:this.referencedBlobBytes,boundBytes:this.lastBound,evictedBytes:this.evictedBlobBytes,heldSharedBytes:this.heldSharedBytes,graph:{protectedEntries:this.protectedRows.size,protectedBytes:this.protectedBytes,reservedBytes:this.graphReserve(this.lastBound),evictedEntries:this.graphEvicted,supersededBytes:this.supersededBytes()}}});}
 private graphReserve(bound:number|null):number|null{const graph=this.options.graph;return bound===null||graph===undefined?null:Math.floor(bound*graph.sharePercent/100);}
 private supersededBytes():number{let bytes=0;const now=Date.now();for(const [id,until] of this.superseded.entries())if(until>now)bytes+=Math.max(0,this.index.digests.size(id));return bytes;}

 /** 🍃️ Looks one value up on disk and marks it recently used; a value another process removed is forgotten. */
 async read(namespace:string,kind:RemoteCacheKindV1,key:string):Promise<RemoteCacheEntryV1|undefined>{
  requireRemoteCacheAddressV1(namespace,kind,key);
  if(kind==="cas"&&this.options.host)return this.options.host.open(key);
  if(this.referenced(namespace,kind))return this.resolve(namespace,kind,key);
  const relative=this.relative(namespace,kind,key),path=this.path(relative);let info;
  try{info=await stat(path);}catch(error){
   if((error as NodeJS.ErrnoException).code!=="ENOENT")throw error;
   this.forget(relative);
   return undefined;
  }
  const now=this.tick();this.index.upsert(relative,info.size,now);
  void utimes(path,now/1000,now/1000).catch(()=>{});
  return Object.freeze({path,size:info.size});
 }

 /** 📖️ Reads one small value completely and marks it recently used; `undefined` when it is absent or larger than the limit. */
 async readBytes(namespace:string,kind:RemoteCacheKindV1,key:string,limit:number):Promise<Uint8Array|undefined>{
  if(kind==="cas"&&this.options.host){const entry=await this.options.host.open(key);return entry&&entry.size<=limit?this.options.host.read(key):undefined;}
  const entry=await this.read(namespace,kind,key);
  if(!entry||entry.size>limit)return undefined;
  try{return entry.packed===true?await readCasPackedV1(entry.path):await readFile(entry.path);}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return undefined;throw error;}
 }

 /** 🧪️ Tells whether a value exists without touching it; a value another process or the host collector removed reads as absent and is forgotten. */
 async has(namespace:string,kind:RemoteCacheKindV1,key:string):Promise<boolean>{
  requireRemoteCacheAddressV1(namespace,kind,key);
  if(kind==="cas"&&this.options.host)return (await this.options.host.has([key]))[0]===true;
  if(this.referenced(namespace,kind))return (await this.resolve(namespace,kind,key))!==undefined;
  const relative=this.relative(namespace,kind,key);
  try{await stat(this.path(relative));return true;}catch(error){
   if((error as NodeJS.ErrnoException).code!=="ENOENT")throw error;
   this.forget(relative);
   return false;
  }
 }

 /** 🗑️ Removes one value; a missing value is not an error. */
 async remove(namespace:string,kind:RemoteCacheKindV1,key:string):Promise<void>{
  requireRemoteCacheAddressV1(namespace,kind,key);
  if(kind==="cas"&&this.options.host)return;
  const relative=this.relative(namespace,kind,key);
  try{await unlink(this.path(relative));}catch(error){if((error as NodeJS.ErrnoException).code!=="ENOENT")throw error;}
  this.forget(relative);if(kind==="ac")this.dropped.add(relative);await removeRemoteCacheMetaV1(this.root,relative).catch(()=>undefined);
 }

 /** 🧹️ Plans and removes, in this order: unusable values, values that are stale against the synchronized tree or unreached (in enforce mode only; never one an active claim holds or one stored within the grace), pieces of the live output of commands that ended (a bounded pass at a time, judged by their content), values that declared nothing idle longer than the authored age, then the least valuable values (stale or unreached, undeclared, live; least recently used first) until the fill is at most nine tenths of the bound and, with an index budget, the entries at most nine tenths of the entry cap; every sweep records what it found (and, in dry-run mode, what it would retire) for `stalenessStatus`; afterwards it offers the blobs no remaining entry references to the host store, which keeps every blob a live pin, a recent access or a workspace hard link protects. Calls queue behind each other, and none runs before the index is complete. */
 collect(need:number=0,upload?:RemoteCacheUploadDemandV1):Promise<void>{
  this.queuedNeed=Math.max(this.queuedNeed,need);
  if(upload!==undefined)this.queuedUpload={
   capBytes:Math.max(this.queuedUpload?.capBytes??0,upload.capBytes),
   reserveBytes:Math.max(this.queuedUpload?.reserveBytes??0,upload.reserveBytes),
  };
  if(this.queuedCollect!==undefined)return this.queuedCollect;
  const start=():Promise<void>=>{
   const wanted=this.queuedNeed,requestedUpload=this.queuedUpload;
   this.queuedNeed=0;
   this.queuedUpload=undefined;
   this.queuedCollect=undefined;
   return this.collectNow(wanted,requestedUpload);
  },next=this.collecting.then(start,start);
  this.queuedCollect=next;this.collecting=next.catch(()=>undefined);return next;
 }

 private async collectNow(need:number,upload:RemoteCacheUploadDemandV1|undefined):Promise<void>{
  if(!this.scanned)return;
  const unbounded=this.slice(),index=this.index,digests=index.digests,until=Date.now()+(this.options.collectionBudgetMilliseconds??COLLECTION_BUDGET_MILLISECONDS_V1),over=():boolean=>Date.now()>=until;
  const slicer:CasSlicerV1={turn:()=>{if(over())throw new CollectionBudgetSpentV1();return unbounded.turn();},longestMilliseconds:()=>unbounded.longestMilliseconds(),turns:()=>unbounded.turns()};
  let cut=false;
  const pass=index.pause();
  try{
   const claimed=(relative:string):boolean=>{
    if(this.inflight.has(relative))return true;
    if(!this.options.claimed)return false;
    const [namespace,kind,,key]=relative.split("/");return this.options.claimed(namespace!,kind as RemoteCacheKindV1,key!);
   };
   const now=Date.now(),order=await this.phase("judge",()=>this.judge(now,slicer)),staleness=this.options.staleness,dangling=await this.phase("dangling",()=>this.findDangling(slicer)),enforcing=order!==undefined&&staleness?.mode==="enforce";
   const rows=function*():Generator<Readonly<{key:string;size:number;accessed:number}>>{for(const row of index.rows())if(index.alive(row))yield {key:index.key(row),size:index.sizeOf(row),accessed:index.accessedOf(row)};};
   const metas={get:(key:string)=>{const row=index.row(key),storedAt=row<0?undefined:index.storedAtOf(row);return storedAt===undefined?undefined:{storedAt};}},verdicts={get:(key:string)=>{const row=index.row(key);return row<0?undefined:index.verdictOf(row);}};
   const ended=await this.phase("endedOutput",()=>this.judgeEndedOutput(now,claimed,slicer));
   const cap=this.entryCap,plan=planRemoteCacheCollectionV1(rows(),{maximumBytes:this.options.maximumBytes,maximumAgeMilliseconds:this.options.maximumAgeMilliseconds,now,need,reserved:this.reserved,...this.options.retention===undefined?{}:{minimumAgeMilliseconds:this.options.retention.minimumAgeMilliseconds},...cap===undefined?{}:{maximumEntries:cap}},dangling,{ended,metas,graceMilliseconds:this.grace,claimed:relative=>claimed(relative)||this.isGraph(relative),...enforcing?{verdicts}:{}});
   const blobDrops=await this.phase("blobBound",()=>this.planBlobBound(plan,enforcing,claimed,slicer,upload));
   const versionsPerSlot=this.options.retention?.versionsPerSlot;if(versionsPerSlot!==undefined)await this.phase("versions",()=>this.judgeVersions(now,versionsPerSlot,slicer));
   let removedEntries=0,removedBytes=0,retiredNow=0;const refs=new Set<string>(),tombstones=new Map<string,StaleCauseV1>(),graphRows:Record<string,unknown>[]=[],dropRows:Record<string,unknown>[]=[],reasons:Record<string,number>={};
   for(const drop of [...plan,...blobDrops]){
    if(this.stopping())break;
    if(over()){cut=true;break;}
    await unbounded.turn();
    let outcome;
    const judgedAt=drop.reason==="ended-output"?ended.get(drop.key):undefined,unchanged=judgedAt===undefined?undefined:()=>{const held=index.row(drop.key);return held>=0&&index.accessedOf(held)===judgedAt&&!claimed(drop.key);};
    try{outcome=await removeRemoteCacheEntryV1(this.root,drop,{...this.options.onStep?{onStep:this.options.onStep}:{},claimed,graceMilliseconds:this.grace,unchanged});}catch(error){if(/^E[A-Z]+$/u.test(String((error as NodeJS.ErrnoException).code)))continue;throw error;}
    if(outcome==="kept")continue;
    const row=index.row(drop.key),kind=row<0?undefined:index.declaredKindOf(row),storedAt=row<0?undefined:index.storedAtOf(row),accessed=row<0?undefined:index.accessedOf(row);
    if(protectedKindV1(kind)){this.graphEvicted++;graphRows.push({version:1,atMs:now,kind:"graph-entry",key:drop.key,reason:drop.reason,tier:kind===undefined?1:2,bytes:drop.size,accessed:accessed??null,storedAt:storedAt??null,slot:row<0?null:index.slotOf(row)??null});}
    reasons[drop.reason]=(reasons[drop.reason]??0)+1;
    if(this.ledger){const[namespace,kindName,,name]=drop.key.split("/"),entry=this.ledger.drop({key:drop.key,reason:drop.reason,origin:this.origins?.origin(namespace!,kindName!,name!),storedAt,accessed,bytes:drop.size});if(drop.reason!=="ended-output")dropRows.push(entry);}
    const verdict=row<0?undefined:index.verdictOf(row),cause=drop.reason==="stale"&&verdict?.state==="stale"?verdict.cause:undefined;
    if(row>=0&&index.refsKnown(row))for(const id of index.refIds(row)){const hash=digests.hex(id);refs.add(hash);if(cause!==undefined)tombstones.set(hash,cause);}
    this.forget(drop.key);if(drop.key.split("/")[1]==="ac"&&drop.reason!=="ended-output")this.dropped.add(drop.key);
    if(drop.reason==="stale")retiredNow++;
    removedEntries++;removedBytes+=drop.size;
   }
   if(order!==undefined&&staleness)await this.record(now,order,retiredNow,tombstones);
   if(removedEntries>0)await this.journal([{version:1,atMs:now,kind:"collection",entries:removedEntries,bytes:removedBytes,reasons,graphEntries:graphRows.length,remaining:index.size,referencedBlobBytes:this.referencedBlobBytes,boundBytes:this.lastBound},...graphRows,...dropRows]);
   await this.saveLedger();
   if(removedEntries){this.evictedEntries+=removedEntries;this.evictedBytes+=removedBytes;this.options.onEvent?.({stage:"evict",entries:removedEntries,bytes:removedBytes});}
   const live=(hash:string):boolean=>{const id=digests.find(hash);return id>=0&&digests.referencedBy(id)>0;};
   if(this.options.host&&refs.size>0&&!this.stopping()){await this.learnRefs(unbounded);for(const hash of refs)if(!live(hash)){const id=digests.find(hash);if(id>=0){this.fresh.delete(id);this.superseded.delete(id);this.overlap.delete(id);}}}
   if(!this.stopping())await this.phase("pins",()=>this.pinLive(unbounded,upload)).catch(()=>undefined);
   if(this.options.host&&(refs.size>0||this.released.size>0)&&!this.stopping()){
    await this.learnRefs(unbounded);
    const orphaned=[...new Set([...refs,...this.released.hexes()])].filter(hash=>!live(hash)&&!this.fresh.holds(hash));
    this.released.clear();
    if(orphaned.length>0){
     let offered=0;
     const within=function*():Generator<string>{while(offered<orphaned.length&&!over())yield orphaned[offered++]!;};
     const freed=await reclaimCasObjectsV1(this.options.host,within(),{...this.options.signal?{signal:this.options.signal}:{}});
     if(freed.entries>0)this.options.onEvent?.({stage:"reclaim",entries:freed.entries,bytes:freed.bytes});
     if(offered<orphaned.length){cut=true;for(const hash of orphaned.slice(offered))this.released.add(hash,true);}
    }
   }
   if(!this.stopping())await this.persistPins();
  }catch(error){if(!(error instanceof CollectionBudgetSpentV1))throw error;cut=true;}
  finally{index.resume(pass);if(cut)await this.resumeLater();this.options.afterCollection?.();}
 }

 /** 🧻️ One bounded pass over the action results for ended pieces of live output; the value is read from its file, so judging does not count as a use. */
 private judgeEndedOutput(now:number,claimed:(relative:string)=>boolean,slicer:CasSlicerV1):Promise<ReadonlyMap<string,number>>{
  const index=this.index;
  return this.endedOutput.judge({extent:index.extent,at:row=>index.alive(row)&&index.keyspaceOf(row)==="ac"?{key:index.key(row),size:index.sizeOf(row),accessed:index.accessedOf(row),stamp:index.storedAtOf(row)??0,declared:index.declaredKindOf(row)!==undefined,referenced:index.refIds(row).length>0}:undefined,read:key=>readFile(this.path(key)).catch(()=>undefined),now,guarded:claimed,turn:()=>slicer.turn(),stopped:()=>this.stopping(),width:remoteCacheWidthV1(Number.MAX_SAFE_INTEGER,this.options.fileBudget??remoteCacheFileBudgetOfMachineV1())});
 }

 private versionsReport:RemoteCacheVersionsV1|undefined;
 /** 🔢️ What the version rule `versionsPerSlot` of the retention would drop, as counted at the last maintenance cycle (it only counts: nothing is dropped by it); `undefined` before the first cycle or without the rule. */
 versions():RemoteCacheVersionsV1|undefined{return this.versionsReport;}
 private async judgeVersions(now:number,versionsPerSlot:number,slicer:CasSlicerV1):Promise<void>{
  const index=this.index,rows:RemoteCacheVersionRowV1[]=[];
  for(const row of index.rows()){
   await slicer.turn();
   if(!index.alive(row)||index.keyspaceOf(row)==="cas"||!index.hasMeta(row)||!index.refsKnown(row))continue;
   const slot=index.slotOf(row),storedAt=index.storedAtOf(row);if(slot===undefined||storedAt===undefined)continue;
   const state=index.verdictOf(row)?.state;
   rows.push({slot,storedAt,accessed:index.accessedOf(row),current:state==="live"||state==="grace",refs:Array.from(index.refIds(row))});
  }
  const report=judgeRemoteCacheVersionsV1(rows,{versionsPerSlot,now,recentMilliseconds:86400000,sizeOf:id=>index.digests.size(id)});
  this.versionsReport=report;
  try{
   const directory=join(this.root,".retention"),log=join(directory,"versions.jsonl");await mkdir(directory,{recursive:true});
   if((await stat(log).catch(()=>undefined))?.size!>5*1048576)await rename(log,log+".1");
   await appendFile(log,JSON.stringify(report)+"\n");
  }catch{}
 }

 private async journal(rows:readonly Record<string,unknown>[]):Promise<void>{
  try{
   const directory=join(this.root,".retention");await mkdir(directory,{recursive:true});
   const log=join(directory,"evictions.jsonl");
   if((await stat(log).catch(()=>undefined))?.size!>(this.options.retention?.dropLogBytes??5*1048576))await rename(log,log+".1");
   await appendFile(log,rows.map(row=>JSON.stringify(row)).join("\n")+"\n");
  }catch{}
 }

 /** 🎚️ Starts a collection in the background when the admitted bytes reached five percent of the blob bound or the entries exceed the entry cap, at most every thirty seconds. */
 private sizeTrigger():void{
  const now=Date.now(),cap=this.entryCap,crowded=cap!==undefined&&this.index.size>cap;
  if(now-this.lastTrigger<30000||!crowded&&(this.lastBound===null||this.admitted<this.lastBound*0.05))return;
  this.admitted=0;this.lastTrigger=now;void this.collect().catch(()=>undefined);
 }

 /** 🧷️ Makes room after the host store refused a write at its cap in force: one collection (the blob bound included) at most once per `CAPACITY_RELIEF_MILLISECONDS_V1`, in the background (a refusal of a larger write inside that time adds its demand to the one follow-up collection that queues behind the running one); the refused write is answered 507 as before and its retry meets the room. */
 private relieve(incomingBytes:number,transient:boolean):void{
  const now=Date.now(),demand={capBytes:transient?0:incomingBytes,reserveBytes:incomingBytes};this.pressureUntil=now+CAPACITY_PRESSURE_WINDOW_MILLISECONDS_V1;
  if(now-this.relievedAt<CAPACITY_RELIEF_MILLISECONDS_V1){
   const known=this.reliefDemand;if(known!==undefined&&demand.capBytes<=known.capBytes&&demand.reserveBytes<=known.reserveBytes)return;
   this.reliefDemand={capBytes:Math.max(known?.capBytes??0,demand.capBytes),reserveBytes:Math.max(known?.reserveBytes??0,demand.reserveBytes)};
   void this.collect(0,demand).catch(()=>undefined);return;
  }
  this.relievedAt=now;this.reliefDemand=demand;
  const running=this.collect(0,demand).catch(()=>undefined).finally(()=>{if(this.relief===running)this.relief=undefined;});this.relief=running;
 }
 /** ⏳️ Backpressure instead of a refusal: while a capacity refusal is recent, a write waits (bounded) for the relief that refusal started, so the collection can evict the least valuable entries and unpin their blobs before the write meets the cap again. */
 private async awaitRelief():Promise<void>{
  const running=this.relief;if(running===undefined||Date.now()>=this.pressureUntil)return;
  let timer:ReturnType<typeof setTimeout>|undefined;
  await casSettledWithinV1(running,new Promise<void>(accept=>{timer=setTimeout(accept,CAPACITY_RELIEF_WAIT_MILLISECONDS_V1);timer.unref?.();}));
  clearTimeout(timer);
 }
 /** 📍️ The size of the blob of a digest id, measured once by one stat and kept in the digest table (a content-addressed blob never changes size); 0 while the host store does not hold it. */
 private async blobSize(id:number):Promise<number>{
  const digests=this.index.digests,known=digests.size(id);if(known>=0)return known;
  const size=await casStoredV1(this.options.host!.objectPath(digests.hex(id))).then(found=>found===undefined?undefined:casSpaceTakenV1(found),()=>undefined);
  if(size===undefined)return 0;
  digests.measured(id,size);return size;
 }
 /** 🌾️ The digest ids of the blobs an entry references: from its sidecar, or read once from its value and kept in its row. */
 private async entryRefIds(row:number):Promise<Int32Array>{
  const index=this.index;
  if(!index.refsKnown(row)){
   const key=index.key(row),kind=index.keyspaceOf(row),found=kind==="ac"||kind==="nx"?await this.referencesOf(key,kind).catch(()=>[] as readonly string[]):[];
   if(index.alive(row)&&index.key(row)===key&&!index.refsKnown(row))index.setRefs(row,found);
  }
  return index.refIds(row);
 }
 /** 📚️ Reads the references of every action result and Nx entry whose references the index does not know yet (once per entry: a sidecar or an earlier read keeps them), so the reference counts of the digest table say which blobs any entry still needs. */
 private async learnRefs(slicer:CasSlicerV1):Promise<void>{
  const index=this.index;
  for(const row of index.rows()){if(!index.alive(row)||index.refsKnown(row))continue;const kind=index.keyspaceOf(row);if(kind!=="ac"&&kind!=="nx")continue;await slicer.turn();await this.entryRefIds(row);}
 }

 /** 🗝️ Keeps the bytes of the blobs the entries reference within the bound that follows the host store's cap in force: the entries of the plan are already leaving, so when the rest still references more than the bound the least valuable entries (stale or unreached, undeclared, declared; least recently used first) leave too, down to nine tenths of it; this is the size budget and applies in every retention mode, it never judges staleness. The rows carry digest ids, the sizes come from the digest table. Without a host store or a bound nothing is planned. */
 private async planBlobBound(plan:readonly RemoteCacheDropV1[],enforcing:boolean,claimed:(relative:string)=>boolean,slicer:CasSlicerV1,upload:RemoteCacheUploadDemandV1|undefined):Promise<readonly RemoteCacheDropV1[]>{
  const host=this.options.host,bound=host===undefined?undefined:await this.options.blobBoundBytes?.(upload);
  if(host===undefined||bound===undefined){this.lastBound=null;this.referencedBlobBytes=null;return [];}
  this.lastBound=bound;
  const index=this.index,digests=index.digests,stamp=foldPinFingerprintV1(REMOTE_CACHE_PIN_FINGERPRINT_SEED_V1,index.size,index.bytes,index.slotted,bound,plan.length,this.judgedRows,enforcing?1:0);
  if(!remoteCachePinPassDueV1(this.blobPlanned,stamp,Date.now()))return [];
  const heldHex=await readCasHeldCachedV1(host.root,host.policy,Date.now()).then(row=>row.digests,()=>new Map<string,string>()),held=new Set<number>();
  for(const hash of heldHex.keys()){const id=digests.find(hash);if(id>=0)held.add(id);}
  const leaving=new Set(plan.map(drop=>drop.key)),now=Date.now(),rows:RemoteCacheBlobRowV1<number>[]=[],counted=new Set<number>();let shared=0;
  for(const row of index.rows()){
   await slicer.turn();
   if(!index.alive(row)||index.keyspaceOf(row)==="cas")continue;
   const key=index.key(row);if(leaving.has(key))continue;
   const refs=await this.entryRefIds(row);if(!index.alive(row))continue;
   for(const id of refs)if(!counted.has(id)){counted.add(id);const size=await this.blobSize(id);if(held.has(id))shared+=size;}
   const stored=index.storedAtOf(row),accessed=index.accessedOf(row),state=index.verdictOf(row)?.state,kind=index.declaredKindOf(row),slot=protectedKindV1(kind)&&stored!==undefined?index.slotOf(row):undefined,born=stored??index.writtenAtOf(row)??0;
   let bytes=0;for(let at=0;at<refs.length;at++){const id=refs[at]!;let first=true;for(let before=0;before<at;before++)if(refs[before]===id){first=false;break;}if(first&&!held.has(id))bytes+=Math.max(0,digests.size(id));}
   rows.push({key,accessed,value:keepValueV1({reused:entryReusedV1(stored??accessed,accessed),idleMilliseconds:now-accessed,bytes}),refs,tier:state==="unreached"||state==="stale"?0:state===undefined||state==="undeclared"?1:2,guarded:claimed(key)||now-born<this.grace,young:this.options.retention!==undefined&&now-born<this.options.retention.minimumAgeMilliseconds,...slot===undefined?{}:{graph:{slot,storedAt:stored!}}});
  }
  const reserve=this.graphReserve(bound),result=planRemoteCacheBlobBoundV1(rows,id=>held.has(id)?0:Math.max(0,digests.size(id)),bound,reserve===null?undefined:{budgetBytes:reserve,now,graceMilliseconds:this.options.graph!.supersedeGraceMilliseconds});
  this.heldSharedBytes=shared;this.protectedRows=new Set(result.protectedKeys.map(key=>index.row(key)).filter(row=>row>=0));this.protectedBytes=result.protectedBytes;
  this.referencedBlobBytes=result.after;
  const drops=result.keys.map(key=>{const row=index.row(key),storedAt=index.storedAtOf(row);return {key,size:index.sizeOf(row),reason:"budget" as const,...storedAt===undefined?{}:{storedAt}};});
  this.blobPlanned=result.keys.length===0?{fingerprint:stamp,writtenAt:Date.now()}:undefined;
  const freed=result.before-result.after;if(freed>0)this.evictedBlobBytes+=freed;
  return drops;
 }

 /** 🧿️ Pins the blobs of the live entries in the host store under this process's holder, so the host store's own eviction by age, cap or partition pressure, which knows no entries, cannot take a blob a live entry needs; the pin lives one hour at most and is renewed by every collection (the maintenance timer), and a dead process loses it at once. Every source counts against the one ceiling, the blob bound of the entries ({@link planRemoteCachePinsV1}): what does not fit is not pinned, so the pins never exceed what the entries may use. The sources are digest ids of the index. Answers the number of pinned blobs.
  * @see ../⚖️pin-budget/🧬️schema/🔣️.json */
 async pinLive(slicer:CasSlicerV1=this.slice(),upload?:RemoteCacheUploadDemandV1):Promise<number>{
  const host=this.options.host;if(!host)return 0;
  const now=Date.now(),bound=await this.options.blobBoundBytes?.(upload)??undefined;
  if(bound!==undefined)this.lastBound=bound;
  const fingerprint=this.pinFingerprint(now,bound);
  if(this.pinStats!==null&&!remoteCachePinPassDueV1(this.pinWritten,fingerprint,now))return this.lastPinned.size;
  const index=this.index;const pass=index.pause();
  try{
   const live=await this.pinCandidates(slicer),graph:number[]=[],entries:number[]=[],superseded:number[]=[];
   for(const [id,until] of [...this.superseded.entries()]){if(until>now)superseded.push(id);else this.superseded.delete(id);}
   for(const row of index.rows()){await slicer.turn();if(index.alive(row)&&index.hasMeta(row)&&protectedKindV1(index.declaredKindOf(row))&&(this.protectedRows.has(row)||this.protectedRows.size===0))for(const id of index.refIds(row))graph.push(id);}
   for(const row of live){await slicer.turn();for(const id of index.refIds(row))entries.push(id);}
   const count=await this.writePins({fresh:[...this.fresh.ids()].reverse(),graph,live:entries,superseded,adopted:[...this.scanned?[]:this.adopted.ids(),...this.overlap.ids()]},slicer,bound);
   if(this.scanned){this.fresh.clear();this.adopted.clear();}
   this.pinWritten={fingerprint:this.pinFingerprint(now,bound),writtenAt:now};return count;
  }finally{index.resume(pass);}
 }

 /** 🔏️ Folds what the pins of a pass are made of into one number without allocating per blob: per slotted row its claim time, reference count, verdict class and whether the graph protects it, the sizes of the sets that feed the pins and the bound; a steady minute folds to the same number and writes no pin. */
 private pinFingerprint(now:number,bound:number|undefined):number{
  const index=this.index;
  let state=foldPinFingerprintV1(REMOTE_CACHE_PIN_FINGERPRINT_SEED_V1,index.size,index.slotted,this.fresh.size,this.adopted.size,this.overlap.size,this.scanned?1:0,bound??0,this.protectedRows.size,this.options.retention===undefined?0:1),live=0;
  for(const [,until] of this.superseded.entries())if(until>now)live++;
  state=foldPinFingerprintV1(state,live);
  index.eachRow(row=>{if(!index.hasMeta(row))return;const verdict=index.verdictOf(row)?.state;state=foldPinFingerprintV1(state,index.storedAtOf(row)!,index.refIds(row).length,verdict==="stale"||verdict==="unreached"?1:0,this.protectedRows.has(row)?1:0);});
  return state;
 }

 private get pinHolder():string{return `remote-cache-live-${this.options.identity??process.pid}`;}
 private get persistedPins():string{return join(this.root,".retention","pinned.json");}

 /** 🔮️ Plans the pins of one pass against the blob bound, writes them and keeps what they no longer cover: the blobs the host store may now take (reclaimed by the next collection when no entry references them). */
 private async writePins(sources:Readonly<Partial<Record<RemoteCachePinSourceV1,readonly number[]>>>,slicer:CasSlicerV1,fresh?:number):Promise<number>{
  const host=this.options.host!,digests=this.index.digests,ceiling=fresh??await this.options.blobBoundBytes?.()??this.lastBound??undefined;
  if(ceiling!==undefined)this.lastBound=ceiling;
  const unmeasured:number[]=[],width=remoteCacheWidthV1(PIN_MEASURE_WIDTH_V1,this.options.fileBudget??remoteCacheFileBudgetOfMachineV1());
  for(const ids of Object.values(sources))for(const id of ids??[])if(digests.size(id)<0)unmeasured.push(id);
  for(let at=0;at<unmeasured.length;at+=width){await Promise.all(unmeasured.slice(at,at+width).map(id=>this.blobSize(id)));await slicer.turn();}
  const plan=planRemoteCachePinsV1<number>(sources,id=>Math.max(0,digests.size(id)),ceiling,this.lastPinned.ids()),pinned=plan.pinned.map(id=>digests.hex(id));
  await host.pin(this.pinHolder,pinned,3600000,slicer);
  for(const id of plan.released)this.released.set(id,true);
  const next=new RemoteCacheDigestMapV1(digests);for(const id of plan.pinned)next.set(id,true);
  for(const id of [...this.released.ids()])if(next.has(id))this.released.delete(id);
  this.lastPinned.clear();this.lastPinned=next;if(Date.now()-this.pinsPersistedAt>=PINS_PERSIST_MILLISECONDS_V1)await this.persistPins();this.pinStats=Object.freeze({bytes:plan.bytes,objects:plan.pinned.length,ceilingBytes:ceiling??null,dropped:plan.dropped,absent:plan.absent});
  return plan.pinned.length;
 }

 /** 🔁️ Pins at start, before the index is read, what the predecessors left: the set the last collection persisted (newest first) and then the pins of live cache servers (a predecessor that stopped released its pins, and the index read takes minutes), as the lowest-priority source counted against the same bound as every other pin, the blob bound or the cap of the pin set where one applies, so what does not fit is dropped oldest first; the first pin pass after the index read replaces them with the pins of the entries. */
 private async restorePins():Promise<void>{
  const host=this.options.host!,mine=this.pinHolder;
  for(const hash of await this.readPersistedPins())this.adopted.add(hash,true);
  for(const [hash,holder] of await readCasPinsV1(host.root,Date.now()))if(remoteCacheOwnHolderV1(holder)&&holder!==mine)this.adopted.add(hash,true);
  if(this.adopted.size>0)await this.writePins({adopted:[...this.adopted.ids()]},this.slice());
 }
 private async readPersistedPins():Promise<readonly string[]>{
  try{const rows:unknown=JSON.parse(await readFile(this.persistedPins,"utf8"));return Array.isArray(rows)?rows.filter((hash):hash is string=>typeof hash==="string"&&/^[0-9a-f]{64}$/u.test(hash)):[];}catch{return [];}
 }
 private async persistPins():Promise<void>{
  if(this.lastPinned.size===0)return;
  this.pinsPersistedAt=Date.now();
  try{const directory=join(this.root,".retention");await mkdir(directory,{recursive:true});const temporary=join(directory,`.pinned.${process.pid}.json`);await writeFile(temporary,JSON.stringify(this.lastPinned.hexes()));await rename(temporary,this.persistedPins);}catch{}
 }

 /** 🗳️ The rows whose blobs the pins keep, newest first: every slotted row that is not stale or unreached and, under a retention law once the index is complete, every action result without a sidecar (its references read once); then, unless the staleness policy enforces, the stale and unreached rows, newest first: they are only counted, so their blobs stay as long as the bound has room and are the first to lose their pin. */
 private async pinCandidates(slicer:CasSlicerV1):Promise<readonly number[]>{
  const index=this.index,rows:number[]=[],outdated:number[]=[],enforcing=this.options.staleness?.mode==="enforce";
  for(const row of index.rows()){if(index.alive(row)&&index.hasMeta(row)){const state=index.verdictOf(row)?.state;if(state!=="stale"&&state!=="unreached")rows.push(row);else if(!enforcing)outdated.push(row);}await slicer.turn();}
  if(this.options.retention!==undefined&&this.scanned)for(const row of index.rows()){if(index.alive(row)&&!index.hasMeta(row)&&index.keyspaceOf(row)==="ac"){await this.entryRefIds(row);rows.push(row);}await slicer.turn();}
  const stamp=(row:number):number=>index.storedAtOf(row)??index.accessedOf(row);
  const newest=(some:number[])=>sortSlicedV1(some,(left,right)=>stamp(right)-stamp(left),slicer);
  return [...await newest(rows),...await newest(outdated)];
 }
 /** 🤝️ Pins, under this process, what a live predecessor of a hand-over pins (`remote-cache-live-*` of another process), so the blobs it puts until it leaves stay pinned when its pins end with it; what the predecessor no longer holds is dropped from the overlap. Answers how many digests were adopted now. */
 async adoptPeers():Promise<number>{
  const host=this.options.host;if(host===undefined||this.options.retention===undefined)return 0;
  const mine=this.pinHolder,theirs=new Set<string>(),digests=this.index.digests;
  for(const [hash,holder] of await readCasPinsV1(host.root,Date.now()))if(remoteCacheOwnHolderV1(holder)&&holder!==mine)theirs.add(hash);
  for(const id of [...this.overlap.ids()])if(!theirs.has(digests.hex(id)))this.overlap.delete(id);
  const fresh=[...theirs].filter(hash=>!this.lastPinned.holds(hash)&&!this.overlap.holds(hash));
  if(fresh.length===0)return 0;
  for(const hash of fresh)this.overlap.add(hash,true);
  await this.writePins({live:[...this.lastPinned.ids()],adopted:[...this.overlap.ids()]},this.slice());return fresh.length;
 }
 private pinSoon():void{if(this.pinTimer!==undefined||this.options.host===undefined)return;this.pinTimer=setTimeout(()=>{this.pinTimer=undefined;void this.pinLive().catch(()=>undefined);},15000);this.pinTimer.unref?.();}
 /** 🩺️ Checks the next `consistencyBatch` action results (a cursor over the rows, no copy of the keys) for blobs that left the host store. */
 private async findDangling(slicer:CasSlicerV1):Promise<ReadonlySet<string>>{
  const host=this.options.host,retention=this.options.retention,found=new Set<string>(),index=this.index;
  if(host===undefined||retention===undefined||!this.scanned)return found;
  const all=index.rows();let count=0;for(const row of all)if(index.keyspaceOf(row)==="ac")all[count++]=row;
  const batch=Math.min(count,retention.consistencyBatch);
  for(let at=0;at<batch;at++){
   await slicer.turn();
   const row=all[(this.cursor+at)%count]!;if(!index.alive(row))continue;
   const refs=await this.entryRefIds(row);
   if(refs.length>0&&index.alive(row)&&!(await host.has(Array.from(refs,id=>index.digests.hex(id)))).every(Boolean))found.add(index.key(row));
  }
  this.cursor=count===0?0:(this.cursor+batch)%count;return found;
 }
 /** 🪦️ Whether the retention dropped this action result and the store still remembers it (the most recent twenty thousand; kept across restarts), so a lookup that finds nothing can be told from one of a key never stored. */
 recentlyDropped(namespace:string,kind:RemoteCacheKindV1,key:string):boolean{return this.dropped.has(`${namespace}/${kind}/${key.slice(0,2)}/${key}`);}
 private async saveLedger():Promise<void>{
  if(this.ledger===undefined)return;
  try{const directory=join(this.root,".retention");await mkdir(directory,{recursive:true});const temporary=join(directory,`ledger-${process.pid}.tmp`);await writeFile(temporary,JSON.stringify(this.ledger.snapshot()));await rename(temporary,join(directory,"ledger.json"));const kept=join(directory,`dropped-${process.pid}.tmp`);await writeFile(kept,JSON.stringify(this.dropped.snapshot()));await rename(kept,join(directory,"dropped.json"));const retained=this.retentionStatus().retained;if(retained!==undefined){const record=join(directory,`status-${process.pid}.tmp`);await writeFile(record,JSON.stringify({version:1,atMs:Date.now(),retained}));await rename(record,join(directory,"status.json"));}}catch{}
 }

 /** 🪐️ Judges every row of the index against the synchronized tree ({@link judgeStalenessIndexV1}): the verdicts are written into the index as one byte per row, the answer is the rows in the order they were judged (`undefined` when staleness is off). */
 private async judge(now:number,slicer:CasSlicerV1):Promise<Int32Array|undefined>{
  const staleness=this.options.staleness;if(staleness===undefined||staleness.mode==="off")return undefined;
  const stop=new AbortController(),releases=[followAbort(stop,this.options.signal),followAbort(stop,this.closing.signal)];
  let order:Int32Array;
  try{order=await judgeStalenessIndexV1(this.index,{now,graceMilliseconds:this.grace,digest:path=>staleness.tree.digest(path),toolchains:staleness.toolchains?.(),retired:this.tombstones,signal:stop.signal,turn:()=>slicer.turn()});}finally{for(const release of releases)release();}
  await staleness.tree.flush().catch(()=>undefined);this.judgedRows=order.length;return order;
 }
 private async record(now:number,order:Int32Array,retired:number,tombstones:ReadonlyMap<string,StaleCauseV1>):Promise<void>{
  const staleness=this.options.staleness!,index=this.index,verdicts=function*():Generator<readonly [string,StalenessVerdictV1]>{for(const row of order){const verdict=index.verdictOf(row);if(verdict!==undefined)yield [index.key(row),verdict];}};
  const report=stalenessReportV1({mode:staleness.mode,now,verdicts:verdicts(),retired,refused:this.refused,examples:staleness.examples});
  this.report=report;
  try{
   const directory=join(this.root,".retention");await mkdir(directory,{recursive:true});
   if(tombstones.size>0){for(const [blob,cause] of tombstones)this.tombstone(blob,cause);this.trimTombstones();const digests=this.index.digests,temporary=join(directory,`retired-${process.pid}.tmp`);await writeFile(temporary,JSON.stringify(Array.from(this.retired.entries(),([id,cause])=>({blob:digests.hex(id),...cause}))));await rename(temporary,join(directory,"retired.json"));}
   const log=join(directory,"sweeps.jsonl");
   if((await stat(log).catch(()=>undefined))?.size!>5*1048576)await rename(log,log+".1");
   await appendFile(log,JSON.stringify(report)+"\n");
  }catch{}
 }

 /** 🌡️ What the last staleness sweep found and what the publish gate refused or would refuse since this store opened (`StalenessReport` of the slot schema); `undefined` before the first sweep or when staleness is off. */
 stalenessStatus():ReturnType<typeof stalenessReportV1>|undefined{return this.report===undefined?undefined:{...this.report,refused:{...this.refused}};}

 /** 🧭️ The mode and the manifest names of the staleness policy (`undefined` when the store judges none). */
 get stalenessPolicy():Readonly<{mode:StalenessModeV1;manifestNames:readonly string[]}>|undefined{const staleness=this.options.staleness;return staleness===undefined||staleness.mode==="off"?undefined:{mode:staleness.mode,manifestNames:staleness.manifestNames};}

 /** 🪵️ The publish gate: whether an entry arriving with this declaration is stale on arrival. In enforce mode answers the reason (and counts it as refused); in dry-run mode counts it as one that would be refused and answers nothing; answers nothing when it is current. */
 async staleOnArrival(declaration:DeclarationV1):Promise<Readonly<{reason:StalenessReasonV1;detail:string}>|undefined>{
  const staleness=this.options.staleness;if(staleness===undefined||staleness.mode==="off")return undefined;
  const found=await stalenessOnArrivalV1(declaration,{digest:path=>staleness.tree.digest(path),recheckMilliseconds:staleness.recheckMilliseconds,toolchains:staleness.toolchains?.()});
  if(found===undefined)return undefined;
  const name=staleness.mode==="enforce"?"stale-on-arrival":"would-refuse-stale-on-arrival";this.refused[name]=(this.refused[name]??0)+1;
  return staleness.mode==="enforce"?found:undefined;
 }

 private async publish(relative:string,slot:RemoteCachePutSlotV1,kind:RemoteCacheKindV1,refs:readonly string[]):Promise<void>{
  const index=this.index,row=index.row(relative),held=row>=0&&index.hasMeta(row),declaration=slot.declaration??(held?index.meta(row)?.declaration:undefined),meta:RemoteCacheMetaV1={version:1,slot:slot.slot,storedAt:this.stamp(),refs:slot.refs??refs,...declaration===undefined?{}:{declaration}};
  if(held&&protectedKindV1(index.declaredKindOf(row))&&this.options.graph!==undefined){const until=Date.now()+this.options.graph.supersedeGraceMilliseconds,next=new Set(meta.refs);for(const hash of index.refsOf(row)??[])if(!next.has(hash))this.superseded.add(hash,until);}
  try{await writeRemoteCacheMetaV1(this.root,this.temporary,relative,meta);const now=index.row(relative);if(now>=0)index.setMeta(now,meta);for(const hash of meta.refs){this.fresh.add(hash,true);this.created.delete(hash);}this.pinSoon();}
  catch(error){if(this.options.signal?.aborted)throw error;}
 }
 private async referencesOf(relative:string,kind:RemoteCacheKindV1):Promise<readonly string[]>{
  if(kind==="cas")return [];
  if(this.referenced(relative.split("/")[0]!,kind)){const hash=await this.reference(relative);return hash===undefined?[]:[hash];}
  const namespace=relative.split("/")[0]!;
  return readRemoteCacheReferencesV1(this.path(relative),kind,parseRemoteCacheActionResultV1,tree=>this.readBytes(namespace,"cas",tree.hash,Math.min(tree.size,16*1048576)));
 }

 /** 🌿️ Makes an existing key current in its slot: its slot id and claim time are recorded (the key was stored again, or a client got a hit on it after a revert, or knows its slot only after the run); a read never does this. Answers `missing` for a key that is not stored. */
 async claim(namespace:string,kind:RemoteCacheKindV1,key:string,slot:string):Promise<RemoteCacheClaimOutcomeV1>{
  requireRemoteCacheAddressV1(namespace,kind,key);
  if(kind==="cas")return "missing";
  const relative=this.relative(namespace,kind,key);
  if(!await this.has(namespace,kind,key))return "missing";
  await this.publish(relative,{slot},kind,await this.referencesOf(relative,kind));return "claimed";
 }

 /** 🔭️ The action results stored under one slot of a namespace, newest first and at most `limit` (16): what a client asks to find the stored unit its own key is nearest to (`SlotKeys` of the fleet schema). Reads the slot chain of the index only, never a file.
  * @see ../../../⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/🧬️schema/🔣️.json */
 keysOfSlot(namespace:string,slot:string,limit=16):readonly Readonly<{key:string;storedAtMs:number}>[]{return this.index.keysOfSlot(namespace,slot,Math.max(0,Math.min(16,limit)));}

 /** ✍️ Streams one value into the store: the body is bounded, hashed when `verify` is set, written to a temporary file and then published atomically; nothing partial is ever visible. */
 async put(namespace:string,kind:RemoteCacheKindV1,key:string,body:AsyncIterable<Uint8Array>|null,input:Readonly<{mode:RemoteCachePutModeV1;verify?:boolean;declaredLength?:number|undefined;slot?:RemoteCachePutSlotV1|undefined;transient?:boolean}>):Promise<RemoteCachePutOutcomeV1>{
  requireRemoteCacheAddressV1(namespace,kind,key);
  const relative=this.relative(namespace,kind,key),slotted=kind!=="cas"&&(input.slot!==undefined||kind==="ac"&&this.options.retention!==undefined);
  if(kind!=="cas")this.inflight.add(relative);
  try{
   const before=this.index.row(relative);if(before>=0&&!this.index.hasMeta(before)&&this.index.refsKnown(before))this.index.clearMeta(before);
   const outcome=await this.store(namespace,kind,key,body,input,relative);
   if(outcome==="created"||outcome==="replaced"){const row=this.index.row(relative);if(row>=0)this.index.wrote(row,Date.now());if(kind==="ac")this.ledger?.put();this.sizeTrigger();}
   if(slotted&&(outcome==="created"||outcome==="replaced"||outcome==="exists"))await this.publish(relative,input.slot??{slot:key},kind,await this.referencesOf(relative,kind));
   if(kind==="ac"&&!slotted&&(outcome==="created"||outcome==="replaced"||outcome==="exists")){
    const refs=await this.referencesOf(relative,kind).catch(()=>[] as readonly string[]),row=this.index.row(relative);
    for(const hash of refs)this.created.delete(hash);
    if(row>=0&&!this.index.hasMeta(row))this.index.setRefs(row,refs);
   }
   return outcome;
  }finally{this.inflight.delete(relative);}
 }

 /** ⏲️ Runs one write to the host store under its budget and the signal of the store: one listener on that long-lived signal for the time of the write, removed when it ends (a composite signal per write outlives its write in the runtime). */
 private write<T>(work:(signal:AbortSignal)=>Promise<T>):Promise<T>{return withDeadline((this.options.writeBudgetMilliseconds??10000)+(this.options.host?.policy?.admissionBudgetMs??0),this.options.signal,work);}
 /** 🧽️ Offers back to the host store the blobs this process created that no entry claimed within the grace (the client never sent the action result that names them: the entry vanished on the client, its upload failed or expired, or it was refused); the host store keeps every protection, so a pinned, held, leased, linked or recent blob stays. One pass per throttle, at most one batch, and the blobs leave the follow list whether they were removed or protected. */
 private async releaseOrphans():Promise<void>{
  const host=this.options.host,now=Date.now();
  if(!host||this.created.size===0||now-this.orphansAt<REMOTE_CACHE_ORPHANS_V1.throttleMs)return;
  this.orphansAt=now;const due=remoteCacheOrphansDueV1(this.created,now);if(due.length===0)return;
  for(const hash of due)this.created.delete(hash);
  const freed=await reclaimCasObjectsV1(host,due,{...this.options.signal?{signal:this.options.signal}:{}});
  if(freed.entries>0)this.options.onEvent?.({stage:"reclaim",entries:freed.entries,bytes:freed.bytes});
 }
 /** 💾️ Writes one blob or entry. The blob bound judges what the entries of the cache may reference, so a leased input of a running operation (`transient`), which no entry references, is judged by the guard of the host store alone.
  * @see ./🧪️tests/🌡️pressure-relief/🟦️.ts */
 private async store(namespace:string,kind:RemoteCacheKindV1,key:string,body:AsyncIterable<Uint8Array>|null,input:Readonly<{mode:RemoteCachePutModeV1;verify?:boolean;declaredLength?:number|undefined;transient?:boolean}>,relative:string):Promise<RemoteCachePutOutcomeV1>{
  const declared=input.declaredLength;
  if(kind==="cas"&&this.options.host){
   if(declared!==undefined&&declared>this.options.maximumEntryBytes)return "too-large";
   await this.awaitRelief();
   if(input.transient!==true&&declared!==undefined&&this.lastBound!==null&&declared>this.lastBound){
    if(this.lastBound>0)return "too-large";
    this.relieve(declared,input.transient===true);
    return "capacity";
   }
   let result;
   try{result=await this.write(signal=>this.options.host!.putChecked(body??[],{hash:key,maxBytes:this.options.maximumEntryBytes,...(declared===undefined?{}:{size:declared}),...(input.transient===true?{transient:true}:{})},signal));}
   catch(error){if(this.options.signal?.aborted)throw error;if(error instanceof CasCapRefusalV1)this.relieve(declared??0,input.transient===true);return hostPutFailureV1(error);}
   if(result.outcome==="created"){this.admitted+=result.digest?.size??declared??0;this.ledger?.volume(result.digest?.size??declared??0);if(input.transient!==true&&remoteCacheOrphanTrackedV1(this.created.size))this.created.set(key,Date.now());this.sizeTrigger();}
   void this.releaseOrphans().catch(()=>undefined);
   return result.outcome==="exists"?"exists":result.outcome;
  }
  if(this.referenced(namespace,kind)){
   const known=input.mode!=="replace"&&await this.has(namespace,kind,key);
   if(known)return "exists";
   if(declared!==undefined&&declared>this.options.maximumEntryBytes)return "too-large";
   let result;
   await this.awaitRelief();
   try{result=await this.write(signal=>this.options.host!.putChecked(body??[],{maxBytes:this.options.maximumEntryBytes,...(declared===undefined?{}:{size:declared})},signal));}
   catch(error){if(this.options.signal?.aborted)throw error;if(error instanceof CasCapRefusalV1)this.relieve(declared??0,false);return hostPutFailureV1(error);}
   if(!result.digest)return result.outcome as RemoteCachePutOutcomeV1;
   if(result.outcome==="created")this.admitted+=result.digest.size;
   const target=this.path(relative),temporary=join(this.temporary,randomUUID());
   await mkdir(this.path(`${namespace}/${kind}/${key.slice(0,2)}`),{recursive:true});
   const reference=JSON.stringify({version:1,hash:result.digest.hash,size:result.digest.size});
   await writeFile(temporary,reference);await rename(temporary,target);
   this.index.upsert(relative,reference.length,this.tick());
   return "created";
  }
  if(input.mode!=="replace"&&await this.has(namespace,kind,key))return "exists";
  if(declared!==undefined&&declared>this.options.maximumEntryBytes)return "too-large";
  const temporary=join(this.temporary,randomUUID()),hash=input.verify?createHash("sha256"):undefined;let held=0,written=0,handle;
  const reserve=async(extra:number):Promise<boolean>=>{
   if(this.index.bytes+this.reserved+extra>this.options.maximumBytes){await this.makeRoom(extra);if(this.index.bytes+this.reserved+extra>this.options.maximumBytes)return false;}
   this.reserved+=extra;held+=extra;return true;
  };
  try{
   if(declared!==undefined&&!await reserve(declared))return "capacity";
   handle=await open(temporary,"wx");
   if(body){
    let outcome:RemoteCachePutOutcomeV1|undefined,unwritten=false;
    try{
     for await(const chunk of body){
      this.checkpoint();written+=chunk.byteLength;
      if(written>this.options.maximumEntryBytes){outcome="too-large";break;}
      if(written>held&&!await reserve(written-held)){outcome="capacity";break;}
      hash?.update(chunk);await writeCasChunkV1(handle,chunk,this.options.signal).catch(error=>{unwritten=true;throw error;});
     }
    }catch(error){if(unwritten||(error as NodeJS.ErrnoException).syscall!==undefined)throw error;outcome="aborted";}
    if(outcome)return outcome;
   }
   await handle.close();handle=undefined;
   if(declared!==undefined&&written!==declared)return "length-mismatch";
   if(hash&&hash.digest("hex")!==key)return "digest-mismatch";
   await requireCasWholeV1(temporary,written);
   await mkdir(this.path(`${namespace}/${kind}/${key.slice(0,2)}`),{recursive:true});
   const final=this.path(relative);
   if(input.mode==="keep"){try{await link(temporary,final);}catch(error){if((error as NodeJS.ErrnoException).code==="EEXIST")return "exists";throw error;}}
   else await rename(temporary,final);
   const previous=this.index.row(relative)>=0;
   this.index.upsert(relative,written,this.tick());
   return previous?"replaced":"created";
  }finally{
   this.reserved-=held;await handle?.close().catch(()=>{});await unlink(temporary).catch(()=>{});
   if(this.index.bytes+this.reserved>this.options.maximumBytes)void this.collect().catch(()=>{});
  }
 }

 /** 🔚️ Removes this process's partial-write area; stored values stay for the next start. */
 async close():Promise<void>{
  if(this.pinTimer!==undefined)clearTimeout(this.pinTimer);
  if(this.resume!==undefined)clearTimeout(this.resume);
  this.closing.abort();
  await Promise.race([this.collecting.catch(()=>{}),new Promise<void>(done=>{const wait=setTimeout(done,this.options.closeMilliseconds??5000);wait.unref();})]);
  await this.persistPins();await Promise.race([this.saveSnapshot(true),new Promise<void>(done=>{const wait=setTimeout(done,this.options.closeMilliseconds??5000);wait.unref();})]);await this.options.host?.release(this.pinHolder).catch(()=>undefined);await rm(this.temporary,{recursive:true,force:true});}
}
