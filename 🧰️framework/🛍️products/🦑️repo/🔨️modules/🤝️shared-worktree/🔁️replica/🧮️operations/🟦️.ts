import {INDEX_BASE_V1,INDEX_PREFIX_V1,gitStateV1,indexRealmV1,normaliseGitConfigV1,observeTreeV1,resolveGitV1,stageHealthV1,verifyIndexV1} from "../../🌿️git/🟦️.ts";
import {tornVerdictV1,zeroFileV1} from "../⚓️durable/🟦️.ts";
import {blobPathV1,foldEventsV1,listOriginsV1,mergeClockV1,parseHlcV1,readEventSpansV1,readHeadV1,readNewestSnapshotV1,reclaimStagingV1,requireOriginIdV1,storePathsV1,streamMembersV1,type FleetEventV1,type FleetCursorV1,type FleetHeadV1,winsV1,writeSnapshotV1} from "../../📒️journal/🟦️.ts";
import {readAccessV1} from "../../🔐️access/🟦️.ts";
import {cursorAheadV1,estimateEventsBehindV1,listSnapshotsV1,planRetirementV1,pruneSnapshotsV1,reclaimBlobsV1,reclaimLitterV1,requireCompactionShapeV1,retireSegmentsV1,scanSnapshotV1,storeReportV1,type CompactionSettingsV1,type ReclaimResultV1,type SnapshotRefV1,withCompactionLockV1,writeCompactionRecordV1} from "../../🗜️compaction/🟦️.ts";
import {canaryLimitsV1,canaryReasonV1,createCanaryTrackerV1,decideCanaryV1,maximumWaitMsV1,readRefusalsV1,type CanaryLimitsV1,type CanaryPeerV1,type CanaryTrackerV1,type CanaryVerdictV1} from "../../🚦️canary/🟦️.ts";
import {compileIgnoreV1,hashFileV1,scanSharedV1,sharedV1} from "../../🚧️boundary/🟦️.ts";
import {NO_REFUSED_PATHS_V1,codeSnapshotDirectoryV1,existingCompanionsV1,importClosureV1,listStoreCodeV1,moduleSourcesV1,readBeatV1,readHealthV1,readRefusedPathsV1,type SealedCodeV1} from "../../🛡️resilience/🟦️.ts";
import {compactionHoldV1,requireCompactionReleasedV1} from "../../🗜️compaction/✋️hold/🟦️.ts";
import {createLagSnapshotV1} from "../../🗜️compaction/🧲️lag-snapshot/🟦️.ts";
import {readAttestationV1,readAttestationsV1,readPublishObservationV1,readRetirementsV1} from "../../🩺️attest/🟦️.ts";
import {CompactTableV1,ReplicaBookV1,localPathsV1} from "../📇️book/🟦️.ts";
import {packLocalV1} from "../🧷️packgate/🟦️.ts";
import {machineStateUnindexedV1} from "../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {fallbackCodeV1,PUBLISH_FLOOR_POLICY_V1,heldBatchReleasedV1,publishGateVerdictV1,type PublishObservationV1} from "../../🎣️tiers/🟦️.ts";
import {createHash} from "node:crypto";
import {createReadStream,type Stats} from "node:fs";
import {copyFile,mkdir,mkdtemp,opendir,readFile,readdir,rm,stat,statfs,symlink,unlink,writeFile} from "node:fs/promises";
import {tmpdir} from "node:os";
import {join,relative,resolve,sep} from "node:path";
import {judgeApplyV1,readApplySpaceV1} from "../🛑️apply-guard/🟦️.ts";
import {trashHashesV1} from "../🧯️delete-breaker/🗑️ledger/🟦️.ts";
import {Bits,ReplicaFoundV1,dequeueIdV1,heldFoldV1,markRebaselineAtV1,absolute,admit,applyQueue,closeReplicaV1,digest,enqueueId,filesKey,gone,guarded,indexes,linksWork,loadLocal,messageOf,noteOnce,openReplicaV1,paceEntries,pacer,packLocalOf,persist,pool,publishOnceV1,readIgnoreText,readLock,readMachine,requireReplicaShapeV1,runV1,segmentName,settle,skew,storeReachableV1,syncEnabledV1,tablesV1,type CompactResultV1,type Drift,type JoinResultV1,type Machine,type PublishResultV1,type ReplicaEventV1,type ReplicaOptionsV1,type ReplicaSinkV1,type ReplicaV1,type SnapshotResultV1,type Spans,type StatusReportV1,type StoreFoldV1,type VerifyReportV1} from "../🟦️.ts";

const segmentPattern=/^[0-9]{12}\.jsonl$/u,hexPattern=/^[0-9a-f]{64}$/u,driftLimit=1000,staleStagingMilliseconds=6*3_600_000,collectBatch=2048;
/** 🌱️ Seeds the store from the first machine: creates the store directories, keeps Spotlight out of the store (it lives on the seeding machine's disk, where every published blob and code snapshot would otherwise queue an import in `mds_stores`), and publishes the whole shared tree with batched events, reporting done/total. */
export async function seedV1(options:ReplicaOptionsV1,signal?:AbortSignal,sink:ReplicaSinkV1=()=>{}):Promise<PublishResultV1>{
 const store=storePathsV1(options.storeRoot);
 for(const directory of [store.root,store.origins,store.blobs,store.tmp,store.snapshots])await mkdir(directory,{recursive:true});
 machineStateUnindexedV1(options.storeRoot);
 const replica=await openReplicaV1(options,sink);
 try{return await publishOnceV1(replica,signal);}finally{await closeReplicaV1(replica);}
}

/** 🔓️ How a fold of the whole store treats the origins the publish gate holds: they are folded after every other origin, so the manifest already holds the heads their puts are judged against, and only the puts `release` lets through are applied (a held origin's base-less stale tree never wins a rebuild). */
export type HeldFoldV1=Readonly<{isHeld:(origin:string)=>Promise<boolean>;release:(origin:string,events:readonly FleetEventV1[],manifest:CompactTableV1)=>readonly FleetEventV1[]}>;

/** 🔓️ The held-origin rule of a fold that has no replica (status, verify, compact, bootstrap, consolidate): the gate verdict comes from the attestation of the origin, and a put is released when it is no stale tree against the head of its path as the batch left it (`heldBatchReleasedV1`, no ring), so consecutive edits of one file all count. */
export function storeHeldFoldV1(storeRoot:string):HeldFoldV1{
 return {
  isHeld:async origin=>!publishGateVerdictV1(await readPublishObservationV1(storeRoot,origin).catch(():PublishObservationV1=>({state:"unreadable"})),PUBLISH_FLOOR_POLICY_V1.minimumPublishCode,false,fallbackCodeV1()).admit,
  release:(_origin,events,manifest)=>{
   const released=heldBatchReleasedV1(path=>{const id=manifest.book.find(path);return id!==undefined&&manifest.live(id)&&manifest.operationAt(id)==="put"?manifest.shaAt(id):null;},events);
   return events.filter((_event,index)=>released[index]);
  },
 };
}

/** 🔁️ Folds again the events of one origin that the journal still retains below the cursor a snapshot covers (`to`), from its first retained segment: a snapshot built by an older rule (or by the bug of one) holds a head older than an event the journal still has, and every replica seeded from it writes that head to its disk without a journal event (g1-m14 17 Dec 2026, `gateway-tools` `Cargo.toml`). The newest hlc of a path wins, so an entry that is right stays and a stale one is replaced; the cursor is not moved. */
async function replayRetainedV1(storeRoot:string,origin:string,to:FleetCursorV1,manifest:CompactTableV1,held:HeldFoldV1|undefined,signal:AbortSignal|undefined):Promise<void>{
 const names=await readdir(join(storePathsV1(storeRoot).origins,origin,"segments")).catch(()=>[] as string[]),first=names.filter(name=>segmentPattern.test(name)).map(name=>Number(name.slice(0,12))).sort((left,right)=>left-right)[0];
 if(first===undefined||first>to.segment)return;
 let at:FleetCursorV1={segment:first,bytes:0};
 while(cursorAheadV1(to,at)){
  signal?.throwIfAborted();
  let read:Spans;
  try{read=await readEventSpansV1(storeRoot,origin,at,1);}catch(error){if(gone(error))return;throw error;}
  const inside=read.events.filter((_event,index)=>!cursorAheadV1(read.ends[index]!,to));
  foldEventsV1(manifest,held===undefined?inside:held.release(origin,inside,manifest));
  if(!cursorAheadV1(read.cursor,at))return;
  at=read.cursor;
 }
}

export async function foldInto(storeRoot:string,manifest:CompactTableV1,signal:AbortSignal|undefined,sink:ReplicaSinkV1,now:()=>number,held:HeldFoldV1,replay:boolean=false):Promise<Readonly<{cursors:Record<string,FleetCursorV1>;hlc:string}>>{
 const snapshot=await readNewestSnapshotV1(storeRoot,undefined,()=>{manifest.clear();return manifest;}),cursors:Record<string,FleetCursorV1>={...snapshot?.cursors},listed=await listOriginsV1(storeRoot),holds=new Set<string>();
 for(const origin of listed)if(await held.isHeld(origin))holds.add(origin);
 const origins=[...listed.filter(origin=>!holds.has(origin)),...listed.filter(origin=>holds.has(origin))];
 let hlc=snapshot?.hlc??"";
 for(const [index,origin] of origins.entries()){
  signal?.throwIfAborted();
  if(await readHeadV1(storeRoot,origin)===undefined)continue;
  let recovered=false;
  if(replay&&cursors[origin]!==undefined)await replayRetainedV1(storeRoot,origin,cursors[origin]!,manifest,holds.has(origin)?held:undefined,signal);
  for(;;){
   let read:Spans;
   try{read=await readEventSpansV1(storeRoot,origin,cursors[origin],1);}
   catch(error){
    if(!gone(error))throw error;
    const staged=new CompactTableV1(manifest.book,false),own=recovered?undefined:await readNewestSnapshotV1(storeRoot,undefined,()=>{staged.clear();return staged;}),boundary=own?.cursors[origin],at=cursors[origin];
    recovered=true;
    if(own!==undefined&&boundary!==undefined&&(at===undefined||at.segment<boundary.segment||at.segment===boundary.segment&&at.bytes<boundary.bytes)){
     for(const id of staged.ids()){
      const entry=staged.entryAt(id);
      if(winsV1(entry.hlc,manifest.live(id)?manifest.hlcAt(id):undefined))manifest.write(id,entry);
     }
     for(const [other,cursor] of Object.entries(own.cursors))if(cursorAheadV1(cursor,cursors[other]))cursors[other]=cursor;
     if(own.hlc>hlc)hlc=own.hlc;
     continue;
    }
    sink({version:1,event:"rejoin-required",origin});
    break;
   }
   const wall=now(),taken=admit(read,cursors[origin],wall),before=cursors[origin];
   if(taken.late!==undefined)sink({version:1,...skew(taken.late,origin,wall)});
   foldEventsV1(manifest,holds.has(origin)?held.release(origin,taken.events,manifest):taken.events);
   for(const event of taken.events)if(event.hlc>hlc)hlc=event.hlc;
   if(taken.cursor!==undefined)cursors[origin]=taken.cursor;
   const after=cursors[origin];
   if(taken.late!==undefined||after===undefined||before!==undefined&&before.segment===after.segment&&before.bytes===after.bytes)break;
  }
  sink({version:1,event:"progress",stage:"fold",done:index+1,total:origins.length});
 }
 return {cursors,hlc};
}

/** 🧮️ Folds the store to one manifest: the newest snapshot (streamed), then every event after its cursors, read one segment at a time; an origin is folded only up to its first event more than 60 s ahead of the wall clock (reported as `clock-skew`), and its cursor stays in front of that event, so snapshots and compaction never pass it. The manifest is a compact table that behaves like a `Map`. */
export async function foldStoreV1(storeRoot:string,held:HeldFoldV1,signal?:AbortSignal,sink:ReplicaSinkV1=()=>{},now:()=>number=Date.now,replay:boolean=false):Promise<StoreFoldV1>{
 const manifest=new CompactTableV1(new ReplicaBookV1(),false),{cursors,hlc}=await foldInto(storeRoot,manifest,signal,sink,now,held,replay);
 return {manifest,cursors,hlc};
}

/** ⏸️ How often and how long a join waits when a pass applied nothing while entries stay queued (a ref whose objects are not there yet, a file inside the racy window): the queue mostly drains before the join returns, and an entry that stays is left to the daemon. */
const joinIdleRounds=4,joinIdleMilliseconds=500;
const sleepFor=(milliseconds:number,signal?:AbortSignal):Promise<void>=>new Promise((done,fail)=>{if(signal?.aborted){fail(signal.reason);return;}const timer=setTimeout(()=>{signal?.removeEventListener("abort",stop);done();},milliseconds);const stop=():void=>{clearTimeout(timer);fail(signal!.reason);};signal?.addEventListener("abort",stop,{once:true});});

/** 🧳️ Joins a machine: folds the newest snapshot plus the journal, adopts the files that already match by hash, then materialises the rest while reporting done/total; a worktree whose shared files differ joins receive-only (`markRebaselineAtV1`): each differing file is kept under `lost/` and set back to the fleet's head, and nothing is published until the replica caught up, so neither the fleet nor the joining machine loses work; the marker is stamped after the newest differing file, so a pre-existing file with a modification time in the future never counts as an edit on top. A worktree is fresh while it has no replica state (`state.ckp`, `state.wal`), also when a carried `machine.json` is there already, or while its replica holds no file and no queue (a first join that stopped before it surveyed); a half-finished join resumes from the persisted queue. */
export async function joinV1(options:ReplicaOptionsV1,signal?:AbortSignal,sink:ReplicaSinkV1=()=>{}):Promise<JoinResultV1>{
 const settings=settle(options);
 if(!await storeReachableV1(settings.storeRoot))throw Error(`Replica store not found: ${storePathsV1(settings.storeRoot).root}`);
 const paths=localPathsV1(settings.worktree),fresh=!(await Promise.all([paths.checkpoint,paths.wal].map(file=>stat(file).then(()=>true,()=>false)))).some(Boolean);
 const replica=await openReplicaV1(options,sink);
 try{
  await normaliseGitConfigV1(settings.worktree,undefined,signal);
  let adopted=0,differing=0;
  if(fresh||replica.files.size===0&&replica.queue.size===0){
   const folded=await foldInto(settings.storeRoot,replica.manifest,signal,sink,settings.now,heldFoldV1(replica)),{manifest,files,book}=replica;
   Object.assign(replica.cursors,folded.cursors);
   if(folded.hlc!==""){try{replica.clock=mergeClockV1(replica.clock,folded.hlc,settings.now());}catch{}}
   const rules=manifest.get(".gitignore");
   if(rules?.operation==="put"){
    const text=await readFile(blobPathV1(settings.storeRoot,rules.sha256!),"utf8");
    replica.ignore=guarded(compileIgnoreV1(text),packLocalOf(replica));replica.ignoreHash=digest(text);
   }
   const seenMs=settings.now(),found=new ReplicaFoundV1(book),conflicts:string[]=[],present=new Bits(),adoptions=new CompactTableV1(book,true);
   let newest=0;
   await scanSharedV1(settings.worktree,replica.ignore,signal,entry=>{found.push(entry);});
   const pace=pacer(paceEntries);
   await pool(indexes(found.length),settings.concurrency,async index=>{
    pace();
    const entry=found.at(index),id=book.find(entry.path);
    if(id!==undefined)present.mark(id);
    const operation=id===undefined?undefined:manifest.operationAt(id);
    let match=false;
    if(operation==="link")match=entry.kind==="link"&&entry.target===manifest.targets.get(id!);
    else if(operation==="put"&&entry.kind==="file"&&entry.bytes===manifest.bytes[id!])match=manifest.shaIs(id!,(await hashFileV1(absolute(settings.worktree,entry.path))).sha256);
    if(match)adoptions.write(id!,{...manifest.entryAt(id!),mtimeMs:entry.mtimeMs,seenMs});
    else{conflicts.push(entry.path);newest=Math.max(newest,entry.mtimeMs);}
   },signal);
   differing=conflicts.length;
   if(differing>0)markRebaselineAtV1(settings.worktree,Math.max(settings.now(),Math.floor(newest)+1),{by:"join",reason:"differing"});
   for(const id of adoptions.ids()){
    files.copyRow(adoptions,id);dequeueIdV1(replica,id);replica.folds.add(id);replica.changed.add(filesKey(id));adopted++;
   }
   for(const id of manifest.ids()){
    if(files.live(id))continue;
    if(manifest.operationAt(id)==="delete"&&!present.has(id)){
     files.write(id,{...manifest.entryAt(id),mtimeMs:0,unverified:true as const});replica.changed.add(filesKey(id));
    }else enqueueId(replica,id);
   }
   replica.dirty=true;
   await persist(replica,true);
  }
  const total=replica.files.size+replica.queue.size;
  for(let idle=0;;){const applied=await applyQueue(replica,signal,"join");if(replica.queue.size===0)break;if(applied.applied+applied.dropped>0){idle=0;continue;}if(++idle>joinIdleRounds)break;await sleepFor(joinIdleMilliseconds,signal);}
  await persist(replica,true);
  return {files:total,adopted,queued:replica.queue.size,differing};
 }finally{await closeReplicaV1(replica);}
}

/** 📸️ Writes a snapshot of the folded store as `snapshots/<originId>/<hlc>.json`; the hlc is the greatest folded hlc, so an unchanged store yields the same file. */
export async function snapshotV1(storeRoot:string,originId:string,signal?:AbortSignal,sink:ReplicaSinkV1=()=>{}):Promise<SnapshotResultV1|undefined>{
 requireOriginIdV1(originId);
 let incomplete=false;
 const folded=await foldStoreV1(storeRoot,storeHeldFoldV1(storeRoot),signal,event=>{if(event.event==="rejoin-required")incomplete=true;sink(event);},Date.now,true);
 if(incomplete){sink({version:1,event:"refused",stage:"snapshot",reason:"rejoin-required"});return undefined;}
 if(folded.hlc===""||folded.manifest.size===0)return undefined;
 const existing=join(storePathsV1(storeRoot).snapshots,originId,`${folded.hlc}.json`);
 if(await stat(existing).then(()=>true,()=>false))return {file:existing,hlc:folded.hlc,entries:folded.manifest.size,created:false};
 const file=await writeSnapshotV1(storeRoot,originId,folded.hlc,folded.manifest,folded.cursors);
 sink({version:1,event:"snapshot",path:file,hlc:folded.hlc,count:folded.manifest.size});
 return {file,hlc:folded.hlc,entries:folded.manifest.size,created:true};
}

async function snapshotCursors(file:string):Promise<Record<string,FleetCursorV1>>{
 let cursors:Record<string,FleetCursorV1>={};
 await streamMembersV1(file,new Set(["manifest"]),(outer,_inner,text)=>{if(outer==="cursors")cursors=JSON.parse(text) as Record<string,FleetCursorV1>;});
 return cursors;
}

async function referencesSinceV1(storeRoot:string,cursors:Record<string,FleetCursorV1>,into:Set<string>):Promise<boolean>{
 for(const origin of await listOriginsV1(storeRoot)){
  for(;;){
   const before=cursors[origin]??{segment:0,bytes:0};
   let read:Spans;
   try{read=await readEventSpansV1(storeRoot,origin,before,1);}catch(error){if(gone(error))return false;throw error;}
   for(const event of read.events){if(event.operation==="put")into.add(event.sha256!);else if(event.operation==="delete"&&typeof event.base==="string")into.add(event.base);}
   cursors[origin]=read.cursor;
   if(read.cursor.segment===before.segment&&read.cursor.bytes===before.bytes)break;
  }
 }
 return true;
}

/** 🗜️ Compacts the own part of a store: writes a snapshot, then deletes this origin's sealed segments below the snapshot cursor and older own snapshots, and with `collectBlobs` (group servers only, default off, because a worker's view of the other origins may lag) also the blobs unreferenced by the folded manifest, all only when older than `retentionDays`; another origin's directory is never touched. Blobs are collected as a stream: each blob directory is listed entry by entry and at most 2,048 doomed blobs per worker wait for deletion, so memory follows the live tree and not the garbage; before every deletion batch the events published since the fold are added to the references, and a segment that vanished meanwhile stops the collection. `progress` (stage `compact`, directories done of 256, `count` blobs and `bytes` removed so far) is reported per directory and the signal cancels between files. Every compaction also removes staging files in `<store>/v1/tmp` older than 6 hours (leftovers of a `kill -9`, also those of the relay and of other origins). */
export async function compactV1(storeRoot:string,originId:string,retentionDays:number,signal?:AbortSignal,sink:ReplicaSinkV1=()=>{},now:()=>number=Date.now,options:Readonly<{collectBlobs?:boolean;worktree?:string}>={}):Promise<CompactResultV1>{
 requireOriginIdV1(originId);requireCompactionReleasedV1(options.worktree);
 let incomplete=false;
 const track:ReplicaSinkV1=event=>{if(event.event==="rejoin-required")incomplete=true;sink(event);};
 const snapshot=await snapshotV1(storeRoot,originId,signal,track),limit=now()-retentionDays*86_400_000,store=storePathsV1(storeRoot);
 let segments=0,blobs=0,snapshots=0,bytes=0;
 const remove=async (file:string,info:Stats):Promise<boolean>=>{
  if(info.mtimeMs>limit)return false;
  try{await unlink(file);bytes+=info.size;return true;}catch(error){if(gone(error))return false;throw error;}
 };
 const staging=await reclaimStagingV1(storeRoot,{olderThanMilliseconds:staleStagingMilliseconds,now:now()});
 bytes+=staging.bytes;
 if(snapshot===undefined)return {snapshot,segments,blobs,snapshots,staging:staging.files,bytes};
 const folded=await foldStoreV1(storeRoot,storeHeldFoldV1(storeRoot),signal,track),own=(await snapshotCursors(snapshot.file))[originId],directory=join(store.origins,originId,"segments");
 if(own!==undefined&&!incomplete){
  for(const name of await readdir(directory).catch(()=>[] as string[])){
   if(!segmentPattern.test(name)||Number(name.slice(0,12))>=own.segment)continue;
   const file=join(directory,name);
   if(await remove(file,await stat(file)))segments++;
  }
 }
 const owned=join(store.snapshots,originId),names=(await readdir(owned).catch(()=>[] as string[])).filter(name=>name.endsWith(".json")).sort();
 for(const name of names.slice(0,-2)){const file=join(owned,name);if(await remove(file,await stat(file)))snapshots++;}
 if(options.collectBlobs===true){
  const referenced=new Set<string>(),seen={...folded.cursors};
  for(const entry of folded.manifest.values())if(entry.operation==="put")referenced.add(entry.sha256!);
  await trashHashesV1(storeRoot,now(),sha=>{referenced.add(sha);});
  const prefixes=(await readdir(store.blobs).catch(()=>[] as string[])).filter(name=>/^[0-9a-f]{2}$/u.test(name));
  let done=0,syncing:Promise<void>=Promise.resolve();
  const refresh=():Promise<void>=>syncing=syncing.then(async()=>{if(!await referencesSinceV1(storeRoot,seen,referenced))incomplete=true;});
  const collect=async (doomed:[string,Stats][]):Promise<void>=>{
   await refresh();
   for(const [file] of doomed.splice(0)){
    signal?.throwIfAborted();
    if(incomplete)return;
    const fresh=await stat(file).catch(()=>undefined);
    if(fresh!==undefined&&!referenced.has(file.slice(file.length-64))&&await remove(file,fresh))blobs++;
   }
  };
  await pool(prefixes,8,async prefix=>{
   const folder=join(store.blobs,prefix),doomed:[string,Stats][]=[];
   for await(const item of await opendir(folder)){
    signal?.throwIfAborted();
    if(!hexPattern.test(item.name)||referenced.has(item.name))continue;
    const file=join(folder,item.name),info=await stat(file).catch(()=>undefined);
    if(info!==undefined&&info.mtimeMs<=limit)doomed.push([file,info]);
    if(doomed.length>=collectBatch)await collect(doomed);
   }
   await collect(doomed);
   sink({version:1,event:"progress",stage:"compact",done:++done,total:prefixes.length,count:blobs,bytes});
  },signal);
 }
 sink({version:1,event:"compacted",count:segments+blobs+snapshots+staging.files,bytes});
 return {snapshot,segments,blobs,snapshots,staging:staging.files,bytes};
}

/** 🥁️ What a fleet compaction did, or in `plan` mode would do: the snapshot it rests on, the journal segments and blobs removed (or removable), the blobs left because they are younger than the safety age, the old snapshots removed, and why it did nothing (`locked` by another machine, `refused` because the fold needs a rejoin, `empty` store, `nosnapshot` in plan mode when no snapshot exists yet, `aborted` blob reclaim). */
export type FleetCompactResultV1=Readonly<{mode:"plan"|"apply";snapshot:string|null;entries:number;segments:number;segmentBytes:number;blobs:number;blobBytes:number;pending:number;pendingBytes:number;snapshots:number;ignored:Readonly<Record<string,string>>;skipped:"locked"|"refused"|"empty"|"nosnapshot"|"aborted"|null}>;

/** 🎴️ Compacts the whole store so that the cost of joining, catching up and rebuilding follows the live paths and not the history: writes a snapshot of the fold (one machine; two writing at once is safe, each snapshot is a complete fold written by tmp, fsync and rename), checks the snapshot by reading it whole, removes the journal segments of every origin that the snapshot covers, that every fresh origin with synchronisation on has attested to have passed and that are older than `safetyHours` (origins silent for `staleHours`, off or retired do not hold it back and resume from the snapshot when they return), reclaims blobs that neither the snapshot nor a later event names and that are older than `safetyHours` (see `reclaimBlobsV1`), removes snapshots beyond the newest two and writes `compaction.json`. In `plan` mode nothing is written: it measures against the newest existing snapshot. `apply` holds the store-wide compaction lock; a held lock gives `locked`. Cancellable, with `progress` events of the stages `retire` and `reclaim`. */
export async function fleetCompactV1(storeRoot:string,originId:string,settings:CompactionSettingsV1,mode:"plan"|"apply",signal?:AbortSignal,sink:ReplicaSinkV1=()=>{},now:()=>number=Date.now,options:Readonly<{blobs?:boolean;worktree?:string}>={}):Promise<FleetCompactResultV1>{
 requireOriginIdV1(originId);if(mode==="apply")requireCompactionReleasedV1(options.worktree);
 const safety=settings.safetyHours*3_600_000,stale=settings.staleHours*3_600_000,blank:FleetCompactResultV1={mode,snapshot:null,entries:0,segments:0,segmentBytes:0,blobs:0,blobBytes:0,pending:0,pendingBytes:0,snapshots:0,ignored:{},skipped:null};
 const work=async():Promise<FleetCompactResultV1>=>{
  let ref:SnapshotRefV1|undefined;
  if(mode==="apply"){
   let incomplete=false;
   const made=await snapshotV1(storeRoot,originId,signal,event=>{if(event.event==="rejoin-required")incomplete=true;sink(event);});
   if(made===undefined||incomplete)return {...blank,skipped:incomplete?"refused":"empty"};
   ref=(await listSnapshotsV1(storeRoot)).find(item=>item.file===made.file);
  }else ref=(await listSnapshotsV1(storeRoot))[0];
  if(ref===undefined)return {...blank,skipped:"nosnapshot"};
  const referenced=new Set<string>(),entries=await scanSnapshotV1(ref.file,ref.hlc,options.blobs===false?undefined:sha=>{referenced.add(sha);});
  const plan=await planRetirementV1(storeRoot,ref,{now:now(),safetyMilliseconds:safety,staleMilliseconds:stale,behindEvents:settings.catchUpEvents,signal});
  let segments=plan.segments,segmentBytes=plan.bytes,reclaimed:ReclaimResultV1={scanned:0,blobs:0,bytes:0,pending:0,pendingBytes:0,restored:0,aborted:false},snapshots=0;
  if(mode==="apply"){const removed=await retireSegmentsV1(storeRoot,plan,{signal,progress:(done,total)=>sink({version:1,event:"progress",stage:"retire",done,total})});segments=removed.segments;segmentBytes=removed.bytes;}
  if(options.blobs!==false)reclaimed=await reclaimBlobsV1(storeRoot,ref,{now:now(),safetyMilliseconds:safety,staleMilliseconds:stale,apply:mode==="apply",signal,referenced,progress:(done,total,blobs,bytes)=>sink({version:1,event:"progress",stage:"reclaim",done,total,count:blobs,bytes})});
  if(mode==="apply"){
   snapshots=(await pruneSnapshotsV1(storeRoot,{keep:2,now:now(),safetyMilliseconds:safety,signal})).files;
   await reclaimStagingV1(storeRoot,{olderThanMilliseconds:staleStagingMilliseconds,now:now()});
   const litter=await reclaimLitterV1(storeRoot,{olderThanMilliseconds:safety,now:now(),signal});
   if(litter.files>0)sink({version:1,event:"progress",stage:"litter",count:litter.files,bytes:litter.bytes});
   await writeCompactionRecordV1(storeRoot,{version:1,wallMs:now(),originId,snapshot:{hlc:ref.hlc,origin:ref.origin,entries},segments:{removed:segments,bytes:segmentBytes},blobs:{removed:reclaimed.blobs,bytes:reclaimed.bytes,pending:reclaimed.pending,pendingBytes:reclaimed.pendingBytes},snapshots});
   sink({version:1,event:"compacted",count:segments+reclaimed.blobs+snapshots,bytes:segmentBytes+reclaimed.bytes});
  }
  return {mode,snapshot:ref.file,entries,segments,segmentBytes,blobs:reclaimed.blobs,blobBytes:reclaimed.bytes,pending:reclaimed.pending,pendingBytes:reclaimed.pendingBytes,snapshots,ignored:plan.ignored,skipped:reclaimed.aborted?"aborted":null};
 };
 if(mode==="plan")return work();
 const held=await withCompactionLockV1(storeRoot,originId,work,now);
 return held===undefined?{...blank,skipped:"locked"}:held.value;
}

const compacting=new WeakSet<ReplicaV1>(),compactedAt=new WeakMap<ReplicaV1,number>(),autoCompactMilliseconds=600_000;

/** 🃏️ The automatic compaction of the group server (origin `<group>-server`), off unless `replica.compaction.automatic` is set: at most every ten minutes it compares the newest snapshot with the heads and runs `fleetCompactV1` in `apply` mode when there is none, when it is `snapshotEvents` events behind, or when it is behind at all and `safetyHours` old (so that segments and blobs that have come of age are removed once a day). Returns the running promise, or `undefined` when nothing was started; never throws. */
export function autoCompactV1(replica:ReplicaV1,signal?:AbortSignal):Promise<void>|undefined{
 const {settings}=replica,{compaction}=settings,now=settings.now();
 if(!compaction.automatic||settings.originId!==`${settings.groupId}-server`||compacting.has(replica)||now-(compactedAt.get(replica)??-Infinity)<autoCompactMilliseconds||compactionHoldV1(settings.worktree)!==undefined)return undefined;
 compactedAt.set(replica,now);compacting.add(replica);
 return (async()=>{
  const heads=new Map<string,FleetHeadV1|undefined>();
  for(const origin of await listOriginsV1(settings.storeRoot))heads.set(origin,await readHeadV1(settings.storeRoot,origin));
  const newest=(await listSnapshotsV1(settings.storeRoot))[0],behind=estimateEventsBehindV1(newest?.cursors??{},heads);
  if(newest===undefined||behind>=compaction.snapshotEvents||behind>0&&now-newest.mtimeMs>=compaction.safetyHours*3_600_000)await fleetCompactV1(settings.storeRoot,settings.originId,compaction,"apply",signal,event=>replica.say(event as Omit<ReplicaEventV1,"version">),settings.now,{worktree:settings.worktree});
 })().catch(error=>{if(signal?.aborted!==true)noteOnce(replica,`compaction:${messageOf(error)}`,{event:"error",stage:"compaction",message:messageOf(error)});}).finally(()=>{compacting.delete(replica);});
}

const lagRunners=new WeakMap<ReplicaV1,ReturnType<typeof createLagSnapshotV1>>();

/** 🧲️ The snapshot on lag of a replica (on with `replica.compaction.automatic`): a healthy replica watches the attested distance of the other machines to the heads and, when a joiner lags hopelessly (`🧲️lag-snapshot` schema: more than `lagEvents` events or more than `catchUpMinutes` at its own pace) and no snapshot of the store saves it enough, takes part in the election of the one peer that writes a fresh snapshot (exclusive claim in the store, progress through the replica events, cancelled with the signal); the joiner adopts it by itself (`jumpIfFar`). The runner judges at most once per `tickMilliseconds`; a failure to read the store only means no look this time. Returns the running look, or `undefined` when the setting is off.
 * @see ../../🗜️compaction/🧲️lag-snapshot/🟦️.ts the rules and the protocol */
export function autoLagSnapshotV1(replica:ReplicaV1,signal?:AbortSignal):Promise<unknown>|undefined{
 const {settings}=replica,{compaction,storeRoot,originId}=settings;
 if(!compaction.automatic)return undefined;
 const headsNow=async():Promise<ReadonlyMap<string,FleetHeadV1|undefined>>=>{const heads=new Map<string,FleetHeadV1|undefined>();for(const origin of await listOriginsV1(storeRoot))heads.set(origin,await readHeadV1(storeRoot,origin));return heads;};
 let runner=lagRunners.get(replica);
 if(runner===undefined){
  runner=createLagSnapshotV1({storeRoot,originId,now:settings.now,...signal===undefined?{}:{signal},heads:headsNow,
   attestations:async()=>Object.fromEntries(Object.entries(await readAttestationsV1(storeRoot,signal)).map(([origin,row])=>[origin,{wallMs:row.wallMs,cursors:row.cursors,queue:{incoming:row.queue.incoming}}])),
   newest:async()=>(await listSnapshotsV1(storeRoot))[0],
   own:async()=>({sync:true,behindEvents:estimateEventsBehindV1(replica.cursors,await headsNow(),originId),freeBytes:await statfs(storeRoot).then(info=>Number(info.bavail)*Number(info.bsize),()=>null)}),
   publish:async(sig,progress)=>{
    const made=await snapshotV1(storeRoot,originId,sig,event=>{if(event.event==="progress"&&typeof event.done==="number"&&typeof event.total==="number")progress(event.done,event.total);replica.say(event as Omit<ReplicaEventV1,"version">);});
    return made===undefined?undefined:{file:made.file,entries:made.entries};
   },
   say:line=>replica.say({event:"progress",stage:"lag-snapshot",message:line}),
   report:request=>noteOnce(replica,`lag-snapshot:${request.failures}`,{event:"error",stage:"lag-snapshot",message:`${request.failures} snapshots failed in a row: ${request.cause}`})});
  lagRunners.set(replica,runner);
 }
 return runner.tick().catch(()=>undefined);
}

/** 🧮️ Counts drift rows by kind and path prefix (`.git/<directory>` below `.git/`, else the first path segment), sorted by kind then prefix. */
export function driftSummaryV1(rows:readonly Drift[]):readonly Readonly<{kind:string;prefix:string;count:number}>[]{
 const counts=new Map<string,number>();
 for(const row of rows){
  const parts=row.path.split("/"),prefix=parts[0]===".git"&&parts.length>2?`.git/${parts[1]}`:parts[0]!;
  const key=`${row.kind}\u0000${prefix}`;
  counts.set(key,(counts.get(key)??0)+1);
 }
 return [...counts].map(([key,count])=>{const [kind,prefix]=key.split("\u0000");return {kind:kind!,prefix:prefix!,count};}).sort((left,right)=>left.kind===right.kind?(left.prefix<right.prefix?-1:left.prefix>right.prefix?1:0):left.kind<right.kind?-1:1);
}

const looseObjectV1=/^\.git\/objects\/[0-9a-f]{2}\/[0-9a-f]{38}$/;

/** 📦️ The ids among `ids` that the local git object database holds (a loose object that a local consolidation packed away is still held, so its missing loose file is no drift); one `git cat-file --batch-check`, empty when git cannot answer. */
async function packedObjectsV1(worktree:string,ids:readonly string[]):Promise<ReadonlySet<string>>{
 const {spawn}=await import("node:child_process");
 return await new Promise(resolve=>{
  const held=new Set<string>();let buffer="";
  const child=spawn("git",["-C",worktree,"cat-file","--batch-check"],{stdio:["pipe","pipe","ignore"]});
  child.on("error",()=>resolve(new Set()));
  child.stdout.on("data",chunk=>{buffer+=String(chunk);});
  child.on("close",()=>{for(const line of buffer.split("\n")){const [id,kind]=line.split(" ");if(id!==undefined&&kind!==undefined&&kind!=="missing")held.add(id);}resolve(held);});
  child.stdin.on("error",()=>{});
  child.stdin.end(ids.join("\n")+"\n");
 });
}

/** 🔍️ Rehashes the local shared tree and compares it with the persisted state and with the folded store; the drift list is empty exactly when all three agree on every shared path. A path the pack gate keeps on its machine (see `packLocalV1`) is not shared, as for the running replica, even when the store still holds an entry of it. Every entry is compared as soon as it is hashed, so the tree is never held as hashes. */
export async function verifyV1(options:ReplicaOptionsV1,signal?:AbortSignal,sink:ReplicaSinkV1=()=>{}):Promise<VerifyReportV1>{
 const settings=settle(options),paths=localPathsV1(settings.worktree),tables=tablesV1(),{book,files,manifest,queue}=tables;
 let packs:boolean|undefined;
 const fleetPacks=():boolean=>{if(packs===undefined){packs=false;for(const id of manifest.ids())if(manifest.operationAt(id)==="put"){const name=book.name(id);if(name.startsWith(".git/objects/pack/")&&name.endsWith(".pack")){packs=true;break;}}}return packs;};
 const ignore=guarded(compileIgnoreV1(await readIgnoreText(paths)),path=>packLocalV1(path,pack=>manifest.get(pack)?.operation==="put",fleetPacks,settings.worktree));
 await loadLocal(paths,tables);
 await foldInto(settings.storeRoot,manifest,signal,sink,settings.now,storeHeldFoldV1(settings.storeRoot));
 const found=new ReplicaFoundV1(book),seen=new Bits(),drifted=new Bits(),drift:Drift[]=[],links=settings.symlinks??await linksWork(paths.tmp);
 const {refused}=await scanSharedV1(settings.worktree,ignore,signal,entry=>{found.push(entry);});
 const loose:Drift[]=[];
 let total=0;
 for(let index=0;index<found.length;index++)if((found.flags[index]!&1)===0)total++;
 let hashed=0;
 const pace=pacer(paceEntries);
 await pool(indexes(found.length),settings.concurrency,async index=>{
  pace();
  const entry=found.at(index),path=entry.path;
  let sha:string|undefined,bytes=0;
  if(entry.kind==="file"){
   try{({sha256:sha,bytes}=await hashFileV1(absolute(settings.worktree,path)));}catch(error){if(!gone(error))throw error;}
   if(++hashed%500===0)sink({version:1,event:"progress",stage:"verify",done:hashed,total});
  }
  const id=book.find(path),operation=id===undefined?undefined:manifest.operationAt(id);
  if(id!==undefined)seen.mark(id);
  let bad=true;
  if(operation===undefined||operation==="delete")drift.push({path,kind:"extra-local",expected:"absent"});
  else if(operation==="link"){
   if(entry.kind!=="link"||entry.target!==manifest.targets.get(id!))drift.push({path,kind:"target",expected:manifest.targets.get(id!),actual:entry.target??"file"});else bad=false;
  }else if(entry.kind!=="file"||sha===undefined||!manifest.shaIs(id!,sha)){
   const torn=sha!==undefined&&tornVerdictV1({operation:"put",bytes:manifest.bytes[id!],sha256:manifest.shaAt(id!)},{bytes,sha256:sha,zero:await zeroFileV1(absolute(settings.worktree,path)).catch(()=>false)})==="restore";
   const row:Drift={path,kind:torn?"torn":"content",expected:manifest.shaAt(id!),actual:sha??"link"};
   if(looseObjectV1.test(path))loose.push(row);else drift.push(row);
  }
  else bad=false;
  if(bad){if(id!==undefined)drifted.mark(id);return;}
  if(!files.live(id!)||queue.hasId(id!)||files.operationAt(id!)==="delete")return;
  if(!files.sameHlcAs(manifest,id!))drift.push({path,kind:"state",expected:manifest.hlcAt(id!),actual:files.hlcAt(id!)});
  else if(files.operationAt(id!)==="put"&&(sha===undefined||!files.shaIs(id!,sha)))drift.push({path,kind:"state",expected:files.shaAt(id!),actual:sha});
 },signal);
 sink({version:1,event:"progress",stage:"verify",done:total,total});
 for(const id of manifest.ids()){
  const path=book.name(id),operation=manifest.operationAt(id);
  if(seen.has(id)||operation==="delete"||!sharedV1(path,false,ignore))continue;
  if(files.live(id)&&files.operationAt(id)==="delete"&&files.sameHlcAs(manifest,id))continue;
  if(operation==="link"&&!links)continue;
  const row:Drift={path,kind:"missing-local",expected:operation==="put"?manifest.shaAt(id):manifest.targets.get(id)};
  if(operation==="put"&&looseObjectV1.test(path))loose.push(row);else drift.push(row);
  drifted.mark(id);
 }
 let pruned=0;
 if(loose.length>0){
  const name=(row:Drift):string=>row.path.slice(".git/objects/".length).replace("/",""),held=await packedObjectsV1(settings.worktree,loose.map(name));
  for(const row of loose){if(held.has(name(row)))continue;if(row.kind==="missing-local")pruned++;else drift.push(row);}
 }
 for(const id of files.ids()){
  if(seen.has(id)||drifted.has(id)||queue.hasId(id)||files.operationAt(id)==="delete"||indexRealmV1(book.name(id))||ignore.local?.(book.name(id))===true||(files.operationAt(id)==="link"&&!links))continue;
  drift.push({path:book.name(id),kind:"state",expected:manifest.live(id)&&files.sameHlcAs(manifest,id)?undefined:manifest.live(id)?manifest.hlcAt(id):undefined,actual:files.hlcAt(id)});
 }
 const stage=await verifyIndexV1({worktree:settings.worktree,server:false,archivist:`${settings.groupId}-server`,now:settings.now,base:()=>manifest.get(INDEX_BASE_V1),each:visit=>{for(const id of manifest.ids()){const path=book.name(id);if(path.startsWith(INDEX_PREFIX_V1))visit(path,manifest.entryAt(id));}},held:()=>{},pending:()=>new Map(),emit:async()=>undefined,settle:()=>{},enqueue:()=>{},say:()=>{}},signal);
 if(!stage.ok)drift.push({path:".git/index",kind:"content",expected:stage.expected??undefined,actual:stage.actual??undefined});
 const git=(path:string):number=>path.startsWith(".git/")?1:0;
 drift.sort((left,right)=>git(left.path)-git(right.path)||(left.path<right.path?-1:left.path>right.path?1:0));
 return {version:1,ok:drift.length===0,checked:found.length,total:drift.length,truncated:drift.length>driftLimit,drift:drift.slice(0,driftLimit),summary:[...driftSummaryV1(drift),...pruned>0?[{kind:"pruned-loose",prefix:".git/objects",count:pruned}]:[]],refusedTotal:refused.length,refused:refused.slice(0,driftLimit)};
}

async function countLines(file:string,start:number,end:number):Promise<number>{
 let count=0;
 for await(const chunk of createReadStream(file,{start,end:end-1}))for(const byte of chunk as Buffer)if(byte===10)count++;
 return count;
}

async function lagOf(storeRoot:string,origin:string,cursor:FleetCursorV1|undefined,head:FleetHeadV1):Promise<Readonly<{events:number;bytes:number;rejoin:boolean}>>{
 const from=cursor??{segment:0,bytes:0},directory=join(storePathsV1(storeRoot).origins,origin,"segments");
 let events=0,bytes=0;
 if(from.segment>head.segment||from.segment===head.segment&&from.bytes>=head.bytes)return {events,bytes,rejoin:false};
 try{
  for(let segment=from.segment;segment<=head.segment;segment++){
   const file=join(directory,segmentName(segment)),start=segment===from.segment?from.bytes:0,end=segment===head.segment?head.bytes:(await stat(file)).size;
   if(end<=start)continue;
   bytes+=end-start;events+=await countLines(file,start,end);
  }
 }catch(error){if(gone(error))return {events,bytes,rejoin:true};throw error;}
 return {events,bytes,rejoin:false};
}

async function countFiles(directory:string):Promise<number>{
 let count=0;
 for(const item of await readdir(directory,{withFileTypes:true}).catch(()=>[])){
  if(item.isDirectory())count+=await countFiles(join(directory,item.name));else count++;
 }
 return count;
}

/** 🩺 Reports per origin how far behind this machine is (events and bytes after its cursor, age of the last hlc), the queue sizes (`deep` also counts local changes not yet published), whether synchronization is on, and the number of preserved overwritten files. */
export async function statusV1(options:ReplicaOptionsV1,deep:boolean=false,signal?:AbortSignal):Promise<StatusReportV1>{
 const settings=settle(options),paths=localPathsV1(settings.worktree),tables=tablesV1(),local=await loadLocal(paths,tables),reachable=await storeReachableV1(settings.storeRoot),held=await readLock(paths.lock),sync=await syncEnabledV1(settings.worktree),beat=await readHealthV1(settings.worktree),pulse=await readBeatV1(settings.worktree,settings.now());
 const origins:StatusReportV1["origins"][number][]=[];
 const retirements=reachable?await readRetirementsV1(settings.storeRoot,signal):{},own=retirements[settings.originId];
 if(reachable){
  for(const origin of await listOriginsV1(settings.storeRoot)){
   signal?.throwIfAborted();
   const head=await readHeadV1(settings.storeRoot,origin);
   if(head===undefined)continue;
   const lag=origin===settings.originId||retirements[origin]?.retired===true?{events:0,bytes:0,rejoin:false}:await lagOf(settings.storeRoot,origin,local.cursors[origin],head);
   origins.push({origin,behindEvents:lag.events,behindBytes:lag.bytes,lastHlc:head.hlc,ageSeconds:Math.max(0,Math.floor((settings.now()-parseHlcV1(head.hlc).ms)/1000)),rejoinRequired:lag.rejoin,retired:retirements[origin]?.retired===true});
  }
 }
 let outgoing:number|null=null,refusedCount:readonly unknown[]|undefined;
 if(deep){
  const {book,files}=tables,seen=new Bits();
  outgoing=0;
  ({refused:refusedCount}=await scanSharedV1(settings.worktree,guarded(compileIgnoreV1(await readIgnoreText(paths))),signal,entry=>{
   const id=book.find(entry.path);
   if(id!==undefined)seen.mark(id);
   const operation=id===undefined?undefined:files.operationAt(id);
   if(entry.kind==="link"?operation!=="link"||files.targets.get(id!)!==entry.target:operation!=="put"||files.bytes[id!]!==entry.bytes||files.mtime[id!]!==entry.mtimeMs)outgoing!++;
  }));
  for(const id of files.ids())if(files.operationAt(id)!=="delete"&&!seen.has(id)&&!indexRealmV1(book.name(id)))outgoing++;
 }
 const stage=await gitStateV1(settings.worktree,undefined,settings.originId===`${settings.groupId}-server`?undefined:observeTreeV1),health=await stageHealthV1(settings.worktree),git:StatusReportV1["git"]=await resolveGitV1()===null?{shared:false,reason:"no-git",indexTree:null}:!stage.present?{shared:false,reason:"no-repository",indexTree:null}:!tables.files.has(INDEX_BASE_V1)?{shared:false,reason:"waiting-for-base",indexTree:stage.indexTree}:health.reason!==null?{shared:false,reason:health.reason,indexTree:stage.indexTree,...health.waitingFor===undefined?{}:{waitingFor:health.waitingFor}}:{shared:true,reason:"shared",indexTree:stage.indexTree};
 const access=reachable?await readAccessV1(settings.storeRoot,settings.originId):undefined;
 const space=await (settings.space??readApplySpaceV1)(settings.worktree).catch(()=>undefined),verdict=space===undefined?undefined:judgeApplyV1(space),disk:StatusReportV1["disk"]=verdict===undefined||verdict.reserve===0?null:{freeBytes:Math.max(0,Math.floor(verdict.free)),reserveBytes:verdict.reserve,short:verdict.short};
 const report:StatusReportV1={...access===undefined?{}:{access},version:1,originId:settings.originId,groupId:settings.groupId,storeRoot:settings.storeRoot,reachable,daemon:{running:held!==undefined&&!held.stale||pulse!==undefined,pid:held!==undefined&&!held.stale&&held.pid>0?held.pid:pulse?.pid??null,...pulse!==undefined&&pulse.lagMs>=5000?{busySeconds:Math.floor(pulse.lagMs/1000)}:{},...pulse?.memory===undefined?{}:{memory:pulse.memory}},...pulse===undefined?{}:{code:{source:pulse.source,phase:pulse.phase}},sync,files:tables.files.size-tables.files.count("delete"),queue:{incoming:tables.queue.size,outgoing},disk,lost:await countFiles(paths.lost),refused:refusedCount?.length??null,refusedPaths:await readRefusedPathsV1(settings.worktree)??NO_REFUSED_PATHS_V1,git,origins,latency:reachable?(await readAttestationV1(settings.storeRoot,settings.originId))?.latency??null:null,retired:own?.retired===true?{by:own.by,reason:own.reason,wallMs:own.wallMs}:null,health:beat===undefined||!(held!==undefined&&!held.stale||pulse!==undefined)?null:{wallMs:beat.wallMs,store:beat.store,storeSinceMs:beat.storeSinceMs,code:beat.code,pending:beat.pending,failures:beat.failures,trust:beat.trust,...beat.sidecars===undefined?{}:{sidecars:beat.sidecars},...beat.findings===undefined?{}:{findings:beat.findings}},store:reachable?await storeReportV1(settings.storeRoot,settings.compaction,settings.now(),signal,deep).catch(()=>null):null,...await readBootstrapRecord(settings.worktree)};
 if(report.store!==null)requireCompactionShapeV1("Store",report.store,"Closed compaction store report required");
 requireReplicaShapeV1("Status",report,"Closed replica status required");
 return report;
}

/** 🥾️ The record of the bootstrap archive that `.cache/f/bootstrap.json` holds (written by the group server's archive refresh): the archive, the superseded bytes still held for readers, the bytes retired and the last refusal for lack of space; absent on a machine that builds no archive. */
async function readBootstrapRecord(worktree:string):Promise<Readonly<{bootstrap:NonNullable<StatusReportV1["bootstrap"]>}>|Readonly<Record<string,never>>>{
 try{
  const {version,...record}=JSON.parse(await readFile(join(worktree,".cache","f","bootstrap.json"),"utf8")) as {version:number}&NonNullable<StatusReportV1["bootstrap"]>;
  return version===1?{bootstrap:record}:{};
 }catch{return {};}
}

/** 🔬️ Loads the current local state of a worktree (checkpoint, log, cursors, clock, machine) into throw-away tables without taking the lock and without writing anything; `null` when this code can read it, else the reason. The self-check uses it so that a daemon never restarts into code that cannot read the state of its machine. */
export async function dryOpenStateV1(worktree:string):Promise<string|null>{
 try{await loadLocal(localPathsV1(worktree),tablesV1());return null;}catch(error){return messageOf(error);}
}

/** ✍️ Tells whether every file of the code on disk that differs from the code that runs was last written by this machine: the files of the module and of everything it imports are compared with the sealed copy of the running code (`.cache/f/k/<first 12 hex of the running digest>/sealed.json`), and each one that differs, is new or is gone must have been published by this origin (the holder of its register in the local state). Code that arrived from another origin, even in part, is therefore never judged authored here, and a running code that was never sealed cannot be compared, so nothing is authored. */
export async function authoredCodeV1(replica:ReplicaV1,moduleRoot:string,running:string):Promise<boolean>{
 const root=replica.settings.worktree;
 let seal:SealedCodeV1;
 try{seal=JSON.parse(await readFile(join(codeSnapshotDirectoryV1(root,running),"sealed.json"),"utf8")) as SealedCodeV1;}catch{return false;}
 const before=new Map(seal.files.map(file=>[file.path,file.sha256])),sources=await moduleSourcesV1(moduleRoot),paths=[...new Set([...sources,...await importClosureV1(moduleRoot,sources),...await existingCompanionsV1(moduleRoot)])].map(path=>relative(root,resolve(moduleRoot,...path.split("/"))).split(sep).join("/")),now=new Set(paths);
 const mine=(path:string,deleted:boolean):boolean=>{const id=replica.book.find(path);return id!==undefined&&replica.files.live(id)&&(replica.files.operationAt(id)==="delete")===deleted&&replica.book.origins[replica.files.origin[id]!]===replica.settings.originId;};
 let changed=0;
 for(const path of paths){
  const data=await readFile(join(root,...path.split("/"))).catch(()=>undefined);
  if(data===undefined)return false;
  if(createHash("sha256").update(data).digest("hex")===before.get(path))continue;
  changed++;
  if(!mine(path,false))return false;
 }
 for(const path of before.keys())if(!now.has(path)){changed++;if(!mine(path,true))return false;}
 return changed>0;
}

/** 🚪️ What the admission remembers between two questions of one daemon: the tracker that times how long each other origin has been healthy on the digest, when this digest was first asked about (the wait of the tie-break runs from there, and a digest that changes starts it again) and the last answer about authorship (asked again after 5 s, 10 s, … up to 60 s while it stays false, because it reads and hashes every file of the code). */
export type AdmissionStateV1={readonly tracker:CanaryTrackerV1;first:Readonly<{digest:string;at:number}>|undefined;authored:Readonly<{digest:string;at:number;value:boolean;spacing:number}>|undefined;since:number|undefined};

/** 🚪️ Creates the memory of an admission. */
export function createAdmissionStateV1(limits:CanaryLimitsV1=canaryLimitsV1):AdmissionStateV1{return {tracker:createCanaryTrackerV1(limits.freshMs),first:undefined,authored:undefined,since:undefined};}

/** 🚪️ The admission of new code on disk, asked before its self-check: the pure rule `decideCanaryV1` over what the store says. A digest that some origin refused never passes; one with a store snapshot passes; one that another origin has run healthy for a minute passes (a follower); one whose changed files were all written on this machine passes (the author); everything else is a change set that arrived from elsewhere and that nobody has proven, which is not left waiting for ever: after two minutes the group server goes first, then, five minutes apart, the lowest fresh ids, each only if the one before did not make it, so that the fleet can never wait on itself. The daemon waits, shows `pending` with `waiting: …` in English and German and asks again every heartbeat; the digest changes as more files arrive, which does not start the wait again: the wait runs from the first digest asked about while the running one stays the same, and after `maximumWaitMsV1` (15 minutes) the newest digest goes whatever the tie-break says, if nobody refused it. `bounded` runs one store read under a deadline. */
export async function admitCodeV1(replica:ReplicaV1,input:Readonly<{digest:string;running:string;moduleRoot:string;bounded:<T>(work:()=>Promise<T>)=>Promise<T>;signal?:AbortSignal;state?:AdmissionStateV1;now?:()=>number;limits?:CanaryLimitsV1}>):Promise<Readonly<{ok:true}>|Readonly<{ok:false;reason:string}>>{
 const {storeRoot,originId,groupId}=replica.settings,limits=input.limits??canaryLimitsV1,state=input.state??createAdmissionStateV1(limits),now=(input.now??replica.settings.now)();
 if(input.digest===input.running){state.since=undefined;return {ok:true};}
 state.since??=now;
 if(state.first?.digest!==input.digest){state.first={digest:input.digest,at:now};state.authored=undefined;}
 const attestations=await input.bounded(()=>readAttestationsV1(storeRoot,input.signal)),refusals=await input.bounded(()=>readRefusalsV1(storeRoot,input.signal)),snapshots=(await input.bounded(()=>listStoreCodeV1(storeRoot))).map(item=>item.digest),retirements=await input.bounded(()=>readRetirementsV1(storeRoot,input.signal));
 const peers:CanaryPeerV1[]=Object.values(attestations).map(item=>({originId:item.originId,groupId:item.groupId,code:item.code,wallMs:item.wallMs,sync:item.sync,fallback:item.fallback!==undefined}));
 const retired=Object.values(retirements).filter(item=>item.retired).map(item=>item.originId),healthy=state.tracker.observe(input.digest,originId,peers,now);
 const decide=(authored:boolean):CanaryVerdictV1=>decideCanaryV1({digest:input.digest,running:input.running,originId,groupId,now,waitedMs:now-state.since!,authored,peers,retired,snapshots,refusals,healthy,limits});
 let verdict=decide(false);
 if(!verdict.ok&&(verdict.why==="mixed"||verdict.why==="turn")){
  const known=state.authored;
  if(known===undefined||now-known.at>=known.spacing){
   const value=await authoredCodeV1(replica,input.moduleRoot,input.running);
   state.authored={digest:input.digest,at:now,value,spacing:value?5000:Math.min(60_000,(known?.spacing??2500)*2)};
  }
  if(state.authored!.value)verdict=decide(true);
 }
 if(!verdict.ok&&(verdict.why==="mixed"||verdict.why==="turn")&&now-state.since!>=maximumWaitMsV1)return {ok:true};
 return verdict.ok?{ok:true}:{ok:false,reason:canaryReasonV1(verdict)};
}

/** 🔬️ Opens the state of this machine the way the daemon does, on a private mirror: the checkpoint (linked, never written), the log, the cursors, the clock and the identity are mirrored below a temporary directory and `openReplicaV1` runs on it without the lock, so everything the open does (loading every table, replaying the own tail, requeueing) happens with the checked code while the real state and the store stay untouched. `null` when it opens, else the reason. A machine without an identity has no state to open, and only the load is tried. */
export async function dryOpenReplicaV1(worktree:string):Promise<string|null>{
 const paths=localPathsV1(worktree),machine=await readMachine(paths.machine) as Machine|undefined;
 if(machine===undefined)return dryOpenStateV1(worktree);
 const mirror=await mkdtemp(join(tmpdir(),"fleet-dry-open-")),target=localPathsV1(mirror);
 try{
  await mkdir(target.directory,{recursive:true});
  for(const name of ["checkpoint","wal","takeoverState","takeoverLog","cursor","clock","machine"] as const){
   if(await stat(paths[name]).then(()=>false,()=>true))continue;
   if(name==="checkpoint"||name==="takeoverState")await symlink(paths[name],target[name]).catch(()=>copyFile(paths[name],target[name]));
   else await copyFile(paths[name],target[name]);
  }
  await openReplicaV1({worktree:mirror,storeRoot:machine.storeRoot,originId:machine.originId,groupId:machine.groupId,lock:false});
  return null;
 }catch(error){return messageOf(error);}
 finally{await rm(mirror,{recursive:true,force:true}).catch(()=>{});}
}

/** 💨️ Boots the daemon of the checked code once in a throw-away worktree and store: seeds three files, opens and closes the state (which writes a checkpoint), then runs `runV1` on it until its first attestation reaches the scratch store, so that a daemon that cannot start, cannot load its own checkpoint or cannot attest is found before any real machine restarts into it. `milliseconds` is the boot budget; the restart check passes two thirds of its own (growing) self-check timeout through `self-check --boot-seconds`, so a loaded host retries with more time instead of refusing good code forever. `null` when it booted, else the reason. */
export async function smokeBootV1(signal?:AbortSignal,milliseconds:number=60_000):Promise<string|null>{
 const base=await mkdtemp(join(tmpdir(),"fleet-smoke-")),worktree=join(base,"w"),store=join(base,"s");
 try{
  await mkdir(worktree,{recursive:true});await writeFile(join(worktree,"smoke.txt"),"smoke\n");
  const options:ReplicaOptionsV1={worktree,storeRoot:store,originId:"smoke",groupId:"g0",pollMilliseconds:20,scanSeconds:1,debounceMilliseconds:5,persistMilliseconds:0,attestMilliseconds:100,watch:false,selfCheck:async()=>({ok:true}),gitState:async()=>({present:false,head:null,commit:null,indexTree:null}),gitView:async()=>null,hintMilliseconds:20,logFiles:[],restartStableMilliseconds:3_600_000};
  await seedV1(options);
  await closeReplicaV1(await openReplicaV1(options));
  const controller=new AbortController(),events:ReplicaEventV1[]=[],abort=():void=>{controller.abort();};
  signal?.addEventListener("abort",abort,{once:true});
  let failure:string|null=null;
  const done=runV1(options,controller.signal,event=>{events.push(event);}).catch(error=>{failure=messageOf(error);});
  const end=Date.now()+milliseconds;
  while(failure===null&&!controller.signal.aborted&&await readAttestationV1(store,"smoke").then(found=>found===undefined,()=>true)){
   const bad=events.find(event=>event.event==="error");
   if(bad!==undefined){failure=bad.message??"error event";break;}
   if(Date.now()>end){failure=`the daemon wrote no attestation within ${milliseconds} ms`;break;}
   await new Promise<void>(next=>setTimeout(next,25));
  }
  controller.abort();signal?.removeEventListener("abort",abort);
  await done;
  return failure;
 }catch(error){return messageOf(error);}
 finally{await rm(base,{recursive:true,force:true}).catch(()=>{});}
}
