import {branchRefV1,indexRealmV1,linearizeRefV1} from "../../🌿️git/🟦️.ts";
import {blobPathV1,copyVerifiedV1,largeBlobBytesV1,parseHlcV1,repairBlobV1,type FleetManifestEntryV1} from "../../📒️journal/🟦️.ts";
import {gitPrivateV1,hashFileV1,linkRefusalV1,localOnlyPathV1,refusePathV1,sharedV1} from "../../🚧️boundary/🟦️.ts";
import {type TargetSharingCodeV1} from "../../🛡️resilience/🟦️.ts";
import {racyMilliseconds} from "../📇️book/🟦️.ts";
import {publishConflictsV1,recordConflictV1} from "../📣️conflicts/🟦️.ts";
import {createStagedPutsV1,stagedPutStampV1} from "../📥️staged-put/🟦️.ts";
import {mergeBytesLimitV1,mergeTextV1} from "../🔀️merge/🟦️.ts";
import {admitEntryScriptV1,entryGuardedV1} from "../🥾️entry/🟦️.ts";
import {REBASELINE_POLICY_V1,STALE_BASE_POLICY_V1,staleBaseVerdictV1,type EchoRecordV1} from "../../🎣️tiers/🟦️.ts";
import {absorbLooseV1} from "../🪨️loose-drain/🟦️.ts";
import {looseObjectIdV1} from "../🧷️packgate/🪨️loose/🟦️.ts";
import {packPartsV1} from "../🧷️packgate/🟦️.ts";
import {readOthersWantsV1,wantsLimitV1,wantsQueueLimitV1,writeWantsV1} from "../🩹️blobs/🟦️.ts";
import {createDurabilityV1,createTornLedgerV1,tornFindingV1,type DurabilityV1,type TornFindingV1,type TornLedgerV1} from "../⚓️durable/🟦️.ts";
import {createHash} from "node:crypto";
import {existsSync,readFileSync,type Stats} from "node:fs";
import {chmod,copyFile,lstat,mkdir,open,readFile,readdir,readlink,rename,rm,rmdir,symlink,unlink,writeFile} from "node:fs/promises";
import {dirname,join,sep} from "node:path";
import {caseRenamePlanV1,renameCaseV1} from "../🔠️case-guard/🟦️.ts";
import {replacedByHeadV1,absolute,ancestryOf,capable,code,echoHeld,echoRecords,echoRestores,gone,noteOnce,plain,racy,renameEpermTarget,resolved,respell,setFile,sharingCode,shortSha,sleep,stales,storeReachableV1,throttled,token,type ReplicaV1,type StateEntry,unicode,unsafePath,variantOf,verifiedDirectories} from "../🟦️.ts";

const durabilities=new WeakMap<ReplicaV1,DurabilityV1>(),tornLedgers=new WeakMap<ReplicaV1,TornLedgerV1>();

/** 🧱️ The durability barrier of the applies of `replica`: every apply notes the directory it changed, `persist` settles the barrier before it writes the state rows that name them.
 * @see ../⚓️durable/🟦️.ts */
export function durabilityOf(replica:ReplicaV1):DurabilityV1{
 let held=durabilities.get(replica);
 if(held===undefined){held=createDurabilityV1(replica.paths.directory);durabilities.set(replica,held);}
 return held;
}

const tornLedgerOf=(replica:ReplicaV1):TornLedgerV1=>{
 let held=tornLedgers.get(replica);
 if(held===undefined){held=createTornLedgerV1();tornLedgers.set(replica,held);}
 return held;
};

/** 🩺️ The finding of the health record while torn files were restored recently. */
export function tornFindingsV1(replica:ReplicaV1):readonly TornFindingV1[]{
 const torn=tornLedgers.get(replica)?.current(replica.settings.now());
 return torn===undefined?[]:[tornFindingV1(replica.settings.originId,torn)];
}

/** 🩹️ Re-applies the recorded content `known` of `path` from the store over a file that turned into NUL bytes of its recorded size (`tornVerdictV1`): the blob is copied verified and fsynced, renamed over the file and noted for the barrier, the state row takes the new modification time, `torn-restored` is said and counted for the finding. A missing or corrupt blob is wanted from the fleet, a refused rename is noted as blocked; either way nothing is published for the path and the next round tries again. Returns whether the file was restored. */
export async function restoreTornV1(replica:ReplicaV1,path:string,known:StateEntry,signal?:AbortSignal):Promise<boolean>{
 const target=absolute(replica.settings.worktree,path),sha256=known.sha256!,temporary=join(replica.paths.tmp,token());
 await mkdir(replica.paths.tmp,{recursive:true});
 let verdict:"ok"|"corrupt";
 try{verdict=await copyVerifiedV1(blobPathV1(replica.settings.storeRoot,sha256),temporary,sha256,{signal,sync:true,mode:!replica.settings.modeless&&known.executable?0o755:0o644});}
 catch(error){if(!gone(error))throw error;verdict="corrupt";}
 if(verdict==="corrupt"){wantBlob(replica,path,sha256);noteOnce(replica,`blob-wanted:${path}`,{event:"blob-missing",path,hlc:known.hlc,reason:sha256});return false;}
 const nativeCode=await replaceTarget(replica,temporary,target,await lstat(target).catch(()=>undefined));
 if(nativeCode!==undefined){await rm(temporary,{force:true});noteOnce(replica,`blocked:${path}`,{event:"blocked",path,reason:"sharing-violation"});return false;}
 durabilityOf(replica).note(dirname(target));
 const info=await lstat(target),now=replica.settings.now();
 setFile(replica,path,{...known,mtimeMs:info.mtimeMs,seenMs:Math.max(now,info.mtimeMs+racyMilliseconds)});
 releaseBlob(replica,path,sha256);
 tornLedgerOf(replica).note(path,now);
 replica.say({event:"torn-restored",path,hlc:known.hlc,reason:sha256});
 return true;
}

export async function retrying(job:()=>Promise<void>,maximumRetries=5):Promise<TargetSharingCodeV1|undefined>{
 for(let attempt=0;;attempt++){
  try{await job();return undefined;}
  catch(error){
   const nativeCode=sharingCode(error);
   if(nativeCode===undefined)throw error;
   if(attempt>=maximumRetries)return nativeCode;
   await sleep(20*2**attempt);
  }
 }
}

const displacedPrefix="displaced-",accessRefused=(nativeCode:TargetSharingCodeV1|undefined):boolean=>nativeCode==="EPERM"||nativeCode==="EACCES";
const writable=(target:string,mode:number):Promise<boolean>=>chmod(target,mode|0o200).then(()=>true,()=>false);

/** 🧹️ Removes the files that earlier replaces moved aside: a file that was a running image or held open cannot be deleted at that moment, so it waits in the private directory until a later replace finds it released. */
export async function sweepDisplaced(directory:string):Promise<void>{
 for(const name of await readdir(directory).catch(()=>[] as string[])){
  if(!name.startsWith(displacedPrefix))continue;
  const file=join(directory,name);
  await chmod(file,0o666).catch(()=>{});
  await rm(file,{force:true}).catch(()=>{});
 }
}

/** 🪟️ Installs the staged `temporary` over `target` with the semantics of Windows, where a rename over an existing file fails with `EPERM` while the target carries the read-only attribute or is a running image, and succeeds in moving that target away: the attribute that the held metadata `here` reports is cleared and the rename retried once, then the target is moved aside to the private directory, the staged file takes its name and the moved file is deleted; when the staged file still cannot take the name the moved file returns, so the name never stays empty and the original bytes and mode stay as they were. Another code (`EBUSY`, a sharing violation) is not recovered here: the queue retries it with its own back-off. Returns the native code of the last refusal, or `undefined` when the staged file is installed. [MoveFileExW](https://learn.microsoft.com/windows/win32/api/winbase/nf-winbase-movefileexw) */
async function replaceTarget(replica:ReplicaV1,temporary:string,target:string,here:Stats|undefined):Promise<TargetSharingCodeV1|undefined>{
 const install=()=>retrying(()=>rename(temporary,target),0);
 let nativeCode=await install();
 if(!accessRefused(nativeCode)||here===undefined||!here.isFile())return nativeCode;
 const cleared=(here.mode&0o200)===0&&await writable(target,here.mode);
 if(cleared){
  nativeCode=await install();
  if(nativeCode===undefined)return undefined;
 }
 const restore=async():Promise<void>=>{if(cleared)await chmod(target,here.mode).catch(()=>{});};
 await sweepDisplaced(replica.paths.tmp);
 const aside=join(replica.paths.tmp,displacedPrefix+token());
 let displaced=false;
 try{
  if(await retrying(()=>rename(target,aside),0)!==undefined){await restore();return nativeCode;}
  displaced=true;
 }catch(error){if(!gone(error))throw error;}
 const last=await install();
 if(last===undefined){
  if(displaced)await sweepDisplaced(replica.paths.tmp);
  return undefined;
 }
 if(displaced)await rename(aside,target).catch(()=>{});
 await restore();
 return last;
}

/** 🗑️ Removes `target` and clears the read-only attribute that the held metadata `here` reports when the removal is refused, putting the attribute back when it still fails. Returns the native code of the last refusal, or `undefined` when the target is gone. */
async function removeTarget(target:string,here:Stats):Promise<TargetSharingCodeV1|undefined>{
 const remove=()=>retrying(()=>unlink(target).catch(error=>{if(!gone(error))throw error;}),0);
 let nativeCode=await remove();
 if(!accessRefused(nativeCode)||!here.isFile()||(here.mode&0o200)!==0||!await writable(target,here.mode))return nativeCode;
 nativeCode=await remove();
 if(nativeCode!==undefined)await chmod(target,here.mode).catch(()=>{});
 return nativeCode;
}

export async function differs(target:string,here:Stats,known:StateEntry|undefined):Promise<boolean>{
 if(known===undefined||known.operation==="delete")return true;
 if(known.operation==="link")return !here.isSymbolicLink()||await readlink(target)!==known.target;
 if(!here.isFile()||here.size!==known.bytes)return true;
 if(here.mtimeMs===known.mtimeMs&&!racy(known))return false;
 return (await hashFileV1(target)).sha256!==known.sha256;
}

/** 🧭️ Whether a receive-only restart holds (`REBASELINE_POLICY_V1.file`) and `here` was written before its marker: such bytes are the stale tree the restart replaces, kept under `lost/` and set back to the head, never published over it; a file written after the marker is an edit on top and stays (twin of `receive_only && !edited_after_rebaseline` of the Rust engine). */
export function rebasedCopyV1(replica:ReplicaV1,here:Stats):boolean{
 if(!here.isFile())return false;
 let text:string;
 try{text=readFileSync(join(replica.settings.worktree,REBASELINE_POLICY_V1.file),"utf8");}catch{return false;}
 try{const at=(JSON.parse(text) as {atMs?:unknown}).atMs;return typeof at!=="number"||here.mtimeMs<at;}catch{return true;}
}

/** 🧓️ Whether the file at `target` (`here`) is an older copy that the inbound entry (`hlc`) has moved past, not an edit on top of it: its modification time lies more than the stale-base slack before the time of the entry and not before the stale-base floor, or, for an older (synthetic) stamp, its bytes are ones the fleet published before (a blob of that hash is in the store; the Rust `is_older_copy`). Bytes nobody ever published are new work however old the file is. Such an older copy is never kept as the local edit: the entry replaces it and the old bytes go to `lost/`, so the record never claims content the disk does not hold.
 * @see ../🧪️tests/🧫️fixtures/🧓️older-copy.json */
export async function olderCopyV1(replica:ReplicaV1,target:string,here:Stats,hlc:string):Promise<boolean>{
 if(!here.isFile())return false;
 const base=parseHlcV1(hlc).ms,{slackSeconds,floorMilliseconds}=STALE_BASE_POLICY_V1;
 if(here.mtimeMs+slackSeconds*1000>=base)return false;
 if(staleBaseVerdictV1(base,here.mtimeMs,slackSeconds,floorMilliseconds)==="stale")return true;
 return existsSync(blobPathV1(replica.settings.storeRoot,(await hashFileV1(target)).sha256));
}

/** 🛡️ Keeps the local edit of `path` over the inbound `entry` that the replica last applied or that merely repeats it: the inbound event becomes the known state with an unknown stamp, so that the edit is hashed, found different and published on top of it. */
async function keepNewer(replica:ReplicaV1,path:string,entry:FleetManifestEntryV1,here:Stats):Promise<Outcome>{
 setFile(replica,path,entry.operation==="delete"?{hlc:entry.hlc,operation:"delete",mtimeMs:0}:{...plain(entry),mtimeMs:0});
 replica.say({event:"kept",path,hlc:entry.hlc,reason:"local-edit"});
 return "kept";
}

/** 🔀️ The three-way merge (`mergeTextV1`) of the unpublished local edit at `target` with the verified inbound bytes in `inbound`, over the content the replica last applied at the path as their common base, or `undefined` when there is no applied base, its blob is gone or corrupt, a side cannot be read, the sides conflict, or the merge is the inbound content itself. */
async function mergeLocal(replica:ReplicaV1,target:string,here:Stats,known:StateEntry|undefined,inbound:string):Promise<Uint8Array|undefined>{
 if(!here.isFile()||known?.operation!=="put"||known.sha256===undefined||here.size>mergeBytesLimitV1||(known.bytes??0)>mergeBytesLimitV1)return undefined;
 try{
  const [base,ours,theirs]=await Promise.all([readFile(blobPathV1(replica.settings.storeRoot,known.sha256)),readFile(target),readFile(inbound)]);
  if(createHash("sha256").update(base).digest("hex")!==known.sha256)return undefined;
  const outcome=mergeTextV1(base,ours,theirs);
  return outcome.clean&&Buffer.compare(outcome.merged,theirs)!==0?outcome.merged:undefined;
 }catch{return undefined;}
}

/** 🪡️ Writes the clean merge over the inbound content the apply just installed, so that the local edit survives on top of the fleet content and publishes as an ordinary local edit once the replica has caught up; the local bytes stay in `lost/<hlc>/<path>` as well. The merge is fsynced before its rename, like every apply. When the target refuses the write, the inbound content stays and the event says nothing was merged. */
async function installMerged(replica:ReplicaV1,path:string,target:string,merged:Uint8Array,entry:FleetManifestEntryV1,here:Stats):Promise<void>{
 const temporary=join(replica.paths.tmp,token()),handle=await open(temporary,"wx",!replica.settings.modeless&&entry.executable?0o755:0o644);
 try{await handle.writeFile(merged);await handle.sync();}finally{await handle.close();}
 const nativeCode=await replaceTarget(replica,temporary,target,await lstat(target).catch(()=>undefined));
 if(nativeCode!==undefined){await rm(temporary,{force:true});return;}
 durabilityOf(replica).note(dirname(target));
 replica.say({event:"merged",path,hlc:entry.hlc,lost:`lost/${entry.hlc}/${path}`});
}

/** 🧱️ The inbound put that cannot be merged with the unpublished local edit: the local file stays whatever the age of both, the inbound bytes are kept in `lost/<hlc>/<path>`, the clash is recorded in the conflict ledger with the base, the local and the inbound hash, and the edit publishes on top as an ordinary local edit. */
/** 🗑️ Records that a remote edit meets a local delete of the content it was based on: the edit is genuinely newer, so it wins and the file comes back; the delete is the loser in the conflict ledger with the deleted hash as base. */
async function recordDeleteLoss(replica:ReplicaV1,path:string,entry:FleetManifestEntryV1,known:StateEntry):Promise<void>{
 try{
  const record=await recordConflictV1(conflictHome(replica),{path,loserOrigin:replica.settings.originId,winnerOrigin:parseHlcV1(entry.hlc).originId,winnerHlc:entry.hlc,winnerOperation:"put",winnerSha256:entry.sha256??null,loserSha256:known.sha256!,loserBytes:known.bytes!,baseSha256:known.sha256??null,kept:null});
  if(record!==undefined)await publishConflictsV1(conflictHome(replica)).catch(()=>undefined);
 }catch{}
}
async function holdBack(replica:ReplicaV1,path:string,entry:FleetManifestEntryV1,here:Stats,known:StateEntry|undefined):Promise<Outcome>{
 const target=absolute(replica.settings.worktree,path),copy=join(replica.paths.lost,entry.hlc,...path.split("/"));
 try{
  await mkdir(dirname(copy),{recursive:true});
  await chmod(copy,0o666).catch(error=>{if(!gone(error))throw error;});
  await copyFile(blobPathV1(replica.settings.storeRoot,entry.sha256!),copy);
  await chmod(copy,0o644);
  const local=await hashFileV1(target);
  const record=await recordConflictV1(conflictHome(replica),{path,loserOrigin:parseHlcV1(entry.hlc).originId,winnerOrigin:replica.settings.originId,winnerHlc:entry.hlc,winnerOperation:"put",winnerSha256:local.sha256,loserSha256:entry.sha256!,loserBytes:entry.bytes!,baseSha256:known?.operation==="put"?known.sha256??null:null,kept:copy});
  if(record!==undefined)await publishConflictsV1(conflictHome(replica)).catch(()=>undefined);
 }catch{}
 replica.say({event:"held-back",path,hlc:entry.hlc,winner:parseHlcV1(entry.hlc).originId,lost:`lost/${entry.hlc}/${path}`});
 return keepNewer(replica,path,entry,here);
}

/** 🛟️ Keeps the local file an incoming event is about to overwrite under `lost/<hlc>/<path>` and records the loss in the conflict ledger (`📣️conflicts`): the event names the winner, the lost bytes are named by their hash. `winner` is the incoming entry; a structural loss has none. The copy is always writable: a copy inherits the read-only attribute of its source, and a round that is repeated after a later failure writes the same copy again, which a read-only copy would refuse forever. */
export async function keepLost(replica:ReplicaV1,path:string,target:string,here:Stats,hlc:string,winner?:FleetManifestEntryV1):Promise<void>{
 const copy=join(replica.paths.lost,hlc,...path.split("/"));
 await mkdir(dirname(copy),{recursive:true});
 try{
  if(here.isSymbolicLink())await writeFile(copy,await readlink(target));
  else{
   await chmod(copy,0o666).catch(error=>{if(!gone(error))throw error;});
   await copyFile(target,copy);
   await chmod(copy,(here.mode|0o200)&0o777);
  }
 }catch(error){if(gone(error))return;throw error;}
 replica.say({event:"overwritten",path,hlc,lost:`lost/${hlc}/${path}`});
 await noteConflict(replica,path,copy,hlc,winner);
}

/** 📣️ Tells the losing origin that its edit lost: a ledger record with both origins and both hashes, a `conflict` event and a best-effort publication to the store. Reporting never blocks the apply. */
async function noteConflict(replica:ReplicaV1,path:string,copy:string,hlc:string,winner:FleetManifestEntryV1|undefined):Promise<void>{
 try{
  const kept=await hashFileV1(copy),home=conflictHome(replica),winnerOrigin=parseHlcV1(hlc).originId;
  const record=await recordConflictV1(home,{path,winnerOrigin,winnerHlc:hlc,winnerOperation:winner?.operation??"structure",winnerSha256:winner?.sha256??null,loserSha256:kept.sha256,loserBytes:kept.bytes,kept:copy});
  if(record===undefined)return;
  replica.say({event:"conflict",path,hlc,winner:winnerOrigin,loser:kept.sha256,origin:replica.settings.originId,result:winner?.operation??"structure"});
  await publishConflictsV1(home).catch(()=>undefined);
 }catch{}
}

const conflictHome=(replica:ReplicaV1)=>({directory:replica.paths.directory,storeRoot:replica.settings.storeRoot,originId:replica.settings.originId,now:replica.settings.now});

/** 📤️ Moves recorded conflicts that the store has not yet seen (bytes by hash, then the ledger) into the store; one tend of the daemon. */
export async function tendConflictsV1(replica:ReplicaV1,signal?:AbortSignal):Promise<void>{await publishConflictsV1(conflictHome(replica),signal);}

/** 🧱️ The directories git needs to recognise a repository; applying a deletion never removes them even when they are empty (a `git gc` that packs the refs empties `refs/heads`). */
export const structural=new Set([".git",".git/refs",".git/refs/heads",".git/refs/tags",".git/objects",".git/objects/pack",".git/objects/info"]);

export async function prune(replica:ReplicaV1,directory:string):Promise<void>{
 const root=dirname(join(replica.settings.worktree,"x"));
 let current=directory;
 while(current.startsWith(root+sep)){
  const relative=current.slice(root.length+1).split(sep).join("/");
  if(structural.has(relative)||localOnlyPathV1(relative))return;
  try{await rmdir(current);}catch{return;}
  verifiedDirectories(replica).clear();
  current=dirname(current);
 }
}

function refusalOf(replica:ReplicaV1,path:string,entry:FleetManifestEntryV1,known:StateEntry|undefined):string|undefined{
 if(unsafePath(path))return "unsafe-path";
 const refused=refusePathV1(path);
 if(refused!==undefined)return refused;
 if(!sharedV1(path,false,replica.ignore)){
  const retired=entry.operation==="delete"&&known?.operation==="put"&&entry.hlc>known.hlc&&!gitPrivateV1(path)?packPartsV1(path):undefined;
  if(retired===undefined||retired.stem==="multi-pack-index")return "ignored";
 }
 if(entry.operation==="link"){const unsafe=linkRefusalV1(path,entry.target!);if(unsafe!==undefined)return unsafe;}
 const other=replica.folds.find(path);
 if(other!==undefined&&other!==path&&entry.operation!=="delete")return "case-collision";
 return undefined;
}

/** 🔠️ Makes the disk spell the directories and the file of a put the way the head does (a decomposed disk name is never renamed: it is a variant that the apply keeps under lost, NFC is canonical): a component the disk holds under another spelling of its fold (a directory the retired spelling left behind with files nothing shares, an ignored build output) is renamed, a directory in one step with its whole subtree, unless a live path of the store still has the old spelling (a real collision the structure rule settles). */
async function alignSpellingV1(replica:ReplicaV1,path:string):Promise<void>{
 const root=replica.settings.worktree,listing=(directory:string)=>readdir(join(root,...directory.split("/").filter(part=>part!==""))).catch(()=>[] as string[]);
 const plan=await caseRenamePlanV1(path,listing);
 if(plan.length===0||plan.some(step=>step.from!==step.from.normalize("NFC")))return;
 const {book,manifest}=replica,held=(old:string):boolean=>{for(const id of manifest.ids())if(manifest.operationAt(id)!=="delete"&&manifest.live(id)){const name=book.name(id);if(name===old||name.startsWith(`${old}/`))return true;}return false;};
 for(const step of plan)if(held(step.directory===""?step.from:`${step.directory}/${step.from}`))return;
 try{await renameCaseV1(root,path);verifiedDirectories(replica).clear();}catch{}
}

export type Outcome="applied"|"queued"|"dropped"|"kept";
const objectId=/^[0-9a-f]{40}(?:[0-9a-f]{24})?$/u;

/** 🔱 Hooks the linearisation of concurrent commits into the apply of a remote branch ref: only when the local ref value was written on this machine (published by this origin or not yet published) and is neither equal to nor an ancestor of the incoming commit, the local commits are re-created on top of the incoming one and published as an ordinary ref change; every other case stays last writer wins. `undefined` continues with the plain apply, `again` continues after the ref file changed. */
async function linearise(replica:ReplicaV1,path:string,entry:FleetManifestEntryV1,known:StateEntry|undefined,target:string,here:Stats):Promise<Outcome|"again"|undefined>{
 const {worktree,storeRoot,originId}=replica.settings;
 const local=(await readFile(target,"utf8").catch(()=>"")).trim(),incoming=(await readFile(blobPathV1(storeRoot,entry.sha256!),"utf8").catch(()=>"")).trim();
 if(!objectId.test(local)||!objectId.test(incoming)||local===incoming)return undefined;
 const mine=known===undefined||known.operation!=="put"||parseHlcV1(known.hlc).originId===originId||(await hashFileV1(target)).sha256!==known.sha256;
 if(!mine)return undefined;
 const result=await linearizeRefV1(worktree,path.slice(".git/".length),local,incoming);
 if(result.state==="retry"){
  noteOnce(replica,`blocked:${path}`,{event:"blocked",path,reason:"objects-missing"});
  if(result.waitedMs>300_000)noteOnce(replica,`blocked-long:${path}`,{event:"blocked",path,reason:"objects-missing-timeout",seconds:Math.floor(result.waitedMs/1000)});
  return "queued";
 }
 resolved(replica,`blocked:${path}`);
 if(result.state==="linear")return undefined;
 if(result.state==="ahead")return keepNewer(replica,path,entry,here);
 if(result.state==="duplicate"){replica.say({event:"linearised",path,hlc:entry.hlc,winner:result.winner,loser:result.loser,result:result.winner,reason:"duplicate"});return "again";}
 setFile(replica,path,{...plain(entry),mtimeMs:0});
 replica.say({event:"linearised",path,hlc:entry.hlc,winner:result.winner,loser:result.loser,result:result.result,count:result.conflicts.length});
 return "kept";
}

/** 🕳️ Tells whether a directory holds nothing but directories: empty directories are not replicated, so a tree of them never blocks a file or link at its path. */
async function onlyDirectories(directory:string):Promise<boolean>{
 try{
  for(const item of await readdir(directory,{withFileTypes:true})){
   if(!item.isDirectory()||!await onlyDirectories(join(directory,item.name)))return false;
  }
  return true;
 }catch{return false;}
}

export const stagedPuts=new WeakMap<ReplicaV1,ReturnType<typeof createStagedPutsV1>>();
export const stagedPutCurrent=(replica:ReplicaV1,path:string,put:{hlc:string;sha256:string;bytes:number;executable:boolean})=>{
 const {book,manifest,queue}=replica,id=book.find(path);
 return id!==undefined&&queue.hasId(id)&&manifest.operationAt(id)==="put"&&manifest.hlcAt(id)===put.hlc&&manifest.bytes[id]===put.bytes&&manifest.executableAt(id)===put.executable&&manifest.shaIs(id,put.sha256);
};

export async function materialise(replica:ReplicaV1,path:string,entry:FleetManifestEntryV1,incomingWorktree:boolean,signal?:AbortSignal):Promise<Outcome>{
 let stages=stagedPuts.get(replica);
 if(!stages){stages=createStagedPutsV1();stagedPuts.set(replica,stages);}
 if(!stages.begin(path))return "queued";
 try{const outcome=await materialiseWork(replica,path,entry,stages,incomingWorktree,signal);if(outcome!=="queued")await stages.invalidate(path);return outcome;}
 finally{await stages.end(path);}
}

async function materialiseWork(replica:ReplicaV1,path:string,entry:FleetManifestEntryV1,stages:ReturnType<typeof createStagedPutsV1>,incomingWorktree:boolean,signal?:AbortSignal):Promise<Outcome>{
 const {worktree,storeRoot}=replica.settings,target=absolute(worktree,path),seenMs=replica.settings.now();
 const known=replica.files.get(path),refusal=refusalOf(replica,path,entry,known);
 if(refusal!==undefined){noteOnce(replica,`refused:${path}:${refusal}`,{event:"refused",path,reason:refusal,hlc:entry.hlc});return refusal==="case-collision"?"queued":"dropped";}
 let here:Stats|undefined;
 if(entry.operation==="put")await alignSpellingV1(replica,path);
 const ancestry=await ancestryOf(worktree,path,verifiedDirectories(replica));
 if(ancestry==="symlink-in-the-way"&&entry.operation!=="delete"){noteOnce(replica,`blocked:${path}`,{event:"blocked",path,reason:ancestry});return "queued";}
 if(ancestry==="ok"){try{here=await lstat(target);}catch(error){if(!gone(error))throw error;}}
 if(entry.operation==="put"&&here===undefined&&await absorbLooseV1(replica,path,signal))return "applied";
 if(entry.operation==="put"&&here?.isFile()&&branchRefV1(path)){
  const forked=await linearise(replica,path,entry,known,target,here);
  if(forked==="again")here=await lstat(target).catch(()=>undefined);
  else if(forked!==undefined)return forked;
 }
 if(entry.operation==="delete"){
  const other=replica.folds.find(path);
  if(other!==undefined&&other!==path)here=undefined;
  if(here!==undefined&&!here.isDirectory()){
   const lose=await differs(target,here,known).catch(error=>{if(gone(error))return false;throw error;});
   if(lose)return keepNewer(replica,path,entry,here);
    const nativeCode=await removeTarget(target,here);
   if(nativeCode!==undefined){noteOnce(replica,`blocked:${path}`,{event:"blocked",path,reason:"sharing-violation"},incomingWorktree,nativeCode,"unlink");return "queued";}
   durabilityOf(replica).note(dirname(target));
   await prune(replica,dirname(target));
  }
  setFile(replica,path,{hlc:entry.hlc,operation:"delete",mtimeMs:0});
  return "applied";
 }
 if(here?.isDirectory()){
  try{await rmdir(target);here=undefined;}
  catch{
   if(await onlyDirectories(target)){try{await rm(target,{recursive:true});here=undefined;}catch{}}
   if(here!==undefined){noteOnce(replica,`blocked:${path}`,{event:"blocked",path,reason:"directory-in-the-way"});return "queued";}
  }
 }
 let same=false,lose=false,older=false;
 const restoring=entry.operation==="put"&&echoRestores.get(replica)?.has(path)===true;
 if(here!==undefined){
  same=entry.operation==="put"?here.isFile()&&here.size===entry.bytes&&(await hashFileV1(target)).sha256===entry.sha256:here.isSymbolicLink()&&await readlink(target)===entry.target;
  if(!same){
   const variant=unicode.get(replica)===true?await variantOf(replica,path):undefined;
   if(variant!==undefined){
    const aliased=join(dirname(target),variant);
    await keepLost(replica,path,aliased,here,entry.hlc,entry);
    await retrying(()=>unlink(aliased).catch(error=>{if(!gone(error))throw error;}));
    here=undefined;
   }else lose=await differs(target,here,known)&&!(known===undefined&&entry.operation==="put"&&here.isFile()&&replacedByHeadV1(replica,path,(await hashFileV1(target)).sha256));
   if(lose&&entry.operation==="put"&&here!==undefined&&looseObjectIdV1(path)!==undefined)lose=false;
   if(lose&&entry.operation==="put"&&here!==undefined&&(rebasedCopyV1(replica,here)||await olderCopyV1(replica,target,here,entry.hlc))){lose=false;older=true;}
   if(restoring)lose=false;
  }
 }
 if(lose&&(entry.operation!=="put"||known?.operation==="put"&&known.sha256===entry.sha256))return keepNewer(replica,path,entry,here!);
 if(here===undefined&&entry.operation==="put"&&known?.operation==="put"){
  if(known.sha256===entry.sha256){
   setFile(replica,path,{...plain(entry),mtimeMs:0});
   replica.say({event:"kept",path,hlc:entry.hlc,reason:"local-delete"});
   return "kept";
  }
  await recordDeleteLoss(replica,path,entry,known);
 }
 const mark=entry.operation==="put"?stales.get(replica)?.get(replica.book.find(path)!):undefined;
 if(mark!==undefined&&!same&&!lose&&here?.isFile()===true&&known?.operation==="put"&&shortSha(known.sha256)===mark){
  stales.get(replica)!.delete(replica.book.find(path)!);
  replica.say({event:"stale-republish",path,hlc:entry.hlc,winner:known.sha256,loser:entry.sha256,reason:"content-superseded"});
  return keepNewer(replica,path,entry,here);
 }
 if(same){
  if(entry.operation==="put"&&!replica.settings.modeless&&((here!.mode&0o111)!==0)!==entry.executable)await chmod(target,entry.executable?0o755:0o644);
  await respell(replica,path);
  durabilityOf(replica).note(dirname(target));
  const info=await lstat(target);
  setFile(replica,path,{...plain(entry),mtimeMs:info.mtimeMs,seenMs});
  return "applied";
 }
 if(entry.operation==="link"&&capable.get(replica)===false&&(here===undefined||here.isSymbolicLink())){
  noteOnce(replica,`skipped:${path}`,{event:"skipped",path,reason:"symlink-unsupported"});
  setFile(replica,path,{...plain(entry),mtimeMs:0});
  return "applied";
 }
 if(entry.operation==="link"){
  try{
   for(let attempt=0;;attempt++){
    try{
     await mkdir(dirname(target),{recursive:true});
     if(here!==undefined)await rm(target,{force:true});
     await symlink(entry.target!,target);
     break;
    }catch(error){
     if(attempt<5&&(gone(error)||code(error)==="EEXIST"||code(error)==="EINVAL")){here=await lstat(target).catch(()=>undefined);await sleep(5*2**attempt);continue;}
     if(code(error)==="ENOTDIR"||code(error)==="EEXIST"){noteOnce(replica,`blocked:${path}`,{event:"blocked",path,reason:"parent-is-a-file"});return "queued";}
     throw error;
    }
   }
  }catch(error){
   if(code(error)==="EPERM"||code(error)==="EACCES"||code(error)==="ENOSYS"||code(error)==="UNKNOWN"){capable.set(replica,false);noteOnce(replica,`skipped:${path}`,{event:"skipped",path,reason:"symlink-unsupported"});setFile(replica,path,{...plain(entry),mtimeMs:0});return "applied";}
   throw error;
  }
  durabilityOf(replica).note(dirname(target));
  setFile(replica,path,{...plain(entry),mtimeMs:(await lstat(target)).mtimeMs});
  return "applied";
 }
 const source=blobPathV1(storeRoot,entry.sha256!),put={hlc:entry.hlc,sha256:entry.sha256!,bytes:entry.bytes!,executable:Boolean(entry.executable)};
 const retainable=!path.startsWith(".git/")&&!entryGuardedV1(path);
 const cached=retainable?await stages.find(path,put,source,seenMs):undefined;
 const temporary=cached?.file??join(replica.paths.tmp,token());
 const current=(path:string,wanted:typeof put)=>stagedPutCurrent(replica,path,wanted);
 let kept=false,installed=false,stamp=0,merged:Uint8Array|undefined;
 try{
  const original=cached?.original??(retainable&&stages.admits(put)?await stagedPutStampV1(source,put.bytes):undefined);
  if(!cached){
   await mkdir(replica.paths.tmp,{recursive:true});
   let verdict:"ok"|"corrupt",observedBytes=0;
   const report=entry.bytes!>=largeBlobBytesV1?throttled((done,total)=>replica.say({event:"progress",stage:"apply-blob",path,done,total})):undefined;
   try{
    verdict=await copyVerifiedV1(source,temporary,entry.sha256!,{signal,sync:true,mode:!replica.settings.modeless&&entry.executable?0o755:0o644,clone:true,progress:(done,total)=>{
     signal?.throwIfAborted();
     if(done>observedBytes){observedBytes=done;replica.beat();}
     report?.(done,total);
    }});
   }catch(error){
    if(signal?.aborted)throw error;
    if(!gone(error))throw error;
    if(!await storeReachableV1(storeRoot))return "queued";
    wantBlob(replica,path,entry.sha256!);
    strand(replica,path,entry.hlc,entry.sha256!);
    noteOnce(replica,`blob-wanted:${path}`,{event:"blob-missing",path,hlc:entry.hlc,reason:entry.sha256});
    return "queued";
   }
   if(verdict==="corrupt"){wantBlob(replica,path,entry.sha256!);noteOnce(replica,`blob-wanted:${path}`,{event:"blob-missing",path,hlc:entry.hlc,reason:"blob-corrupt"});return "queued";}
   if(entryGuardedV1(path)){
    const why=await admitEntryScriptV1(temporary);
    if(why!==undefined){noteOnce(replica,`entry-guard:${path}`,{event:"refused",path,reason:`entry-guard: ${why}`,hlc:entry.hlc});return "dropped";}
    resolved(replica,`entry-guard:${path}`);
   }
  }
  const image=original!==undefined&&cached===undefined?await stagedPutStampV1(temporary,put.bytes):undefined;
  stamp=(await lstat(temporary)).mtimeMs;
  if(older)await keepLost(replica,path,target,here!,entry.hlc,entry);
  if(lose){
   merged=await mergeLocal(replica,target,here!,known,temporary);
   if(merged===undefined)return await holdBack(replica,path,entry,here!,known);
   await keepLost(replica,path,target,here!,entry.hlc,entry);
  }
  for(let attempt=0;;attempt++){
   try{await mkdir(dirname(target),{recursive:true});}
   catch(error){
    if(attempt<3&&(code(error)==="ENOTDIR"||code(error)==="EEXIST"||code(error)==="EINVAL")){await sleep(5*2**attempt);continue;}
    if(code(error)==="ENOTDIR"||code(error)==="EEXIST"){noteOnce(replica,`blocked:${path}`,{event:"blocked",path,reason:"parent-is-a-file"});return "queued";}
    throw error;
   }
   try{
    signal?.throwIfAborted();
    if(cached&&(await stagedPutStampV1(temporary,put.bytes)!==cached.image||cached.invalid||!current(path,put)))return "queued";
    signal?.throwIfAborted();
     const nativeCode=await replaceTarget(replica,temporary,target,here);
    if(nativeCode!==undefined){
     kept=cached!==undefined?current(path,put)&&!cached.invalid&&signal?.aborted!==true:original!==undefined&&image!==undefined&&image===await stagedPutStampV1(temporary,put.bytes)&&await stages.retain(path,put,temporary,source,original,image,seenMs,current,signal);
      noteOnce(replica,`blocked:${path}`,{event:"blocked",path,reason:"sharing-violation"},incomingWorktree,nativeCode,"rename",nativeCode==="EPERM"?renameEpermTarget(here):undefined);return "queued";
    }
    installed=true;break;
   }catch(error){
    if((gone(error)||code(error)==="EINVAL")&&attempt<3){await sleep(5*2**attempt);continue;}
    if(code(error)==="EISDIR"||code(error)==="ENOTEMPTY"){noteOnce(replica,`blocked:${path}`,{event:"blocked",path,reason:"directory-in-the-way"});return "queued";}
    throw error;
   }
  }
 }finally{
  if(cached){if(installed)stages.applied(path,cached);else if(!kept)await stages.invalidate(path);}
  else if(!installed&&!kept)await rm(temporary,{force:true});
 }
 durabilityOf(replica).note(dirname(target));
 if(restoring){
  echoRecords.get(replica)?.delete(path);echoHeld.get(replica)?.delete(path);echoRestores.get(replica)?.delete(path);
  replica.say({event:"echo-restored",path,hlc:entry.hlc});
 }else if(merged===undefined&&known?.operation==="put"&&known.sha256!==undefined&&known.sha256!==entry.sha256){
  const records=echoRecords.get(replica)??new Map<string,EchoRecordV1>();
  echoRecords.set(replica,records);
  records.set(path,{replacedSha256:known.sha256,appliedSha256:entry.sha256!,atMs:seenMs});
 }
 setFile(replica,path,{...plain(entry),mtimeMs:stamp,seenMs:stamp%1000===0?seenMs:Math.max(seenMs,stamp+racyMilliseconds)});
 releaseBlob(replica,path,entry.sha256!);
 if(merged!==undefined)await installMerged(replica,path,target,merged,entry,here!);
 return "applied";
}

export const wanted=new WeakMap<ReplicaV1,Map<string,string>>(),announced=new WeakMap<ReplicaV1,string>(),offered=new WeakMap<ReplicaV1,Map<string,number>>(),offerPauseMilliseconds=300_000;

const gitWant=(path:string):boolean=>path.startsWith(".git/");
const wantRotation=new WeakMap<ReplicaV1,{source:number;git:number}>();

/** 🙋️ Notes that `path` waits for the blob `sha256`: at most `Wants.queueLimit` hashes are held, a source want displaces the oldest Git want when the queue is full, and a Git want never replaces the path of a source want that waits for the same hash.
 * @see ../🩹️blobs/🧬️schema/🔣️.json */
export function wantBlob(replica:ReplicaV1,path:string,sha256:string):void{
 let held=wanted.get(replica);
 if(held===undefined){held=new Map();wanted.set(replica,held);}
 const known=held.get(sha256);
 if(known!==undefined){if(!gitWant(known)&&gitWant(path))return;held.set(sha256,path);return;}
 if(held.size>=wantsQueueLimitV1){
  if(gitWant(path))return;
  const victim=[...held].find(([,held_path])=>gitWant(held_path));
  if(victim===undefined)return;
  held.delete(victim[0]);
 }
 held.set(sha256,path);
}

const takeRotating=<T>(items:readonly T[],cursor:number,limit:number):{taken:T[];cursor:number}=>{
 const count=Math.min(items.length,limit);
 if(count===0)return {taken:[],cursor:0};
 const taken:T[]=[];
 for(let n=0;n<count;n++)taken.push(items[(cursor+n)%items.length]!);
 return {taken,cursor:(cursor+count)%items.length};
};

/** 🎡️ The wants of this round, at most `wantsLimitV1`: the source wants first, rotating through them over the rounds, the rest of the record rotating through the Git wants, so every want is announced within bounded rounds. */
function announcement(replica:ReplicaV1):{sha256:string;path:string}[]{
 const all=[...(wanted.get(replica)??new Map<string,string>())].sort((left,right)=>left[0]<right[0]?-1:left[0]>right[0]?1:0).map(([sha256,path])=>({sha256,path}));
 if(all.length<=wantsLimitV1)return all;
 const state=wantRotation.get(replica)??{source:0,git:0};
 const sources=all.filter(want=>!gitWant(want.path)),gits=all.filter(want=>gitWant(want.path));
 const first=takeRotating(sources,state.source,wantsLimitV1),second=takeRotating(gits,state.git,wantsLimitV1-first.taken.length);
 wantRotation.set(replica,{source:first.cursor,git:second.cursor});
 return [...first.taken,...second.taken];
}

function releaseBlob(replica:ReplicaV1,path:string,sha256:string):void{
 stranded.get(replica)?.delete(path);
 if(wanted.get(replica)?.delete(sha256)===true)resolved(replica,`blob-wanted:${path}`);
}

/** 🩹️ The heads whose blob this replica could not read: path to the hlc and hash of the head and the time it was first missed (`rejudgeStrandedV1` judges them again once the want stayed unanswered past the bound). */
export const stranded=new WeakMap<ReplicaV1,Map<string,Readonly<{hlc:string;sha256:string;since:number}>>>();

function strand(replica:ReplicaV1,path:string,hlc:string,sha256:string):void{
 let held=stranded.get(replica);
 if(held===undefined){held=new Map();stranded.set(replica,held);}
 const known=held.get(path);
 if(known?.hlc!==hlc||known.sha256!==sha256)held.set(path,{hlc,sha256,since:replica.settings.now()});
}

/** 🩹️ Lets go of the head of `path` that nobody can supply: its miss and its want end (the entry that replaced it is applied or queued on its own). */
export function abandonBlob(replica:ReplicaV1,path:string):void{
 const row=stranded.get(replica)?.get(path);
 if(row===undefined)return;
 stranded.get(replica)!.delete(path);
 if(wanted.get(replica)?.delete(row.sha256)===true)resolved(replica,`blob-wanted:${path}`);
}

/** 🔍️ For each content hash, the id of the applied, unmodified-looking file of this machine that the manifest entry describes (the lowest such id); a hash this machine holds no live copy of is absent. All hashes share one allocation-free pass over the manifest (`CompactTableV1.holdersOf`). */
export function holdersOfV1(replica:ReplicaV1,shas:Iterable<string>):Map<string,number>{
 const {manifest,files,queue,book}=replica;
 return manifest.holdersOf(shas,id=>files.live(id)&&files.operationAt(id)==="put"&&files.sameHlcAs(manifest,id)&&!queue.hasId(id)&&!indexRealmV1(book.name(id)));
}

/** 🫗️ Looks after unreadable blobs: announces the blobs this machine cannot read (missing, or not hashing to their name; at most 64) in `origins/<origin>/wants.json` of the store whenever they change, and puts back every blob that another origin announces and that this machine still holds as a live, applied file whose bytes hash to the blob name (the store copy is replaced through a staged copy and a rename; a holder whose file changed writes nothing). A hash is paid once per blob and five minutes. Returns how many wants this machine announces and how many blobs it repaired. */
export async function tendBlobsV1(replica:ReplicaV1,signal?:AbortSignal):Promise<Readonly<{announced:number;repaired:number}>>{
 const {storeRoot,originId}=replica.settings,mine=announcement(replica),signature=JSON.stringify(mine);
 if(signature!==(announced.get(replica)??"[]")){
  await writeWantsV1(storeRoot,{version:1,originId,wallMs:replica.settings.now(),wants:mine});
  announced.set(replica,signature);
 }
 let repaired=0,pauses=offered.get(replica);
 if(pauses===undefined){pauses=new Map();offered.set(replica,pauses);}
 const others=await readOthersWantsV1(storeRoot,originId),asked=replica.settings.now(),open=new Set<string>();
 for(const record of others)for(const want of record.wants){const until=pauses.get(want.sha256);if(until===undefined||asked>=until)open.add(want.sha256);}
 const holders=open.size===0?new Map<string,number>():holdersOfV1(replica,open);
 for(const record of others){
  for(const want of record.wants){
   signal?.throwIfAborted();
   const now=replica.settings.now(),until=pauses.get(want.sha256);
   if(until!==undefined&&now<until)continue;
   const id=holders.get(want.sha256);
   if(id===undefined)continue;
   const path=replica.book.name(id);
   if(pauses.size>=4096)pauses.clear();
   pauses.set(want.sha256,now+offerPauseMilliseconds);
   const outcome=await repairBlobV1(storeRoot,originId,want.sha256,absolute(replica.settings.worktree,path)).catch(()=>"unstable" as const);
   if(outcome==="repaired"){repaired++;replica.say({event:"blob-repaired",path,reason:want.sha256});}
  }
 }
 return {announced:mine.length,repaired};
}
