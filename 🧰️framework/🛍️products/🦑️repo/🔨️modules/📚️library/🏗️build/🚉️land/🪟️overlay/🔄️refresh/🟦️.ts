import {existsSync,lstatSync,readdirSync,rmSync,type Dirent} from "node:fs";
import {basename,join} from "node:path";
import {STAGE_SYNC_POLICY_V1,readStageSyncManifestV1,stageKeepSyncManifestV1,stagePlanSyncV1,stageSyncRowsV1,stageSyncTreeV1,writeStageSyncManifestV1,type StageSyncJournalV1} from "../../🎭️stage-run/🔁️change-sync/🟦️.ts";
import {landBuildOverlayV1,landOverlayMarkerV1,landUpdateTreeV1,type LandOverlayPortsV1} from "../🟦️.ts";
import {refuseLandV1,type LandTextKeyV1} from "../../📖️texts/🟦️.ts";
import type {LandChangesetV1,LandPolicyV1} from "../../🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 🏷️ The declared policy of the overlay refresh (`./🧬️schema/🔣️.json`). */
export const LAND_REFRESH_POLICY_V1=Object.freeze({...schema.definitions.Policy.const});
/** 🔌️ The seams of a refresh: the change journal (`null`: none, the overlay is walked), the clock, the texts and the cancellation. */
export type LandRefreshPortsV1=Readonly<{journal:StageSyncJournalV1|null;now:()=>number;render:(code:string,detail?:string)=>string;text:(key:LandTextKeyV1,values?:Record<string,string|number>)=>string;notice:(line:string)=>void;signal?:AbortSignal}>;
/** 🔄️ One prepared refresh: the `update` and `synced` ports of the overlay build and the `finish` that records the sync. */
export type LandRefreshV1=Readonly<{update:(source:string,target:string,signal?:AbortSignal)=>Promise<void>;synced:(name:string)=>void;finish:(seconds:number)=>void}>;

const never=():boolean=>false;
const pending=(overlay:string):string=>overlay+STAGE_SYNC_POLICY_V1.manifestSuffix;
const cancelled=():Error=>refuseLandV1("cancelled","cancelled");
const gone=(path:string):boolean=>lstatSync(path,{throwIfNoEntry:false})===undefined;
const under=(path:string,top:string):boolean=>path.startsWith(top+"/");

/** 🔎️ Lists the files and folders below `top` that the journal never reports (`excluded`), by reading the folders only (no stat of a file) and not entering an excluded folder; the paths are relative to the checkout and sorted. */
export function landExcludedPathsV1(root:string,top:string,excluded:(path:string)=>boolean,fail:()=>Error,signal?:AbortSignal):readonly string[]{
 const found:string[]=[],stack=[top];
 while(stack.length>0){
  if(signal?.aborted)throw fail();
  const folder=stack.pop()!;
  let entries:Dirent[];
  try{entries=readdirSync(join(root,folder),{withFileTypes:true});}catch{continue;}
  for(const entry of entries){
   const child=folder+"/"+entry.name;
   if(excluded(child))found.push(child);else if(entry.isDirectory())stack.push(child);
  }
 }
 return found.sort();
}

/** 🧭️ Plans the refresh of a warm land overlay and keeps its record: the rows of the change journal since the last complete sync, replayed by `stageSyncRowsV1`, plus the staged paths of the last landing and the folders the journal never reports; a top folder the record does not vouch for, or any run the journal cannot vouch for, is walked (`landUpdateTreeV1`, with progress and cancellation). A run that dies keeps the record of the last complete sync (`stageKeepSyncManifestV1`), so the next run replays instead of walking. */
export async function landPrepareRefreshV1(input:Readonly<{root:string;overlay:string;staged:readonly string[];warm:boolean}>,ports:LandRefreshPortsV1):Promise<LandRefreshV1>{
 const {root,overlay}=input,manifest=pending(overlay),recorded=readStageSyncManifestV1(manifest),held=recorded?.open===true?undefined:recorded,quiet=ports.journal===null,excluder=ports.journal?.excluder()??never;
 if(recorded!==undefined&&held===undefined)writeStageSyncManifestV1(manifest,undefined);
 const plan=await stagePlanSyncV1({manifest,journal:ports.journal,warm:input.warm,resync:false,names:[],walked:[],now:ports.now,render:ports.render,...ports.signal?{signal:ports.signal}:{}});
 const current=new Set<string>(),scanned=new Set<string>(),handled=new Set<string>(),previous=new Set(held?.excluded??[]),kept=stageKeepSyncManifestV1(held,plan,input.staged);
 let roots:readonly string[]|undefined;
 const retain=():void=>{if(kept!==undefined&&roots!==undefined)writeStageSyncManifestV1(manifest,{...kept,roots,excluded:[...new Set([...previous,...current])].sort()});};
 writeStageSyncManifestV1(manifest,kept);
 if(!quiet)ports.notice(plan.mode==="journal"?ports.text("progress.refresh.journal",{rows:plan.rows.length}):ports.text("progress.refresh.full",{reason:plan.reason}));
 const scan=(name:string,signal?:AbortSignal):readonly string[]=>{
  if(ports.journal===null||scanned.has(name))return [];
  scanned.add(name);
  const found=landExcludedPathsV1(root,name,excluder,cancelled,signal??ports.signal);
  for(const path of found)current.add(path);
  return found;
 };
 const walk=async(source:string,target:string,signal:AbortSignal|undefined,name:string):Promise<void>=>{
  let folders=0;
  await landUpdateTreeV1(source,target,signal,()=>{folders++;if(!quiet&&folders%LAND_REFRESH_POLICY_V1.progressEveryFolders===0)ports.notice(ports.text("progress.refresh.walk",{count:folders,folder:name}));});
 };
 const update=async(source:string,target:string,signal?:AbortSignal):Promise<void>=>{
  const name=basename(source);
  if(roots===undefined){roots=plan.mode==="journal"&&held!==undefined?held.roots.filter(entry=>existsSync(join(overlay,entry))):[];retain();}
  if(plan.mode==="journal"&&roots.includes(name)&&lstatSync(target,{throwIfNoEntry:false})?.isDirectory()===true){
   const found=scan(name,signal);
   retain();
   const dirty=(held?.dirty??[]).map(path=>["m",lstatSync(join(overlay,path),{throwIfNoEntry:false})?.isDirectory()===true?1:0,path] as const);
   stageSyncRowsV1(root,overlay,name,[...plan.rows,...dirty],never,cancelled,signal);
   for(const path of found){
    if(lstatSync(join(root,path),{throwIfNoEntry:false})?.isDirectory()===true)stageSyncTreeV1(join(root,path),join(overlay,path),path,never,cancelled,signal);
    else stageSyncRowsV1(root,overlay,name,[["m",0,path] as const],never,cancelled,signal);
   }
   for(const path of previous)if(under(path,name)&&!found.includes(path)&&gone(join(root,path)))rmSync(join(overlay,path),{recursive:true,force:true});
   return;
  }
  await walk(source,target,signal,name);
 };
 const synced=(name:string):void=>{scan(name);handled.add(name);};
 const finish=(seconds:number):void=>{
  writeStageSyncManifestV1(manifest,plan.cursor===undefined?undefined:{version:1,epoch:plan.cursor.epoch,seq:plan.cursor.seq,at:ports.now(),roots:[...handled].sort(),staged:input.staged,excluded:[...current].sort(),open:true});
  if(!quiet)ports.notice(ports.text("progress.refresh.done",{seconds}));
 };
 return Object.freeze({update,synced,finish});
}

/** 🧹️ Lists what changed in the folders `tops` of the overlay since `since` (milliseconds): every file, link and folder whose change time is not before it, by reading each folder once and the status of each entry, never the live tree; a gate that wrote, replaced, deleted or touched a path is named, whatever it ran. Sorted, relative to the checkout. */
export function landGateWritesV1(overlay:string,tops:readonly string[],since:number,fail:()=>Error,signal?:AbortSignal):readonly string[]{
 const found:string[]=[],stack=[...tops];
 while(stack.length>0){
  if(signal?.aborted)throw fail();
  const folder=stack.pop()!,own=lstatSync(join(overlay,folder),{throwIfNoEntry:false});
  if(own===undefined||!own.isDirectory())continue;
  if(own.ctimeMs>=since)found.push(folder);
  let entries:Dirent[];
  try{entries=readdirSync(join(overlay,folder),{withFileTypes:true});}catch{continue;}
  for(const entry of entries){
   const child=folder+"/"+entry.name;
   if(entry.isDirectory())stack.push(child);
   else{const status=lstatSync(join(overlay,child),{throwIfNoEntry:false});if(status===undefined||status.ctimeMs>=since)found.push(child);}
  }
 }
 return found.sort();
}

/** 📒️ Records what the gates wrote into the overlay as the `dirty` paths of its manifest and closes the manifest (`open` ends), so the next refresh restores them from the live tree; a listing that fails or exceeds `maximumDirtyPaths` removes the manifest, so the next run walks. Returns the number of recorded paths, -1 when none could be trusted; never throws, a verdict that is known is never lost to it. */
export function landRecordGateWritesV1(overlay:string,since:number,ports:Pick<LandRefreshPortsV1,"journal"|"text"|"notice"|"signal">):number{
 const manifest=pending(overlay),held=readStageSyncManifestV1(manifest);
 if(ports.journal===null||held===undefined||held.open!==true)return 0;
 try{
  const dirty=landGateWritesV1(overlay,held.roots,since,cancelled,ports.signal);
  if(dirty.length>LAND_REFRESH_POLICY_V1.maximumDirtyPaths){writeStageSyncManifestV1(manifest,undefined);ports.notice(ports.text("progress.refresh.gate-cold",{count:dirty.length}));return -1;}
  const {open:_,...closed}=held;
  writeStageSyncManifestV1(manifest,{...closed,dirty});
  if(dirty.length>0)ports.notice(ports.text("progress.refresh.gate-writes",{count:dirty.length}));
  return dirty.length;
 }catch{
  writeStageSyncManifestV1(manifest,undefined);
  return -1;
 }
}

/** 🏗️ Builds the scratch overlay of a landing with the refresh: a retained overlay is brought up to date from the change journal (or walked), a build without retention or with its own `update` port is the plain build. */
export async function landRefreshedBuildV1(root:string,overlay:string,changeset:LandChangesetV1,ports:LandOverlayPortsV1,limits:LandPolicyV1,refresh:LandRefreshPortsV1):Promise<void>{
 if(!limits.overlay.retain||ports.update!==undefined){await landBuildOverlayV1(root,overlay,changeset,ports,limits);return;}
 const begin=refresh.now(),prepared=await landPrepareRefreshV1({root,overlay,staged:changeset.entries.map(entry=>entry.path),warm:existsSync(join(overlay,landOverlayMarkerV1))},refresh);
 await landBuildOverlayV1(root,overlay,changeset,{...ports,update:prepared.update,synced:prepared.synced},limits);
 prepared.finish(Math.round((refresh.now()-begin)/100)/10);
}
