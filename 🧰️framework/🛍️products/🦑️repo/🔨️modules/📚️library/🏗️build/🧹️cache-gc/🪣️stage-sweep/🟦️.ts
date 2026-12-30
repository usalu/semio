import {closeSync,constants,existsSync,fsyncSync,lstatSync,mkdirSync,openSync,readFileSync,readdirSync,realpathSync,renameSync,rmSync,statSync,writeFileSync,writeSync} from "node:fs";
import {copyFile,lstat,open,readdir,readFile,readlink,rename as renameAsync,rm,writeFile} from "node:fs/promises";
import {spawn} from "node:child_process";
import {createHash,randomBytes} from "node:crypto";
import {basename,dirname,join,resolve,sep} from "node:path";
import {agentSessionRegistryRootV1,agentSessionStoreV1,listAgentSessionsV1,type AgentSessionV1} from "../../../../../../../🔨️modules/🏃️process/🪪️agent-sessions/🟦️.ts";
import {preparePersistentPhysicalLockV1} from "../../../../../../../🔨️modules/🏃️process/🔒️leases/📁️physical/🟦️.ts";
import {stageOverlayNameV1} from "../../🚉️land/🎭️stage-run/🏷️identity/🟦️.ts";
import {landOverlayBaseV1} from "../../🚉️land/🏠️overlay-base/🟦️.ts";
import {hostCapacityDirectoryV1,modified as modifiedAt,names as records} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📖️status/🟦️.ts";
import {landCheckoutGoneV1,landCheckoutIdentityV1,readLandCheckoutRecordV1} from "../../🚉️land/🏷️checkout/🟦️.ts";
import {landOverlayMarkerV1} from "../../🚉️land/🪟️overlay/🟦️.ts";
import {cacheMountPointsV1,cacheRunnerPortsV1,removeCacheTreeV1} from "../🏃️runner/🟦️.ts";
import {nativeFreeSpaceSyncV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";
import {CACHE_RUNTIME_V1,cacheHomeDirectoryV1,cacheLedgerV1} from "../../../⚡️caching/💾️storage/🧾️ledger/🟦️.ts";
import stageSchema from "../../🚉️land/🎭️stage-run/🧬️schema/🔣️.json" with {type:"json"};
import syncSchema from "../../🚉️land/🎭️stage-run/🔁️change-sync/🧬️schema/🔣️.json" with {type:"json"};
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const protocol=stageSchema.definitions.Protocol.const,manifestSuffix=syncSchema.definitions.Policy.const.manifestSuffix;
const escape=(text:string):string=>text.replace(/[.*+?^${}()|[\]\\]/gu,"\\$&");

/** 📜️ The declared rules of the removal of stage overlays, with the reasons of its numbers.
 * @see ./🧬️schema/🔣️.json */
export const STAGE_SWEEP_POLICY_V1=Object.freeze({...schema.definitions.Policy.const});

/** 🪣️ What names a stage overlay and the files that belong to it: the folder `st-<lane>-<6 hex>`, beside it its writer lock, its sync manifest and the `.real` folder set aside during a run, and the trash folder of a released one.
 * @see ../../🚉️land/🎭️stage-run/🧬️schema/🔣️.json
 * @see ../../🚉️land/🎭️stage-run/🔁️change-sync/🧬️schema/🔣️.json */
export const STAGE_SWEEP_V1=Object.freeze({
 prefix:protocol.prefix,
 folder:new RegExp("^"+escape(protocol.prefix)+"[A-Za-z0-9._-]+-[0-9a-f]{"+protocol.hashCharacters+"}$","u"),
 trash:new RegExp("^"+escape(STAGE_SWEEP_POLICY_V1.trashPrefix)+"[0-9a-f]{"+STAGE_SWEEP_POLICY_V1.trashCharacters+"}$|"+STAGE_SWEEP_POLICY_V1.slotTrash,"u"),
 sidecars:Object.freeze([protocol.writerLockSuffix,manifestSuffix,protocol.realSuffix]),
 hashCharacters:protocol.hashCharacters,
});

/** 🔎️ Whether a directory entry is the folder of a stage overlay (its lock, manifest and `.real` files are not). */
export const stageFolderV1=(name:string):boolean=>STAGE_SWEEP_V1.folder.test(name)&&!STAGE_SWEEP_V1.sidecars.some(suffix=>name.endsWith(suffix));

/** 🗃️ What a folder of an overlay base is to the collection: an overlay, trash of this collection, of the pool of kept overlays or of a landing slot, an unknown folder that looks like trash, or none of its business, as the pool and its side files. */
export const stageEntryV1=(name:string):"overlay"|"trash"|"unknown"|"ignored"=>stageFolderV1(name)?"overlay":STAGE_SWEEP_V1.trash.test(name)?"trash":name.startsWith(STAGE_SWEEP_POLICY_V1.unknownPrefix)?"unknown":"ignored";

/** 🏷️ The lane label inside a stage folder name: `st-agent-1-ab12cd` is `agent-1`. */
export const stageLabelV1=(name:string):string=>name.slice(STAGE_SWEEP_V1.prefix.length,-(STAGE_SWEEP_V1.hashCharacters+1));

/** 🏷️ The labels a session owns: the lane of a stage is cut to the same letters, digits and `._-` and the same length as the label of its folder, so a session owns the stages whose lane starts with its id, its agent or its cargo lane. */
export const stageLabelsOfSessionV1=(session:Pick<AgentSessionV1,"id"|"agent"|"resources">):ReadonlySet<string>=>new Set([session.id,session.agent.id,session.resources.cargo.lane].map(lane=>stageLabelV1(stageOverlayNameV1("",lane))));

/** 🔐️ Whether the writer lock of a stage is held by a live process: the lock file is taken without waiting and given back at once; a file that cannot be opened counts as held, and a stage without a lock file is free.
 * @see ../../../../../../../🔨️modules/🏃️process/🔒️leases/📁️physical/🟦️.ts */
export function cacheStageLockHeldV1(lock:string):boolean{
 try{statSync(lock);}catch(error){return (error as NodeJS.ErrnoException).code!=="ENOENT";}
 let writer;try{writer=preparePersistentPhysicalLockV1(lock);}catch{return true;}
 try{return !writer.tryLock("exclusive");}catch{return true;}finally{writer.close();}
}

/** 👥️ The labels of the stages whose agent session is not gone, over every checkout of the registry. A registry that cannot be read names nobody, so the lock and the quiet time alone protect a stage. */
export function cacheLiveStageOwnersV1(registry:string=agentSessionRegistryRootV1(),alive?:(pid:number)=>boolean,now?:number):ReadonlySet<string>{
 const owners=new Set<string>();
 let worktrees:string[];try{worktrees=readdirSync(registry,{withFileTypes:true}).filter(entry=>entry.isDirectory()&&/^[0-9a-f]{12}$/u.test(entry.name)).map(entry=>entry.name);}catch{return owners;}
 for(const worktree of worktrees)for(const row of listAgentSessionsV1(agentSessionStoreV1(registry,worktree),{...alive===undefined?{}:{alive},...now===undefined?{}:{now}}))if(row.state!=="gone")for(const label of stageLabelsOfSessionV1(row.session))owners.add(label);
 return owners;
}

const modified=(path:string):number|undefined=>lstatSync(path,{throwIfNoEntry:false})?.mtimeMs;
const newest=(paths:readonly string[]):number|undefined=>{const times=paths.map(modified).filter(time=>time!==undefined);return times.length?Math.max(...times):undefined;};
const runTraces=(stage:string):readonly string[]=>[join(stage,landOverlayMarkerV1),stage+manifestSuffix];

/** ⏱️ When a stage overlay was last used: the newest time of its marker, sync manifest and writer lock, of its folder only when it has none of them; never a walk of the tree. */
export const stageLastUseV1=(stage:string):number=>newest([...runTraces(stage),stage+protocol.writerLockSuffix])??modified(stage)??0;

/** 🧾️ What the decision knows of one overlay. */
export type StageRowV1=Readonly<{name:string;ageMs:number;lockHeld:boolean;ownerAlive:boolean;stageExists:boolean;mounted:boolean}>;

/** #️⃣ Every folder that may be a stage (down to the declared depth below the stage root) by the six hex digits the name of its overlay carries: the hash of its absolute path.
 * @see ../../🚉️land/🎭️stage-run/🏷️identity/🟦️.ts stageOverlayNameV1 */
export function stageNamedFoldersV1(root:string,depth:number=STAGE_SWEEP_POLICY_V1.stageDepth):ReadonlyMap<string,string>{
 const folders=new Map<string,string>();
 const visit=(folder:string,left:number):void=>{
  let names:string[];try{names=readdirSync(folder,{withFileTypes:true}).filter(entry=>entry.isDirectory()||entry.isSymbolicLink()).map(entry=>entry.name);}catch(error){if(["ENOENT","ENOTDIR"].includes((error as NodeJS.ErrnoException).code!))return;throw error;}
  for(const name of names){
   let path:string;try{path=realpathSync(join(folder,name));}catch{continue;}
   folders.set(stageOverlayNameV1(path,"").slice(-STAGE_SWEEP_V1.hashCharacters),path);
   if(left>1)visit(path,left-1);
  }
 };
 visit(root,depth);
 return folders;
}

/** 🗃️ Which of the git blob ids the object store of a checkout holds; a checkout git cannot read holds none. Read-only.
 * @see https://git-scm.com/docs/git-cat-file */
export function stageRecordedBlobsV1(root:string,ids:readonly string[],signal?:AbortSignal):Promise<ReadonlySet<string>>{
 return new Promise(accept=>{
  const chunks:Buffer[]=[];
  const child=spawn("git",["cat-file","--batch-check"],{cwd:root,stdio:["pipe","pipe","ignore"],windowsHide:true,...signal?{signal}:{}});
  child.stdout.on("data",(chunk:Buffer)=>{chunks.push(chunk);});
  child.on("error",()=>accept(new Set()));
  child.on("close",code=>accept(new Set(code===0?Buffer.concat(chunks).toString("utf8").split("\n").map(line=>line.split(" ")).filter(parts=>parts[1]==="blob").map(parts=>parts[0]!):[])));
  child.stdin.on("error",()=>{});
  child.stdin.end(ids.join("\n")+"\n");
 });
}

/** 🪪️ The checkout whose overlays a base holds, `undefined` when its record is missing or names a root that is gone.
 * @see ../../🚉️land/🏷️checkout/🟦️.ts */
export function stageLiveRootV1(base:string):string|undefined{
 const record=readLandCheckoutRecordV1(base);
 return record===null||landCheckoutGoneV1(record,landCheckoutIdentityV1(record.root))?undefined:record.root;
}

/** 🔍️ A file of an overlay (`aside`: of its set-aside folder) that neither the live tree, the staged content nor the object store holds, or that cannot be compared. */
export type StageDifferenceV1=Readonly<{path:string;aside:boolean;kind:"after-sync"|"unproven"|"incomparable"}>;
/** 🔗️ A link that leads out of the overlay and is no link of the live tree, or a special file; neither is ever followed. */
export type StageLinkV1=Readonly<{path:string;aside:boolean;target:string;kind:"link"|"special"}>;
/** 🔌️ What a comparison of one overlay with its source needs; without a live tree nothing can be compared. */
export type StageVerifyV1=Readonly<{live:string|undefined;staged?:string|undefined;signal:AbortSignal;limits?:Partial<StageCompareLimitsV1>;recorded?:typeof stageRecordedBlobsV1;progress?(files:number):unknown}>;

const derivedNames:ReadonlySet<string>=new Set(protocol.mirrorSkip);

/** 🕰️ What the metadata of a file of an overlay says against the base file of the same path: `foreign` when the base has no such file or one of another size; `untouched` when size and modification time are the base file's and its change time is not after the last refresh `at`; else only the content can tell (`compare`), as for a time that cannot be read.
 * @see ./🧪️tests/🧫️fixtures/🔣️.json */
export function stageStandingV1(mine:Readonly<{size:number;mtimeMs:number;ctimeMs:number}>,base:Readonly<{size:number;mtimeMs:number}>|undefined,at:number|undefined):"untouched"|"compare"|"foreign"{
 if(base===undefined||base.size!==mine.size)return "foreign";
 return at!==undefined&&Math.abs(base.mtimeMs-mine.mtimeMs)<STAGE_SWEEP_POLICY_V1.equalTimeToleranceMs&&mine.ctimeMs<=at+STAGE_SWEEP_POLICY_V1.untouchedToleranceMs?"untouched":"compare";
}

/** ⚖️ What the comparison of one overlay may cost: files read, their bytes and the time from the first read. */
export type StageCompareLimitsV1=Readonly<{files:number;bytes:number;milliseconds:number}>;
/** ⌛️ A comparison that reached a bound after `compared` files: nothing is proven, so the overlay stays. */
export class StageCompareLimitV1 extends Error{
 readonly compared:number;
 constructor(compared:number){super("stage-comparison-unfinished");this.compared=compared;}
}

const syncedAt=(stage:string):number|undefined=>{try{const at=(JSON.parse(readFileSync(stage+manifestSuffix,"utf8")) as {at?:unknown}).at;return typeof at==="number"?at:undefined;}catch{return undefined;}};

/** 🔄️ The last refresh of an overlay: the `at` of its sync record, without one the time of its marker, `undefined` without both. */
export const stageRefreshedV1=(stage:string):number|undefined=>syncedAt(stage)??modified(join(stage,landOverlayMarkerV1));

/** 💤️ Where the memory of a comparison that reached a bound lies: in the rescue area, one small file per overlay. Losing it costs one more comparison. */
export const stageDeferralFileV1=(root:string,stage:string):string=>join(root,basename(dirname(stage))+"."+basename(stage)+".uncompared.json");

/** ⏸️ Until when an overlay whose comparison reached a bound is not compared again: `compareRetryMilliseconds` after it, unless its last refresh changed since; `undefined` when it is due or the memory is missing, damaged or from the future. The memory can only keep an overlay, never remove one. */
export function stageDeferredUntilV1(file:string,refreshed:number|undefined,nowMs:number):number|undefined{
 try{
  const memory=JSON.parse(readFileSync(file,"utf8")) as {at?:unknown;refreshed?:unknown};
  if(typeof memory.at!=="number"||memory.at>nowMs||memory.refreshed!==(refreshed??null))return undefined;
  const until=memory.at+STAGE_SWEEP_POLICY_V1.compareRetryMilliseconds;
  return nowMs<until?until:undefined;
 }catch{return undefined;}
}

/** 🔍️ Compares every file of an overlay and of its set-aside folder with the live file of the same path, in cancellable batches and without following links: only a file `stageStandingV1` calls untouched is not read; any other is safe when its bytes equal the live file's or those its stage folder holds for that path, or when the object store holds them; the others are returned with the number of files read. The last refresh is the `at` of the sync record, without one the time of the overlay marker. Reaching a bound throws `StageCompareLimitV1`.
 * @see ./🧪️tests/🟦️.ts */
export async function stageDifferencesV1(stage:string,request:StageVerifyV1):Promise<Readonly<{files:readonly StageDifferenceV1[];links:readonly StageLinkV1[];compared:number}>>{
 const{live,staged,signal}=request,{derived}=STAGE_SWEEP_POLICY_V1,at=stageRefreshedV1(stage),limits={files:STAGE_SWEEP_POLICY_V1.compareFilesMax,bytes:STAGE_SWEEP_POLICY_V1.compareBytesMax,milliseconds:STAGE_SWEEP_POLICY_V1.compareMillisecondsMax,...request.limits},files:StageDifferenceV1[]=[],links:StageLinkV1[]=[],synced=modified(stage+manifestSuffix)??newest([join(stage,landOverlayMarkerV1),stage+protocol.writerLockSuffix])??0;
 let seen=0,compared=0,read=0,deadline:number|undefined;
 const spend=(bytes:number):void=>{
  deadline??=performance.now()+limits.milliseconds;
  if(compared>=limits.files||read+bytes>limits.bytes||performance.now()>=deadline)throw new StageCompareLimitV1(compared);
  compared++;read+=bytes;
 };
 const foreign=async(root:string,relative:string):Promise<Readonly<{path:string;id?:string;at:number}>|undefined>=>{
  const path=join(root,relative);let changed=Infinity;
  try{
   const mine=await lstat(path);changed=mine.mtimeMs;
   const theirs=live===undefined?undefined:await lstat(join(live,relative)).catch(error=>{if(["ENOENT","ENOTDIR"].includes((error as NodeJS.ErrnoException).code!))return undefined;throw error;});
   const standing=stageStandingV1(mine,theirs?.isFile()?theirs:undefined,at);
   if(standing==="untouched")return undefined;
   spend(mine.size);
   const bytes=await readFile(path);
   if(standing==="compare"&&bytes.equals(await readFile(join(live!,relative))))return undefined;
   if(staged!==undefined&&(await readFile(join(staged,"tree",relative)).catch(()=>undefined))?.equals(bytes))return undefined;
   return {path:relative,id:createHash("sha1").update("blob "+bytes.length+"\0").update(bytes).digest("hex"),at:changed};
  }catch(error){if(error instanceof StageCompareLimitV1)throw error;return {path:relative,at:changed};}
 };
 const link=async(root:string,relative:string,special:boolean):Promise<Omit<StageLinkV1,"aside">|undefined>=>{
  if(special)return {path:relative,target:"",kind:"special"};
  const target=await readlink(join(root,relative)),to=resolve(dirname(join(root,relative)),target);
  if(live!==undefined&&(to===live||to.startsWith(live+sep)||await readlink(join(live,relative)).catch(()=>undefined)===target))return undefined;
  return {path:relative,target,kind:"link"};
 };
 for(const[root,aside]of [[stage,false],[stage+protocol.realSuffix,true]] as const){
  const folders=[""];
  while(folders.length){
   signal.throwIfAborted();
   const folder=folders.pop()!,found:string[]=[];
   const members=await readdir(join(root,folder),{withFileTypes:true}).catch(error=>{if((error as NodeJS.ErrnoException).code==="ENOENT")return [];throw error;});
   for(const member of members){
    const relative=folder?folder+"/"+member.name:member.name;
    if(derived.includes(relative)||derived.includes(member.name)&&!member.isDirectory()||derivedNames.has(member.name))continue;
    if(member.isDirectory())folders.push(relative);else if(member.isFile())found.push(relative);
    else{const row=await link(root,relative,!member.isSymbolicLink());if(row)links.push({...row,aside});}
   }
   for(let index=0;index<found.length;index+=CACHE_RUNTIME_V1.removeBatch){
    signal.throwIfAborted();
    const batch=found.slice(index,index+CACHE_RUNTIME_V1.removeBatch),rows=(await Promise.all(batch.map(file=>foreign(root,file)))).filter(row=>row!==undefined);
    seen+=batch.length;await request.progress?.(seen);
    if(!rows.length)continue;
    const clock=deadline===undefined?undefined:AbortSignal.timeout(Math.max(0,Math.ceil(deadline-performance.now())));
    const held:ReadonlySet<string>=live===undefined?new Set():await(request.recorded??stageRecordedBlobsV1)(live,rows.flatMap(row=>row.id??[]),clock?AbortSignal.any([signal,clock]):signal);
    signal.throwIfAborted();
    if(clock?.aborted)throw new StageCompareLimitV1(compared);
    for(const row of rows)if(row.id===undefined||!held.has(row.id))files.push({path:row.path,aside,kind:row.id===undefined||live===undefined?"incomparable":row.at>synced?"after-sync":"unproven"});
   }
  }
 }
 return {files:files.sort((left,right)=>left.path<right.path?-1:1),links,compared};
}

/** 🛟️ Where rescued files go and what may be spent on them; the copy is replaceable. */
export type StageRescueTargetV1=Readonly<{root:string;budgetBytes:number;freeBytes?:(path:string)=>number|undefined;reserveBytes?:number;copy?:(from:string,to:string)=>Promise<void>}>;
/** 🔢️ How many files were rescued for which reason. */
export const stageReasonsV1=(files:readonly Readonly<{kind:StageDifferenceV1["kind"]}>[]):Readonly<Record<StageDifferenceV1["kind"],number>>=>files.reduce((counts,file)=>({...counts,[file.kind]:counts[file.kind]+1}),{"after-sync":0,unproven:0,incomparable:0});
/** 🧾️ The outcome of a rescue: the folder that holds verified copies and their record, or why there is none. */
export type StageRescueV1=Readonly<{folder:string}|{failed:"budget"|"disk"|"copy";message:string}>;

const digest=async(path:string):Promise<Readonly<{sha256:string;bytes:number}>>=>{const bytes=await readFile(path);return {sha256:createHash("sha256").update(bytes).digest("hex"),bytes:bytes.length};};
const settle=async(path:string):Promise<void>=>{const file=await open(path,"r+");try{await file.sync();}finally{await file.close();}};
const treeBytes=async(folder:string,signal:AbortSignal):Promise<number>=>{
 let total=0;
 for(const member of await readdir(folder,{withFileTypes:true}).catch(error=>{if((error as NodeJS.ErrnoException).code==="ENOENT")return [];throw error;})){
  signal.throwIfAborted();
  total+=member.isDirectory()?await treeBytes(join(folder,member.name),signal):(await lstat(join(folder,member.name))).size;
 }
 return total;
};
const stored=(row:Readonly<{path:string;aside:boolean}>):string=>(row.aside?"a/":"f/")+row.path;

/** 🛟️ Copies the files an overlay alone holds into a new rescue folder, verifies every copy and writes the record (stage, origin, time, reason, digests, links) last; an earlier complete rescue of the same content is verified and used again. A failure removes only the unfinished folder of this call.
 * @see ./🧬️schema/🔣️.json */
export async function rescueStageFilesV1(stage:string,found:Readonly<{files:readonly StageDifferenceV1[];links:readonly StageLinkV1[]}>,target:StageRescueTargetV1,signal:AbortSignal,live:string|undefined,now:number):Promise<StageRescueV1>{
 let files:(StageDifferenceV1&{sha256:string;bytes:number})[];
 try{
  files=[];
  for(const file of found.files){signal.throwIfAborted();files.push({...file,...await digest(join(file.aside?stage+protocol.realSuffix:stage,file.path))});}
 }catch(error){signal.throwIfAborted();return {failed:"copy",message:String((error as Error).message??error)};}
 const content=(rows:readonly Readonly<{path:string;aside:boolean;sha256:string}>[],links:readonly StageLinkV1[]):string=>JSON.stringify([rows.map(row=>stored(row)+" "+row.sha256).sort(),links.map(row=>stored(row)+" "+row.target).sort()]),wanted=content(files,found.links);
 const holds=async(folder:string):Promise<boolean>=>{try{for(const file of files)if((await digest(join(folder,stored(file)))).sha256!==file.sha256)return false;return true;}catch{return false;}};
 for(const name of entries(target.root,()=>true)){
  const folder=join(target.root,name);let record;try{record=JSON.parse(await readFile(join(folder,"record.json"),"utf8"));}catch{continue;}
  if(record.from===stage&&content(record.files,record.links)===wanted&&await holds(folder))return {folder};
 }
 const needed=files.reduce((sum,file)=>sum+file.bytes,0);
 if(await treeBytes(target.root,signal)+needed>target.budgetBytes)return {failed:"budget",message:target.root};
 mkdirSync(target.root,{recursive:true});
 const free=(target.freeBytes??(path=>nativeFreeSpaceSyncV1(path)?.availableBytes))(target.root);
 if(free!==undefined&&free<needed+(target.reserveBytes??STAGE_SWEEP_POLICY_V1.rescueReserveBytes))return {failed:"disk",message:String(free)};
 const folder=join(target.root,randomBytes(3).toString("hex"));
 let complete=false;
 try{
  mkdirSync(folder);
  for(const file of files){
   signal.throwIfAborted();
   const to=join(folder,stored(file));mkdirSync(dirname(to),{recursive:true});
   await(target.copy??((from,into)=>copyFile(from,into,constants.COPYFILE_FICLONE)))(join(file.aside?stage+protocol.realSuffix:stage,file.path),to);
   await settle(to);
   if((await digest(to)).sha256!==file.sha256)throw Error("copy differs: "+file.path);
  }
  const record=join(folder,"record.json");
  await writeFile(record+".part",JSON.stringify({version:1,stage:stage.split(sep).at(-1),from:stage,live:live??null,at:new Date(now).toISOString(),why:{en:schema.definitions.Texts.const.en.why,de:schema.definitions.Texts.const.de.why},reasons:stageReasonsV1(files),files,links:found.links},undefined,1)+"\n");
  await settle(record+".part");await renameAsync(record+".part",record);
  complete=true;
  return {folder};
 }catch(error){signal.throwIfAborted();return {failed:"copy",message:String((error as Error).message??error)};}
 finally{if(!complete)await rm(folder,{recursive:true,force:true});}
}

/** 🏁️ How one release ended. */
export type StageReleaseV1=Readonly<{outcome:"detached";trash:readonly string[];rescued?:string}|{outcome:"changed"}|{outcome:"uncompared";compared:number}|{outcome:"unrecorded";compared:number}|{outcome:"unrescued";reason:"budget"|"disk"|"copy";message:string;compared:number}>;

/** 🔐️ Takes one overlay out of use under its writer lock: nothing happens when a run holds it or used it since it was chosen. Files it alone holds are rescued, then `record` must succeed, then the marker goes, the sync manifest, and the set-aside folder and the overlay are renamed to trash names. */
export async function releaseStageOverlayV1(stage:string,usedAtMs:number,request:StageVerifyV1&Readonly<{rescue(found:Readonly<{files:readonly StageDifferenceV1[];links:readonly StageLinkV1[]}>):Promise<StageRescueV1>;record(compared:number):boolean;rename?:(from:string,to:string)=>void}>):Promise<StageReleaseV1>{
 if(stageLastUseV1(stage)>usedAtMs)return {outcome:"changed"};
 const lock=stage+protocol.writerLockSuffix,writer=preparePersistentPhysicalLockV1(lock),windows=process.platform==="win32";
 let gone=false;
 try{
  if(!writer.tryLock("exclusive"))return {outcome:"changed"};
  writer.verify();
  if((newest(runTraces(stage))??0)>usedAtMs)return {outcome:"changed"};
  let found;try{found=await stageDifferencesV1(stage,request);}catch(error){if(error instanceof StageCompareLimitV1)return {outcome:"uncompared",compared:error.compared};throw error;}
  let rescued:string|undefined;
  if(found.files.length||found.links.length){
   const rescue=await request.rescue(found);
   if("failed" in rescue)return {outcome:"unrescued",reason:rescue.failed,message:rescue.message,compared:found.compared};
   rescued=rescue.folder;
  }
  request.signal.throwIfAborted();
  writer.verify();
  if(!request.record(found.compared))return {outcome:"unrecorded",compared:found.compared};
  for(const path of runTraces(stage))rmSync(path,{force:true});
  const trash:string[]=[];
  for(const path of [stage+protocol.realSuffix,stage])if(lstatSync(path,{throwIfNoEntry:false})!==undefined){
   const to=join(dirname(stage),STAGE_SWEEP_POLICY_V1.trashPrefix+randomBytes(STAGE_SWEEP_POLICY_V1.trashCharacters/2).toString("hex"));
   (request.rename??renameSync)(path,to);trash.push(to);
  }
  gone=true;
  if(!windows)rmSync(lock,{force:true});
  return {outcome:"detached",trash,...rescued?{rescued}:{}};
 }finally{writer.close();if(gone&&windows)try{rmSync(lock,{force:true});}catch{}}
}

/** 🚨️ The order of a disk emergency over one base folder: trash (ours and the pool's), then overlays whose stage folder is gone, then those whose stage folder exists, each oldest first; the newest, held, owned, mounted and quiet ones and everything that is no stage overlay stay. Pure and language-agnostic.
 * @see ./🧪️tests/🧫️fixtures/🔣️.json */
export function planStageEmergencyV1(rows:readonly StageRowV1[],trash:readonly string[],limits:Readonly<{recent:number;quietMs:number}>):Readonly<{order:readonly string[];kept:Readonly<Record<string,"lock"|"session"|"mount"|"quiet"|"recent">>}>{
 const overlays=rows.filter(row=>stageFolderV1(row.name)).sort((left,right)=>left.ageMs-right.ageMs||(left.name<right.name?-1:1)),kept:Record<string,"lock"|"session"|"mount"|"quiet"|"recent">={};
 overlays.forEach((row,index)=>{const reason=row.lockHeld?"lock":row.ownerAlive?"session":row.mounted?"mount":row.ageMs<limits.quietMs?"quiet":index<limits.recent?"recent":undefined;if(reason)kept[row.name]=reason;});
 const free=overlays.filter(row=>kept[row.name]===undefined).sort((left,right)=>Number(left.stageExists)-Number(right.stageExists)||right.ageMs-left.ageMs||(left.name<right.name?-1:1));
 return {order:[...trash.filter(name=>STAGE_SWEEP_V1.trash.test(name)).sort(),...free.map(row=>row.name)],kept};
}

/** 🎛️ What one disk emergency over one base folder needs; `enough` ends it. */
export type StageEmergencyV1=StageRemovalOptionsV1&Readonly<{quietMs:number;recent:number;enough?:()=>boolean}>;

/** 🗣️ One text of the removal with its values. */
export const stageSweepTextV1=(language:"en"|"de",key:keyof typeof schema.definitions.Texts.const.en,values:Readonly<Record<string,string|number>>={}):string=>Object.entries(values).reduce((text,[name,value])=>text.replaceAll("{"+name+"}",String(value)),schema.definitions.Texts.const[language][key] as string);

const entries=(base:string,matches:(name:string)=>boolean):readonly string[]=>{try{return readdirSync(base,{withFileTypes:true}).filter(entry=>entry.isDirectory()&&matches(entry.name)).map(entry=>entry.name).sort();}catch{return [];}};

/** 🔐️ The one cleaner of an overlay base: every path that removes something below a base holds this writer lock while it does, `undefined` while another one has it. The lock file lies in the rescue area, outside every base, and the kernel frees it when the process ends.
 * @see ../../../../../../../🔨️modules/🏃️process/🔒️leases/📁️physical/🟦️.ts */
export function stageCleanerLockV1(base:string,root:string=stageRescueRootV1(dirname(base))):(()=>void)|undefined{
 const writer=preparePersistentPhysicalLockV1(join(root,basename(base)+".clean.lock"));
 try{if(writer.tryLock("exclusive"))return writer.close;}catch(error){writer.close();throw error;}
 writer.close();
 return undefined;
}

/** 🛟️ The rescue area below a host root of overlay bases. */
export const stageRescueRootV1=(host:string):string=>join(host,...cacheLedgerV1().areas.find(row=>row.id===STAGE_SWEEP_POLICY_V1.rescueArea)!.directory!.split("/"));

/** 🗂️ The overlay base folders of this machine: one per checkout below `~/.l`, and the base of this checkout where it lies elsewhere.
 * @see ../../🚉️land/🏠️overlay-base/🟦️.ts */
export function stageOverlayBasesV1(workspace:string,environment:NodeJS.ProcessEnv=process.env,root:string=join(cacheHomeDirectoryV1(),".l"),own:string=landOverlayBaseV1(workspace,environment)):readonly string[]{
 let names:string[]=[];try{names=readdirSync(root,{withFileTypes:true}).filter(entry=>entry.isDirectory()&&/^[0-9a-f]{4}$/u.test(entry.name)).map(entry=>join(root,entry.name));}catch{}
 return [...new Set([...names,...existsSync(own)?[own]:[]])].sort();
}

/** 🚮️ The set-aside folders and files of exactly the known trash names directly below one base. */
export const stageTrashV1=(base:string):readonly string[]=>{try{return readdirSync(base).filter(name=>stageEntryV1(name)==="trash").sort();}catch{return [];}};

/** 🚦️ Whether a request waits at the capacity gate of this machine.
 * @see ../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📖️status/🟦️.ts */
export function stageMachineBusyV1(environment:Readonly<Record<string,string|undefined>>=process.env,now:number=Date.now()):boolean{
 const directory=hostCapacityDirectoryV1(environment);
 try{return records(directory,"queue").some(name=>now-modifiedAt(join(directory,"queue",name))<STAGE_SWEEP_POLICY_V1.trashWaiterFreshMs);}catch{return false;}
}

/** 🎛️ What the idle removal of trash needs; `busy` and the lock root are replaceable. */
export type StageTrashRequestV1=Readonly<{bases:readonly string[];dryRun:boolean;signal?:AbortSignal;write(line:string):void;progress?:(name:string)=>void|Promise<void>;busy?:()=>boolean;lockRoot?:string}>;

/** 🧹️ Removes trash, and nothing but trash, one entry at a time in small cancellable steps, under the cleaner lock of its base; it stops at once when the machine is busy or the caller cancels, and the next run goes on with what is left. Returns how many entries are gone.
 * @see ./🧪️tests/🟦️.ts */
export async function sweepStageTrashV1(request:StageTrashRequestV1):Promise<number>{
 const busy=request.busy??(()=>stageMachineBusyV1()),stop=new AbortController(),signal=request.signal===undefined?stop.signal:AbortSignal.any([request.signal,stop.signal]);
 const step=async(name:string):Promise<void>=>{if(busy())stop.abort();else await request.progress?.(name);};
 const ports=cacheRunnerPortsV1({signal,progress:step,exclusive:async()=>undefined});
 let removed=0;
 for(const base of request.bases){
  if(request.dryRun){for(const name of stageTrashV1(base))request.write(join(base,name));continue;}
  if(!stageTrashV1(base).length)continue;
  const release=stageCleanerLockV1(base,request.lockRoot);
  if(release===undefined)continue;
  try{
   for(const name of stageTrashV1(base)){
    request.signal?.throwIfAborted();
    if(busy())return removed;
    try{await removeCacheTreeV1(join(base,name),ports,"stage-trash:"+join(base,name));}
    catch(error){request.signal?.throwIfAborted();if(stop.signal.aborted)return removed;request.write(String((error as Error).message??error));continue;}
    removed++;request.write(join(base,name));
   }
  }finally{release();}
 }
 return removed;
}

/** 🎛️ What removing the stage overlays of one base folder needs; everything after `progress` is replaceable. */
export type StageRemovalOptionsV1=Readonly<{folder:string;nowMs:number;signal?:AbortSignal;progress?:(name:string)=>void|Promise<void>;write?:(line:string)=>void;mounts?:()=>readonly string[]|Promise<readonly string[]>;owners?:()=>ReadonlySet<string>;stageRoot?:string;live?:(base:string)=>string|undefined;recorded?:typeof stageRecordedBlobsV1;rename?:(from:string,to:string)=>void;rescue?:Partial<StageRescueTargetV1>;limits?:Partial<StageCompareLimitsV1>}>;

/** 🚮️ The one removal of stage overlays, used by every collector: under the writer lock, held from the comparison to the renaming, the overlay is compared, what only it holds is rescued, the record is written and flushed, the marker and sync manifest go (a crash leaves a cold folder) and the folders are renamed to trash names and deleted. A held, owned, mounted or recently used one stays, and so does every one whose rescue or record fails. Each refusal is recorded too.
 * @see ./🧪️tests/🟦️.ts */
export async function stageRemoverV1(options:StageRemovalOptionsV1){
 const{folder}=options,signal=options.signal??new AbortController().signal,policy=STAGE_SWEEP_POLICY_V1,write=options.write??((line:string)=>{process.stderr.write(line+"\n");});
 const both=(key:Parameters<typeof stageSweepTextV1>[1],values:Readonly<Record<string,string|number>>):string=>stageSweepTextV1("en",key,values)+" / "+stageSweepTextV1("de",key,values);
 const area=cacheLedgerV1().areas.find(row=>row.id===policy.rescueArea)!,target:StageRescueTargetV1={root:stageRescueRootV1(dirname(folder)),budgetBytes:(area.budget as Readonly<{bytes:number}>).bytes,...options.rescue};
 const deferred=(language:"en"|"de",name:string,until:number):string=>stageSweepTextV1(language,"deferred",{name:join(folder,name),until:new Date(until).toISOString()});
 const record=(name:string,action:"removing"|"removed"|"refused",reason:string,rescued:object|null=null,compared:number|null=null,until?:number):boolean=>{
  try{
   mkdirSync(target.root,{recursive:true});
   const file=openSync(join(target.root,policy.journal),"a");
   try{writeSync(file,JSON.stringify({at:new Date(options.nowMs).toISOString(),overlay:join(folder,name),action,reason,bytes:null,rescued,compared,...until===undefined?{}:{until:new Date(until).toISOString(),note:{en:deferred("en",name,until),de:deferred("de",name,until)}}})+"\n");fsyncSync(file);}finally{closeSync(file);}
   return true;
  }catch(error){write(both("journal",{message:String((error as Error).message??error)}));return false;}
 };
 const owners=(options.owners??(()=>cacheLiveStageOwnersV1()))(),named=stageNamedFoldersV1(options.stageRoot??join(cacheHomeDirectoryV1(),...policy.stageRoot.split("/"))),mounts=await(options.mounts?.()??cacheMountPointsV1()),live=(options.live??stageLiveRootV1)(folder),ports=cacheRunnerPortsV1({signal,progress:async()=>{},exclusive:async()=>undefined});
 const staged=(name:string):string|undefined=>named.get(name.slice(-STAGE_SWEEP_V1.hashCharacters));
 const usedAt=(name:string):number=>{const stage=join(folder,name);return Math.max(stageLastUseV1(stage),modified(stage)??0,modified(stage+protocol.realSuffix)??0);};
 const mounted=(name:string):boolean=>mounts.some(point=>[join(folder,name),join(folder,name)+protocol.realSuffix].some(path=>point===path||point.startsWith(path+sep)));
 const refuse=(name:string,reason:string,compared:number|null=null,until?:number):false=>{
  record(name,"refused",reason,null,compared,until);
  const later=until===undefined?"":deferred("en",name,until)+" / "+deferred("de",name,until);
  write(reason==="budget"?both("budget",{name:join(folder,name),folder:target.root}):reason==="comparison"?[both("uncompared",{name:join(folder,name),compared:compared??0}),later].filter(Boolean).join(" / "):reason==="comparison-deferred"?later:both("emergency-refused",{name:join(folder,name),reason}));
  return false;
 };
 const remember=(file:string,refreshed:number|undefined):number|undefined=>{
  try{mkdirSync(target.root,{recursive:true});writeFileSync(file,JSON.stringify({version:1,at:options.nowMs,refreshed:refreshed??null}));return options.nowMs+policy.compareRetryMilliseconds;}
  catch(error){write(both("journal",{message:String((error as Error).message??error)}));return undefined;}
 };
 const trash=async(name:string):Promise<void>=>{
  await removeCacheTreeV1(join(folder,name),ports,"stage-overlays:delete "+join(folder,name));
  record(name,"removed","trash");
 };
 const remove=async(name:string,reason:string):Promise<boolean>=>{
  signal.throwIfAborted();
  const stage=join(folder,name),held=owners.has(stageLabelV1(name))?"session":mounted(name)?"mount":cacheStageLockHeldV1(stage+protocol.writerLockSuffix)?"lock":undefined;
  if(held)return refuse(name,held);
  const memory=stageDeferralFileV1(target.root,stage),refreshed=stageRefreshedV1(stage),until=stageDeferredUntilV1(memory,refreshed,options.nowMs);
  if(until!==undefined)return refuse(name,"comparison-deferred",0,until);
  const used=usedAt(name);
  try{
   await options.progress?.(name);
   let rescued:object|null=null;
   const release=await releaseStageOverlayV1(stage,used,{live,staged:staged(name),signal,...options.limits?{limits:options.limits}:{},...options.recorded?{recorded:options.recorded}:{},...options.rename?{rename:options.rename}:{},
    rescue:async found=>{const outcome=await rescueStageFilesV1(stage,found,target,signal,live,options.nowMs);if("folder" in outcome)rescued={folder:outcome.folder,files:found.files.length,links:found.links.length,reasons:stageReasonsV1(found.files)};return outcome;},
    record:compared=>record(name,"removing",reason,rescued,compared)});
   if(release.outcome==="uncompared")return refuse(name,"comparison",release.compared,remember(memory,refreshed));
   if(release.outcome!=="detached")return refuse(name,release.outcome==="unrescued"?release.reason:release.outcome,"compared" in release?release.compared:null);
   rmSync(memory,{force:true});
   for(const path of release.trash)await removeCacheTreeV1(path,ports,"stage-overlays:delete "+path);
   write(release.rescued?both("emergency-rescued",{name:stage,folder:release.rescued}):both("emergency-removed",{name:stage}));
   return true;
  }catch(error){
   if(signal.aborted)throw error;
   return refuse(name,String((error as Error).message??error));
  }
 };
 return Object.freeze({signal,owners,mounted,staged,usedAt,record,remove,trash,refuse,rescueRoot:target.root});
}

/** 🚨️ Removes what a disk emergency may take, in the planned order, one at a time until enough space is free: trash first, which needs no record, so that the disk then has room for the journal. Returns the removed stage folder names.
 * @see ./🧪️tests/🟦️.ts */
export async function sweepStageEmergencyV1(request:StageEmergencyV1):Promise<readonly string[]>{
 const gone:string[]=[],enough=request.enough??(()=>false);
 request.signal?.throwIfAborted();
 if(enough())return gone;
 const{folder}=request,listed=():readonly string[]=>[...entries(folder,name=>stageEntryV1(name)!=="ignored"&&stageEntryV1(name)!=="trash"),...stageTrashV1(folder)];
 if(!listed().length)return gone;
 const release=stageCleanerLockV1(folder,request.rescue?.root);
 if(release===undefined)return gone;
 try{
  const names=listed();
  const remover=await stageRemoverV1(request),rows:StageRowV1[]=names.filter(stageFolderV1).map(name=>({name,ageMs:Math.round(request.nowMs-remover.usedAt(name)),lockHeld:cacheStageLockHeldV1(join(folder,name)+protocol.writerLockSuffix),ownerAlive:remover.owners.has(stageLabelV1(name)),stageExists:remover.staged(name)!==undefined,mounted:remover.mounted(name)}));
  const plan=planStageEmergencyV1(rows,names.filter(name=>stageEntryV1(name)==="trash"),{recent:request.recent,quietMs:request.quietMs});
  for(const name of plan.order){
   remover.signal.throwIfAborted();
   if(enough())break;
   if(!stageFolderV1(name))await remover.trash(name);
   else if(await remover.remove(name,rows.find(row=>row.name===name)!.stageExists?"emergency, stage exists":"emergency, stage gone"))gone.push(name);
  }
  for(const[name,reason]of Object.entries(plan.kept))remover.record(name,"refused",reason);
  for(const name of names.filter(name=>stageEntryV1(name)==="unknown"))remover.record(name,"refused","unknown");
 }finally{release();}
 return gone;
}
