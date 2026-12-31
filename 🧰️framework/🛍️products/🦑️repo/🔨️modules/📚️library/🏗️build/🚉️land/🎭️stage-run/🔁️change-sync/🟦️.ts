import {validateJsonSchemaSubset} from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {constants,copyFileSync,existsSync,lstatSync,mkdirSync,readdirSync,readlinkSync,realpathSync,renameSync,rmSync,symlinkSync,utimesSync,writeFileSync,type Stats} from "node:fs";
import {basename,dirname,join} from "node:path";
import {mergeChangeRowsV1,type ChangeCursorV1,type ChangeRowV1} from "../../../../../../../../🔨️modules/📁️filesystem/🧾️observation/📜️changes/🟦️.ts";
import type {ChangeJournalClientV1} from "../../../../../../../../🔨️modules/📁️filesystem/🧾️observation/📜️changes/🧭️client/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import { refuseBuildV1 } from "../../../📖️texts/🟦️.ts";
import {landLiveTextV1} from "../../📖️live-read/🟦️.ts";

/** 🏷️ The declared policy of the change sync: the decision table, the manifest suffix and the age after which a full walk is due (`./🧬️schema/🔣️.json`). */
export const STAGE_SYNC_POLICY_V1=Object.freeze({...schema.definitions.Policy.const});
/** 🧱️ The state of one path: absent, a file, a link or a directory. */
export type StageStateV1="absent"|"file"|"link"|"dir";
/** 🎬️ What a row leads to for its path. */
export type StageActionV1="ignore"|"keep"|"remove"|"clone"|"replace"|"relink"|"link"|"members"|"subtree";
/** 🔎️ The facts a decision is made from: the row, the live and held state, whether they are the same (size and time, link target), whether the path is a linked member, whether it lies inside one. */
export type StageDecisionInputV1=Readonly<{row:"a"|"m"|"r"|"n";directory:boolean;live:StageStateV1;held:StageStateV1;same:boolean;skipped:boolean;inside:boolean}>;
/** 🔌️ The slice of the change journal client the sync reads. */
export type StageSyncJournalV1=Pick<ChangeJournalClientV1,"cursor"|"since"|"excluder">;
type Rule=Readonly<{when:Readonly<Record<string,readonly(string|boolean)[]>>;action:StageActionV1}>;

/** ⚖️ Judges one row: the first rule of the table whose conditions all hold.
 * @see ./🧪️tests/🐍️change-decision.py the Python oracle of the table */
export function stageChangeActionV1(input:StageDecisionInputV1,rules:readonly Rule[]=STAGE_SYNC_POLICY_V1.rules as unknown as readonly Rule[]):StageActionV1{
 for(const rule of rules)if(Object.entries(rule.when).every(([key,values])=>values.includes((input as Record<string,string|boolean>)[key]!)))return rule.action;
 throw refuseBuildV1("invalid","land.declared-decision-rule-required");
}

/** 🧾️ What the sync leaves behind for the next run. */
export type StageSyncManifestV1=Readonly<{version:1;epoch:string;seq:number;at:number;roots:readonly string[];staged:readonly string[];excluded?:readonly string[];dirty?:readonly string[];open?:boolean;gated?:number}>;
/** 🗺️ How a run brings its overlay up to date: from the rows of the journal, or by a full walk (with the reason as text key and the cursor taken before the walk). */
export type StageSyncPlanV1=Readonly<{mode:"journal";rows:readonly ChangeRowV1[];cursor:ChangeCursorV1;linked:(relative:string)=>boolean;walk:readonly string[]}>|Readonly<{mode:"full";reason:string;cursor?:ChangeCursorV1;linked:(relative:string)=>boolean;walk:readonly string[]}>;

/** 📥️ Reads the manifest of an overlay; undefined when missing, torn or foreign. */
export function readStageSyncManifestV1(file:string):StageSyncManifestV1|undefined{
 try{
  const value:unknown=JSON.parse(landLiveTextV1(file));
  return validateJsonSchemaSubset(schema.definitions.Manifest,value,schema).length?undefined:value as StageSyncManifestV1;
 }catch{return undefined;}
}

/** 🏷️ Why a run walks the whole tree instead of reading the change journal (`./🧬️schema/🔣️.json` `WalkReason`). */
export type StageWalkReasonV1=string;
/** 🏷️ Where the reason of a dropped record is kept: beside it. */
export const stageWhyFileV1=(file:string):string=>file+".why";
const reasonV1=(value:string):boolean=>(schema.definitions.WalkReason.enum as readonly string[]).includes(value);

/** 🩺️ The record of an overlay, or why there is none to trust: the reason its removal was stated with, missing, unreadable, or written by another tool version. */
export function stageRecordV1(file:string):Readonly<{record:StageSyncManifestV1;reason?:undefined}|{record?:undefined;reason:StageWalkReasonV1}>{
 let text:string;
 try{text=landLiveTextV1(file);}catch(error){
  if((error as NodeJS.ErrnoException).code!=="ENOENT")return {reason:"record-unreadable"};
  let why="";try{why=landLiveTextV1(stageWhyFileV1(file));}catch{}
  return {reason:reasonV1(why)?why:"record-missing"};
 }
 try{
  const value=JSON.parse(text) as {version?:unknown};
  if(typeof value?.version==="number"&&value.version!==1)return {reason:"record-version"};
  return validateJsonSchemaSubset(schema.definitions.Manifest,value,schema).length?{reason:"record-unreadable"}:{record:value as StageSyncManifestV1};
 }catch{return {reason:"record-unreadable"};}
}

/** 📤️ Writes the manifest of an overlay atomically, or removes it so the next run walks; `why` states the reason that run will give. */
export function writeStageSyncManifestV1(file:string,manifest:StageSyncManifestV1|undefined,why?:StageWalkReasonV1):void{
 if(manifest!==undefined||why===undefined)rmSync(stageWhyFileV1(file),{force:true});else writeFileSync(stageWhyFileV1(file),why);
 if(manifest===undefined){rmSync(file,{force:true});return;}
 const temporary=file+"."+process.pid;
 writeFileSync(temporary,JSON.stringify(manifest));renameSync(temporary,file);
}

/** 🧷️ The manifest an interrupted run leaves: while a journal sync runs the manifest keeps the cursor and the age of the last complete sync and gains the paths this run stages, so a run that dies is replayed from the journal instead of walking the tree; a full walk, or a run without a manifest, leaves none.
 * @see ./🧪️tests/🐍️sync-retention.py the Python oracle of the rule */
export function stageKeepSyncManifestV1(held:StageSyncManifestV1|undefined,plan:Pick<StageSyncPlanV1,"mode">,staged:readonly string[]):StageSyncManifestV1|undefined{
 return held!==undefined&&plan.mode==="journal"?Object.freeze({...held,staged:[...new Set([...held.staged,...staged])]}):undefined;
}

const kindOf=(stat:Stats|undefined):StageStateV1=>stat===undefined?"absent":stat.isSymbolicLink()?"link":stat.isDirectory()?"dir":"file";
const probe=(path:string):Stats|undefined=>{try{return lstatSync(path);}catch{return undefined;}};
const sameFile=(held:Stats,live:Stats):boolean=>held.size===live.size&&Math.abs(held.mtimeMs-live.mtimeMs)<2;
const vanished=(error:unknown):boolean=>["ENOENT","ENOTDIR"].includes((error as NodeJS.ErrnoException)?.code??"");
/** 🧪️ A test seam of the sync: `listed` runs after a folder of the live tree was listed and before its entries are read, so a test can remove or add entries at exactly the point where a peer would. */
export type StageSyncHooksV1=Readonly<{listed?:(folder:string,names:readonly string[])=>void;omitted?:(relative:string)=>boolean;clone?:(source:string,target:string,relative:string)=>boolean|Promise<boolean>;pace?:StageSyncPaceV1}>;
/** 🫁️ How far a long synchronous walk got: the files and folders it judged and the entries since it last let the event loop run. */
export type StageSyncPaceV1={files:number;folders:number;since:number};
/** 🫁️ A fresh pace of one walk. */
export const stageSyncPaceV1=():StageSyncPaceV1=>({files:0,folders:0,since:0});
/** 🫁️ Counts one judged entry and, every `yieldEveryEntries` of them, gives the event loop a turn, so a signal handler runs and a cancellation is seen. */
export async function stageBreatheV1(pace:StageSyncPaceV1,kind:"files"|"folders"):Promise<void>{
 pace[kind]++;
 if(++pace.since<STAGE_SYNC_POLICY_V1.yieldEveryEntries)return;
 pace.since=0;await new Promise<void>(done=>setTimeout(done,0));
}
const cancelled=(signal:AbortSignal|undefined,fail:()=>Error):void=>{if(signal?.aborted)throw fail();};

/** 🪞️ Brings the overlay folder `target` up to date with the live folder `source`, in place: a file whose size and modification time equal the live file's stays, a changed or missing one is cloned again (copy-on-write where the file system can), a link is re-pointed when it differs, anything the live folder no longer holds is removed, and a directory `linked` names becomes a link to the live one. `deep=false` judges only the members of the folder (a directory the overlay already holds as a directory is not entered). `relative` is the workspace-relative path of `source`. A directory `hooks.omitted` names is made an empty real folder and not entered. An entry (or a whole folder) that vanishes from the live tree after it was listed, before it is read, cloned or linked, is dropped from the overlay and the sync goes on, because peers edit the live tree every second; one that appears is picked up by the next sync. */
export async function stageSyncTreeV1(source:string,target:string,relative:string,linked:(relative:string)=>boolean,fail:()=>Error,signal?:AbortSignal,deep:boolean=true,hooks:StageSyncHooksV1={}):Promise<void>{
 const paced:StageSyncHooksV1&{pace:StageSyncPaceV1}={...hooks,pace:hooks.pace??stageSyncPaceV1()};
 await stageBreatheV1(paced.pace,"folders");
 cancelled(signal,fail);
 const held=probe(target);
 if(held===undefined&&await paced.clone?.(source,target,relative))return;
 if(held===undefined||!held.isDirectory()||held.isSymbolicLink()){rmSync(target,{recursive:true,force:true});mkdirSync(target,{recursive:true});}
 let listing:string[];
 try{listing=readdirSync(source);}catch(error){if(!vanished(error))throw error;rmSync(target,{recursive:true,force:true});return;}
 paced.listed?.(source,listing);
 const names=new Set(listing);
 for(const name of readdirSync(target))if(!names.has(name))rmSync(join(target,name),{recursive:true,force:true});
 for(const name of names){
  const from=join(source,name),to=join(target,name),child=relative===""?name:relative+"/"+name;
  try{await syncEntry(from,to,child,linked,fail,signal,deep,paced);}catch(error){if(!vanished(error)||probe(from)!==undefined)throw error;rmSync(to,{recursive:true,force:true});}
 }
}

async function syncEntry(from:string,to:string,child:string,linked:(relative:string)=>boolean,fail:()=>Error,signal:AbortSignal|undefined,deep:boolean,hooks:StageSyncHooksV1&{pace:StageSyncPaceV1}):Promise<void>{
 const entry=probe(from);
 if(entry===undefined){rmSync(to,{recursive:true,force:true});return;}
 const have=probe(to);
 if(entry.isDirectory()&&hooks.omitted?.(child)){
  if(have!==undefined&&!have.isDirectory())rmSync(to,{recursive:true,force:true});
  mkdirSync(to,{recursive:true});return;
 }
 if(entry.isDirectory()&&linked(child)){
  const real=realpathSync(from);
  if(have?.isSymbolicLink()&&readlinkSync(to)===real)return;
  rmSync(to,{recursive:true,force:true});symlinkSync(real,to,"junction");return;
 }
 if(entry.isDirectory()){
  if(have!==undefined&&!have.isDirectory())rmSync(to,{recursive:true,force:true});
  if(deep||have===undefined||!have.isDirectory()||have.isSymbolicLink())await stageSyncTreeV1(from,to,child,linked,fail,signal,deep,hooks);
  return;
 }
 await stageBreatheV1(hooks.pace,"files");
 cancelled(signal,fail);
 if(entry.isSymbolicLink()){
  if(have?.isSymbolicLink()&&readlinkSync(to)===readlinkSync(from))return;
  rmSync(to,{recursive:true,force:true});symlinkSync(readlinkSync(from),to);return;
 }
 if(have!==undefined&&have.isFile()&&sameFile(have,entry))return;
 rmSync(to,{recursive:true,force:true});
 copyFileSync(from,to,constants.COPYFILE_FICLONE);utimesSync(to,entry.atime,entry.mtime);
}

/** 🔔️ Applies the rows of the journal under the top folder `top` of the live checkout `root` to the overlay `overlay`: every row is judged by the live state of its path against the state the overlay holds (`stageChangeActionV1`); the members of the parent folder of a path that appeared, vanished or was renamed are judged too (a case-only rename, a ghost entry). Returns the number of rows applied. */
export async function stageSyncRowsV1(root:string,overlay:string,top:string,rows:readonly ChangeRowV1[],linked:(relative:string)=>boolean,fail:()=>Error,signal?:AbortSignal,hooks:StageSyncHooksV1={}):Promise<number>{
 let applied=0;const parents=new Set<string>(),pace=hooks.pace??stageSyncPaceV1();
 const sync=(relative:string,deep:boolean):Promise<void>=>stageSyncTreeV1(join(root,relative),join(overlay,relative),relative,linked,fail,signal,deep,{...hooks,pace});
 for(const [kind,directory,path] of rows){
  if(path!==top&&!path.startsWith(top+"/"))continue;
  cancelled(signal,fail);
  const parts=path.split("/"),outside=parts.slice(1,-1).some((_,index)=>linked(parts.slice(0,index+2).join("/")))||parts.some((_,index)=>hooks.omitted?.(parts.slice(0,index+1).join("/"))===true);
  if(outside)continue;
  await stageBreatheV1(pace,"files");
  applied++;
  const from=join(root,path),to=join(overlay,path),live=probe(from),held=probe(to);
  const missing=parts.slice(0,-1).findIndex((_,index)=>!probe(join(overlay,...parts.slice(0,index+1)))?.isDirectory());
  if(missing>=0){const up=parts.slice(0,missing+1).join("/");if(probe(join(root,up))?.isDirectory()){await sync(up,true);continue;}}
  const state=kindOf(probe(to)),liveKind=kindOf(live),skipped=linked(path)&&liveKind==="dir";
  const same=liveKind==="file"&&state==="file"?sameFile(held!,live!):liveKind==="link"&&state==="link"?readlinkSync(to)===readlinkSync(from):skipped&&state==="link"?readlinkSync(to)===realpathSync(from):false;
  const action=stageChangeActionV1({row:kind,directory:directory===1,live:liveKind,held:state,same,skipped,inside:false});
  if(action==="remove")rmSync(to,{recursive:true,force:true});
  else if(action==="clone"||action==="replace"){rmSync(to,{recursive:true,force:true});mkdirSync(dirname(to),{recursive:true});copyFileSync(from,to,constants.COPYFILE_FICLONE);utimesSync(to,live!.atime,live!.mtime);}
  else if(action==="relink"){rmSync(to,{recursive:true,force:true});symlinkSync(readlinkSync(from),to);}
  else if(action==="link"){rmSync(to,{recursive:true,force:true});symlinkSync(realpathSync(from),to,"junction");}
  else if(action==="members")await sync(path,false);
  else if(action==="subtree")await sync(path,true);
  if(kind!=="m"&&!directory&&parts.length>1)parents.add(parts.slice(0,-1).join("/"));
 }
 for(const parent of parents)if(probe(join(root,parent))?.isDirectory()&&probe(join(overlay,parent))?.isDirectory())await sync(parent,false);
 return applied;
}

/** 🧭️ Plans the sync of a run: the rows since the cursor of the manifest when the journal vouches for them (the paths the stage wrote last time are judged again), else a full walk with the reason; the cursor of a full walk is taken BEFORE it, so a change made during the walk is replayed by the next run. */
export async function stagePlanSyncV1(input:Readonly<{manifest:string;journal:StageSyncJournalV1|null;warm:boolean;resync:boolean;names:readonly string[];walked:readonly string[];now:()=>number;render:(reason:string,detail?:string)=>string;cold?:StageWalkReasonV1;signal?:AbortSignal}>):Promise<StageSyncPlanV1>{
 const policy=STAGE_SYNC_POLICY_V1,excluder=input.journal?.excluder()??(()=>false),names=new Set(input.names);
 const inside=(relative:string,roots:readonly string[]):boolean=>roots.some(root=>relative===root||relative.startsWith(root+"/"));
 const linked=(relative:string):boolean=>names.has(basename(relative))||(excluder(relative)&&!inside(relative,input.walked));
 const full=async(reason:string):Promise<StageSyncPlanV1>=>{
  const taken=input.journal===null?undefined:await input.journal.cursor(input.signal).catch(()=>undefined);
  return Object.freeze({mode:"full" as const,reason,...taken!==undefined&&!("exact" in taken)?{cursor:taken}:{},linked,walk:input.walked});
 };
 if(input.journal===null)return full(input.render("disabled"));
 if(!input.warm)return full(input.render(input.cold??"cold"));
 if(input.resync)return full(input.render("forced"));
 const found=stageRecordV1(input.manifest),held=found.record;
 if(held===undefined)return full(input.render(found.reason!));
 if(held.epoch==="0".repeat(16))return full(input.render("no-cursor"));
 if(input.now()-held.at>policy.resyncAfterSeconds*1000)return full(input.render("aged"));
 const answer=await input.journal.since({epoch:held.epoch,seq:held.seq},[""],input.signal).catch(()=>undefined);
 if(answer===undefined)return full(input.render("unreachable"));
 if(!answer.exact)return full(input.render(answer.reason,answer.path??answer.detail));
 if(answer.rows.some(row=>row[2]===""))return full(input.render("root"));
 const rows=mergeChangeRowsV1([...answer.rows,...held.staged.map(path=>["m",0,path] as const)]);
 return Object.freeze({mode:"journal" as const,rows,cursor:answer.cursor,linked,walk:input.walked});
}
