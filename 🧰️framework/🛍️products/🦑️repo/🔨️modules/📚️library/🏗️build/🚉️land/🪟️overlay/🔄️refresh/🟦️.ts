import {randomBytes} from "node:crypto";
import {existsSync,lstatSync,mkdirSync,readdirSync,renameSync,rmSync,statSync,writeFileSync,type Dirent} from "node:fs";
import {basename,dirname,join} from "node:path";
import {cloneTreeV1} from "../../🎭️stage-run/🐑️clone/🟦️.ts";
import type {ChangeRowV1} from "../../../../../../../../🔨️modules/📁️filesystem/🧾️observation/📜️changes/🟦️.ts";
import {STAGE_SYNC_POLICY_V1,readStageSyncManifestV1,stageBreatheV1,stageKeepSyncManifestV1,stagePlanSyncV1,stageSyncPaceV1,stageSyncRowsV1,stageSyncTreeV1,writeStageSyncManifestV1,type StageSyncJournalV1,type StageSyncManifestV1} from "../../🎭️stage-run/🔁️change-sync/🟦️.ts";
import {landBuildOverlayV1,landCloneTreeV1,landOverlayMarkerV1,landUpdateTreeV1,type LandOverlayPortsV1} from "../🟦️.ts";
import {refuseLandV1,type LandTextKeyV1} from "../../📖️texts/🟦️.ts";
import type {LandChangesetV1,LandPolicyV1} from "../../🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 🏷️ The declared policy of the overlay refresh (`./🧬️schema/🔣️.json`). */
export const LAND_REFRESH_POLICY_V1=Object.freeze({...schema.definitions.Policy.const});
/** 🔌️ The seams of a refresh: the change journal (`null`: none, the overlay is walked), the clock, the texts and the cancellation. */
export type LandRefreshPortsV1=Readonly<{journal:StageSyncJournalV1|null;now:()=>number;render:(code:string,detail?:string)=>string;text:(key:LandTextKeyV1,values?:Record<string,string|number>)=>string;notice:(line:string)=>void;signal?:AbortSignal}>;
/** 🔄️ One prepared refresh: the `update` and `synced` ports of the overlay build and the `finish` that records the sync. */
export type LandRefreshV1=Readonly<{update:(source:string,target:string,signal?:AbortSignal)=>Promise<void>;synced:(name:string)=>void;finish:(seconds:number)=>void;changed:()=>readonly ChangeRowV1[]|undefined;anew?:string}>;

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

/** 🕰️ The time of the file system of an overlay now, read from a probe file beside it, so it compares with the change times inside whatever the process clock says. */
export function landOverlayTimeV1(overlay:string):number{
 const probe=overlay+".since";writeFileSync(probe,"");
 try{return Math.floor(statSync(probe).ctimeMs);}finally{rmSync(probe,{force:true});}
}

/** 🚪️ Stores in the open record of an overlay the moment code that writes anywhere may begin, so a run that ends without listing what it wrote (cancelled, killed) is listed by the next one. */
export function landMarkGatesV1(overlay:string):number{
 const manifest=pending(overlay),held=readStageSyncManifestV1(manifest),gated=landOverlayTimeV1(overlay);
 if(held?.open===true)writeStageSyncManifestV1(manifest,{...held,gated});
 return gated;
}

/** 🩺️ The record of an open manifest that holds `gated`: what changed in its roots since then becomes `dirty` and the manifest closes; a cancellation leaves it as it is, a listing that fails or is too large removes it. */
async function landRecoverRecordV1(overlay:string,held:StageSyncManifestV1&Readonly<{gated:number}>,ports:Pick<LandRefreshPortsV1,"text"|"notice"|"now"|"signal">):Promise<StageSyncManifestV1|undefined>{
 const manifest=pending(overlay),begin=ports.now(),pace=stageSyncPaceV1();
 let dirty:readonly string[];
 try{
  const listing=landGateListingV1(overlay,held.roots,held.gated,cancelled,ports.signal);
  let step=listing.next();
  for(;!step.done;step=listing.next())await stageBreatheV1(pace,step.value);
  dirty=step.value;
 }catch(error){
  if(ports.signal?.aborted)throw error;
  writeStageSyncManifestV1(manifest,undefined,"listing-failed");return undefined;
 }
 ports.notice(ports.text("progress.refresh.recovered",{count:dirty.length,seconds:Math.round((ports.now()-begin)/100)/10}));
 return landCloseRecordV1(manifest,held,dirty,ports)<0?undefined:readStageSyncManifestV1(manifest);
}

/** 🧭️ Plans the refresh of a warm land overlay and keeps its record: the rows of the change journal since the last complete sync, replayed by `stageSyncRowsV1`, plus the staged paths of the last landing and the folders the journal never reports; a top folder the record does not vouch for, or any run the journal cannot vouch for, is walked (`landUpdateTreeV1`, with progress and cancellation). A run that dies keeps the record of the last complete sync (`stageKeepSyncManifestV1`), so the next run replays instead of walking; one that ended while its record was open is first listed since `gated` (without `gated` it died during the build and the overlay is walked). */
export async function landPrepareRefreshV1(input:Readonly<{root:string;overlay:string;staged:readonly string[];warm:boolean}>,ports:LandRefreshPortsV1):Promise<LandRefreshV1>{
 const {root,overlay}=input,manifest=pending(overlay),recorded=readStageSyncManifestV1(manifest),quiet=ports.journal===null,excluder=ports.journal?.excluder()??never;
 let held=recorded?.open===true?undefined:recorded;
 if(recorded?.open===true){
  if(input.warm&&recorded.gated!==undefined)held=await landRecoverRecordV1(overlay,{...recorded,gated:recorded.gated},ports);
  else{writeStageSyncManifestV1(manifest,undefined,"record-open");ports.notice(ports.text("progress.refresh.unfinished"));}
 }
 const plan=await stagePlanSyncV1({manifest,journal:ports.journal,warm:input.warm,resync:false,names:[],walked:[],now:ports.now,render:ports.render,...!input.warm&&existsSync(overlay)?{cold:"marker-missing"}:{},...ports.signal?{signal:ports.signal}:{}});
 const current=new Set<string>(),scanned=new Set<string>(),handled=new Set<string>(),previous=new Set(held?.excluded??[]),kept=stageKeepSyncManifestV1(held,plan,input.staged);
 let roots:readonly string[]|undefined;
 const retain=():void=>{if(kept!==undefined&&roots!==undefined)writeStageSyncManifestV1(manifest,{...kept,roots,excluded:[...new Set([...previous,...current])].sort()});};
 writeStageSyncManifestV1(manifest,kept,plan.mode==="full"?"record-open":undefined);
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
  for(const path of held?.dirty??[])if(under(path,name)&&lstatSync(join(overlay,path),{throwIfNoEntry:false})?.isDirectory()===false)rmSync(join(overlay,path),{force:true});
  if(roots===undefined){roots=plan.mode==="journal"&&held!==undefined?held.roots.filter(entry=>existsSync(join(overlay,entry))):[];retain();}
  if(plan.mode==="journal"&&roots.includes(name)&&lstatSync(target,{throwIfNoEntry:false})?.isDirectory()===true){
   const found=scan(name,signal);
   retain();
   const dirty=(held?.dirty??[]).map(path=>["m",lstatSync(join(overlay,path),{throwIfNoEntry:false})?.isDirectory()===true?1:0,path] as const);
   await stageSyncRowsV1(root,overlay,name,[...plan.rows,...dirty],never,cancelled,signal);
   for(const path of found){
    if(lstatSync(join(root,path),{throwIfNoEntry:false})?.isDirectory()===true)await stageSyncTreeV1(join(root,path),join(overlay,path),path,never,cancelled,signal);
    else await stageSyncRowsV1(root,overlay,name,[["m",0,path] as const],never,cancelled,signal);
   }
   for(const path of previous)if(under(path,name)&&!found.includes(path)&&gone(join(root,path)))rmSync(join(overlay,path),{recursive:true,force:true});
   return;
  }
  await walk(source,target,signal,name);
 };
 const synced=(name:string):void=>{scan(name);handled.add(name);};
 const finish=(seconds:number):void=>{
  writeStageSyncManifestV1(manifest,plan.cursor===undefined?undefined:{version:1,epoch:plan.cursor.epoch,seq:plan.cursor.seq,at:ports.now(),roots:[...handled].sort(),staged:input.staged,excluded:[...current].sort(),open:true},"no-cursor");
  if(!quiet)ports.notice(ports.text("progress.refresh.done",{seconds}));
 };
 const changed=():readonly ChangeRowV1[]|undefined=>plan.mode!=="journal"||held===undefined?undefined:[...plan.rows,...(held.dirty??[]).map(path=>["m",0,path] as const),...input.staged.map(path=>["m",0,path] as const),...[...current].map(path=>["a",1,path] as const)];
 return Object.freeze({update,synced,finish,changed,...input.warm&&!quiet&&plan.mode==="full"&&plan.cursor!==undefined?{anew:plan.reason}:{}});
}

/** 🧹️ Lists what changed in the folders `tops` of the overlay since `since` (milliseconds): every file, link and folder whose change time is not before it, by reading each folder once and the status of each entry, never the live tree; a gate that wrote, replaced, deleted or touched a path is named, whatever it ran. Sorted, relative to the checkout. */
export function landGateWritesV1(overlay:string,tops:readonly string[],since:number,fail:()=>Error,signal?:AbortSignal):readonly string[]{
 const walk=landGateListingV1(overlay,tops,since,fail,signal);
 for(;;){const step=walk.next();if(step.done)return step.value;}
}

/** 🧹️ The listing of {@link landGateWritesV1} as steps, one per entry, so a caller may let the event loop run in between; `opaque` names a written folder that is recorded and not entered (the run made it, so its content goes with it).
 * @see ../🟦️.ts */
export function* landGateListingV1(overlay:string,tops:readonly string[],since:number,fail:()=>Error,signal?:AbortSignal,opaque:(path:string)=>boolean=never):Generator<"files"|"folders",readonly string[]>{
 const found:string[]=[],stack=[...tops];
 while(stack.length>0){
  if(signal?.aborted)throw fail();
  const folder=stack.pop()!,own=lstatSync(join(overlay,folder),{throwIfNoEntry:false});
  if(own===undefined)continue;
  if(!own.isDirectory()){if(folder!==""&&own.ctimeMs>=since)found.push(folder);continue;}
  yield "folders";
  if(folder!==""&&own.ctimeMs>=since){found.push(folder);if(opaque(folder))continue;}
  let entries:Dirent[];
  try{entries=readdirSync(join(overlay,folder),{withFileTypes:true});}catch{continue;}
  for(const entry of entries){
   const child=folder===""?entry.name:folder+"/"+entry.name;
   if(entry.isDirectory())stack.push(child);
   else{yield "files";const status=lstatSync(join(overlay,child),{throwIfNoEntry:false});if(status===undefined||status.ctimeMs>=since)found.push(child);}
  }
 }
 return found.sort();
}

/** 📒️ Records what the gates wrote into the overlay as the `dirty` paths of its manifest and closes the manifest (`open` ends), so the next refresh restores them from the live tree; a listing that fails or exceeds `maximumDirtyPaths` removes the manifest, so the next run walks; a cancelled run lists nothing and leaves the record open for the next one. Returns the number of recorded paths, -1 when none could be trusted; never throws, a verdict that is known is never lost to it. */
export function landRecordGateWritesV1(overlay:string,since:number,ports:Pick<LandRefreshPortsV1,"journal"|"text"|"notice"|"signal">):number{
 const manifest=pending(overlay),held=readStageSyncManifestV1(manifest);
 if(ports.journal===null||held===undefined||held.open!==true||ports.signal?.aborted)return 0;
 try{return landCloseRecordV1(manifest,held,landGateWritesV1(overlay,held.roots,since,cancelled,ports.signal),ports);}
 catch{
  if(ports.signal?.aborted)return 0;
  writeStageSyncManifestV1(manifest,undefined,"listing-failed");
  return -1;
 }
}

/** 📒️ Closes an open manifest with the written paths `dirty`; more than `maximumDirtyPaths` removes it and answers -1. */
export function landCloseRecordV1(manifest:string,held:StageSyncManifestV1,dirty:readonly string[],ports:Pick<LandRefreshPortsV1,"text"|"notice">):number{
 if(dirty.length>LAND_REFRESH_POLICY_V1.maximumDirtyPaths){writeStageSyncManifestV1(manifest,undefined,"gate-writes");ports.notice(ports.text("progress.refresh.gate-cold",{count:dirty.length}));return -1;}
 const {open:_,gated:__,...closed}=held;
 writeStageSyncManifestV1(manifest,{...closed,dirty});
 if(dirty.length>0)ports.notice(ports.text("progress.refresh.gate-writes",{count:dirty.length}));
 return dirty.length;
}

/** 🐑️ Copies a folder by the clone port, else by the clone of the operating system's `cp`. */
const landCloneAnewV1=async(source:string,target:string,signal?:AbortSignal):Promise<void>=>{
 mkdirSync(dirname(target),{recursive:true});
 if(!await cloneTreeV1(source,target,signal))await landCloneTreeV1(source,target,signal);
};

/** 🗄️ Renames every top folder of a warm overlay that the live checkout holds into one `trash-<overlay>-<6 hex>` folder beside it, so it is cloned anew; nothing is deleted. Returns that folder when anything moved. */
export function landSetRootsAsideV1(root:string,overlay:string):string|undefined{
 const aside=join(dirname(overlay),"trash-"+basename(overlay)+"-"+randomBytes(3).toString("hex"));
 let moved=false;
 for(const entry of readdirSync(overlay,{withFileTypes:true})){
  if(!entry.isDirectory()||entry.name==="node_modules"||lstatSync(join(root,entry.name),{throwIfNoEntry:false})?.isDirectory()!==true)continue;
  mkdirSync(aside,{recursive:true});renameSync(join(overlay,entry.name),join(aside,entry.name));moved=true;
 }
 return moved?aside:undefined;
}

/** 🏗️ Builds the scratch overlay of a landing with the refresh: a retained overlay is brought up to date from the change journal; where it would have to be walked and the host can clone folders, its top folders are set aside and cloned anew (same content as a walk, the cursor taken before), a build without retention or with its own `update` port is the plain build. */
export async function landRefreshedBuildV1(root:string,overlay:string,changeset:LandChangesetV1,ports:LandOverlayPortsV1,limits:LandPolicyV1,refresh:LandRefreshPortsV1):Promise<void>{
 if(!limits.overlay.retain||ports.update!==undefined){await landBuildOverlayV1(root,overlay,changeset,ports,limits);return;}
 const begin=refresh.now(),prepared=await landPrepareRefreshV1({root,overlay,staged:changeset.entries.map(entry=>entry.path),warm:existsSync(join(overlay,landOverlayMarkerV1))},refresh);
 const clone=ports.clone??(process.platform==="darwin"?landCloneAnewV1:undefined);
 if(clone!==undefined&&prepared.anew!==undefined){const aside=landSetRootsAsideV1(root,overlay);if(aside!==undefined)refresh.notice(refresh.text("progress.refresh.anew",{reason:prepared.anew,directory:aside}));}
 const update=clone===undefined?prepared.update:async(source:string,target:string,signal?:AbortSignal):Promise<void>=>gone(target)&&lstatSync(source).isDirectory()?clone(source,target,signal):prepared.update(source,target,signal);
 await landBuildOverlayV1(root,overlay,changeset,{...ports,...clone===undefined?{}:{clone},update,synced:prepared.synced,changed:prepared.changed,loose:(count,link,name)=>refresh.notice(refresh.text("overlay.member-loose",{count,link,name}))},limits);
 prepared.finish(Math.round((refresh.now()-begin)/100)/10);
}
