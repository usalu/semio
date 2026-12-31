import {landAffectedLimitV1,landHubTestsV1,landTestPlanV1,landWriteOmittedV1} from "../🧮️test-parts/🟦️.ts";
import {stageOverlayLockV1} from "./🧹️retention/🟦️.ts";
export {stageOverlayLockV1} from "./🧹️retention/🟦️.ts";
import {STAGE_RUN_PROTOCOL_V1,stageOverlayNameV1} from "./🏷️identity/🟦️.ts";
export {STAGE_RUN_PROTOCOL_V1,stageOverlayNameV1} from "./🏷️identity/🟦️.ts";
import {constants,copyFileSync,existsSync,lstatSync,mkdirSync,realpathSync,renameSync,rmSync,statSync,unlinkSync,writeFileSync} from "node:fs";
import {basename,dirname,join,resolve} from "node:path";
import {landCacheDirectoryV1,landBaseProblemsV1,landChangesetV1,landPathV1,readLandPolicyV1,type LandChangesetV1,type LandPolicyV1} from "../🟦️.ts";
import {stageBatchInputsV1,stageClosedLockInputsV1,type StageClosedLockSelectionV1} from "./🧺️batch-input/🟦️.ts";
import {landOverlayBaseV1} from "../🏠️overlay-base/🟦️.ts";
import {landBuildOverlayV1,landCloneTreeV1,landOverlayMarkerV1,landRemoveOverlayV1,landReplaceOverlayFileV1,landUpdateTreeV1} from "../🪟️overlay/🟦️.ts";
import {readPatchStageV1} from "./🩹️patch/🟦️.ts";
import {connectChangeJournalV1} from "../../🏡️resident/📜️journal/🟦️.ts";
import {STAGE_SYNC_POLICY_V1,readStageSyncManifestV1,stageBreatheV1,stagePlanSyncV1,stageSyncPaceV1,stageSyncRowsV1,stageSyncTreeV1,writeStageSyncManifestV1,type StageSyncHooksV1,type StageSyncJournalV1,type StageSyncManifestV1,type StageSyncPlanV1} from "./🔁️change-sync/🟦️.ts";
import {STAGE_POOL_POLICY_V1,stagePoolCountV1,stagePoolUnfinishedV1,stagePoolHolderNameV1,stagePoolSetAsideV1,stagePoolTakeV1,writeStagePoolMarkerV1,type StagePoolPolicyV1} from "./🎰️pool/🟦️.ts";
import {TREE_COPY_POLICY_V1} from "../../../../../../../🔨️modules/📁️filesystem/🐜️tree-copy/🟦️.ts";
import {treeCopyTraceV1} from "../../🧺️tree-copy-log/🟦️.ts";
import {STAGE_CLONE_POLICY_V1,cloneTreeV1,stageCloneIndexV1,stageCloneProofV1,stageCloneStraysV1,stageCloneWholeV1,type CloneTreeV1} from "./🐑️clone/🟦️.ts";
import {stageProofV1,stageRestoreV1,type StageResidueV1} from "./🧽️residue/🟦️.ts";
import {stageImagesHeldV1} from "./💿️images/🟦️.ts";
import {landCloseRecordV1,landGateListingV1,landMarkGatesV1,landOverlayTimeV1} from "../🪟️overlay/🔄️refresh/🟦️.ts";
import {landTextV1} from "../📖️texts/🟦️.ts";
import {OMITTED_FOLDERS_FILE_V1,OMITTED_FOLDERS_V1,omittedBelowV1,omittedFailuresV1,omittedMirrorsV1,omittedNamedPathsV1,omittedOutputFoldersV1,omittedRecordFolderV1,type OmittedFoldersV1} from "../../🫥️omitted/🟦️.ts";
import {landNothingShownV1,type LandTestCountsV1,landBannedOnWorkerV1,landIncompleteTestLinesV1,landAffectedTestsV1,landCheckedScriptsV1,landDeclaredTestsV1,landTypecheckV1,landTestsV1,type LandGatePortsV1,type LandTestOutcomeV1} from "../🔬️gates/🟦️.ts";
import {machineStateUnindexedV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {refuseStageRunV1,stageRunReasonV1,stageRunTextV1,type StageRunTextKeyV1} from "./📖️texts/🟦️.ts";
import {machinePathV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {landLiveTextV1} from "../📖️live-read/🟦️.ts";
import {landRemoteFleetV1,type LandRemotePortV1} from "../🛰️remote/🟦️.ts";
import {stagedTextDigestV1} from "../../🌐️remote-execution/🚀️offload/🔬️checkout-test/🧾️text/🟦️.ts";
import {stageFleetOffersV1,STAGE_FLEET_POLICY_V1,type StageFleetOffersV1,type StageFleetPolicyV1,type StageFleetVerdictV1} from "./🛰️fleet/🟦️.ts";

/** 🔤️ The language of the texts of a run. */
export type StageRunLanguageV1="en"|"de";
/** 🎬️ The commands of `repo stage`. */
export type StageRunCommandV1="test"|"typecheck"|"lock"|"cargo"|"quickcheck";
/** 🧾️ The verdict of a run: a result of the land check, named by the command that ran. */
export type StageRunResultV1=Readonly<{version:1;command:StageRunCommandV1;stage:string;stages?:readonly string[];overlay:string;status:"passed"|"failed"|"unverified"|"cancelled"|"banned"|"nothing";seconds:number;lines:readonly string[]}>;
/** 🔌️ The seams of a run; tests replace them, the defaults are the land gates. */
export type StageRunPortsV1=Readonly<Pick<LandGatePortsV1,"tests"|"typecheck"|"affected">&{remote?:LandRemotePortV1|null;fleet?:StageFleetPolicyV1;build?:typeof landBuildOverlayV1;policy?:LandPolicyV1;overlayBase?:string;rule?:typeof STAGE_RUN_PROTOCOL_V1;journal?:StageSyncJournalV1|null;now?:()=>number;pool?:StagePoolPolicyV1&Readonly<{images?:import("./💿️images/🟦️.ts").StageImagesPortsV1;count?:number}>;omitted?:OmittedFoldersV1;cloneTree?:CloneTreeV1}>;
/** 🎛️ What one run needs besides its ports. */
export type StageRunRequestV1=Readonly<{root:string;directory:string;files:readonly string[];language:StageRunLanguageV1;environment:NodeJS.ProcessEnv;cwd?:string;notice?:(line:string)=>void;signal?:AbortSignal;resync?:boolean}>;

/** 🗂️ The overlay folder of a patch stage below the overlay base of its checkout; refused when the path outgrows the declared maximum. */
export function stageOverlayPathV1(base:string,directory:string,lane:string,rule:typeof STAGE_RUN_PROTOCOL_V1=STAGE_RUN_PROTOCOL_V1):string{
 const overlay=join(base,stageOverlayNameV1(directory,lane,rule));
 if(overlay.length>rule.maximumOverlayCharacters)throw refuseStageRunV1("invalid","overlay.too-long",{overlay,length:overlay.length,maximum:rule.maximumOverlayCharacters});
 return overlay;
}



/** 🪞️ Mirrors the live folder `source` as a real folder `target`, in place and incrementally (see `stageSyncTreeV1`): a member named in `skip` (dependencies, build output, the repository) is linked to the live one, because such a folder is read-only for tests and a copy of it would cost more than it protects. No folder of the mirror is a link to a folder with sources, so a child process that resolves a sibling path stays inside the overlay. */
export async function stageMirrorTreeV1(source:string,target:string,skip:readonly string[],signal?:AbortSignal):Promise<void>{
 await stageSyncTreeV1(source,target,"",relative=>skip.includes(basename(relative)),()=>refuseStageRunV1("cancelled","cancelled"),signal);
}

const cancelFault=():Error=>refuseStageRunV1("cancelled","cancelled");

/** 🆔️ The physical identity (device and inode) of a folder, `undefined` when it is gone. */
const physicalIdentityV1=(path:string):string|undefined=>{const stat=lstatSync(path,{throwIfNoEntry:false});return stat===undefined?undefined:stat.dev+":"+stat.ino;};

/** 🧱️ Makes the sibling folders of the live checkout that the land overlay only links (`realFolders`) real folders of the overlay and puts the staged writes and deletes below them on top; the real folders of an earlier run are set aside while the land build runs (it removes what it does not clone) and put back before they are brought up to date, by the rows of the change journal or by a walk (`plan`). A folder `hooks.omitted` names stays empty; `after` runs before the staged writes. A run that dies here leaves an unfinished overlay, which the next run never trusts.
 * @see ./🧪️tests/📌️interrupted-run/🟦️.ts */
function stageRealFoldersV1(root:string,overlay:string,changeset:LandChangesetV1,rule:typeof STAGE_RUN_PROTOCOL_V1,plan:StageSyncPlanV1,signal:AbortSignal|undefined,notice:(line:string)=>void,language:StageRunLanguageV1,exclusive:boolean=false,hooks:StageSyncHooksV1={},after:()=>Promise<void>=async()=>{}):Readonly<{outside:LandChangesetV1;restore:()=>Promise<void>}>{
 const keep=overlay+rule.realSuffix,inside=(path:string):boolean=>rule.realFolders.includes(path.split("/")[0]!);
 const outside=Object.freeze({...changeset,entries:Object.freeze(changeset.entries.filter(entry=>!inside(entry.path)))}) as LandChangesetV1;
 if(exclusive)mkdirSync(dirname(keep),{recursive:true});
 mkdirSync(keep);
 const identity=exclusive?physicalIdentityV1(keep):undefined;
 for(const name of rule.realFolders)if(lstatSync(join(overlay,name),{throwIfNoEntry:false})?.isDirectory())renameSync(join(overlay,name),join(keep,name));
 return {outside,restore:async()=>{
  if(identity!==undefined&&physicalIdentityV1(keep)!==identity)throw Error("patch real identity changed");
  try{
   for(const name of rule.realFolders){
    const source=join(root,name),target=join(overlay,name),held=lstatSync(target,{throwIfNoEntry:false});
    if(held?.isSymbolicLink())rmSync(target,{force:true});
    if(!existsSync(join(keep,name))&&!existsSync(target)&&!existsSync(source))continue;
    const warm=existsSync(join(keep,name));
    if(warm){rmSync(target,{recursive:true,force:true});renameSync(join(keep,name),target);}
    if(existsSync(source)&&statSync(source).isDirectory()){
     notice(stageRunTextV1(language,"progress.mirror",{folder:name}));
     const started=Date.now();
     if(plan.mode==="journal"&&warm){await stageSyncRowsV1(root,overlay,name,plan.rows,plan.linked,cancelFault,signal,hooks);for(const walk of plan.walk)if(walk.split("/")[0]===name)await stageSyncTreeV1(join(root,walk),join(overlay,walk),walk,plan.linked,cancelFault,signal,true,hooks);}
     else await stageSyncTreeV1(source,target,name,plan.linked,cancelFault,signal,true,hooks);
     notice(stageRunTextV1(language,"progress.mirrored",{folder:name,seconds:seconds(started,Date.now)}));
    }
   }
   await after();
   for(const entry of changeset.entries)if(inside(entry.path)){
    const path=join(overlay,entry.path);
    if(entry.op==="write")landReplaceOverlayFileV1(path,changeset.bytes.get(entry.path)!);else rmSync(path,{force:true});
   }
  }finally{if(identity!==undefined)rmSync(keep,{recursive:true,force:true});}
  rmSync(keep,{recursive:true,force:true});
 }};
}

/** ✂️ The land policy the land build of a stage overlay runs with: the real folders are neither linked nor cloned by it, because the stage mirrors them itself. */
const stageLandPolicyV1=(policy:LandPolicyV1,rule:typeof STAGE_RUN_PROTOCOL_V1):LandPolicyV1=>{
 const outside=(names:readonly string[]):string[]=>names.filter(name=>!rule.realFolders.includes(name));
 return {...policy,overlay:{...policy.overlay,links:outside(policy.overlay.links),rustRoots:outside(policy.overlay.rustRoots)}} as LandPolicyV1;
};

const throwIfCancelled=(signal?:AbortSignal):void=>{if(signal?.aborted)throw cancelFault();};

const names=new Set(STAGE_RUN_PROTOCOL_V1.mirrorSkip);

/** 🫥️ Empties the left-out folders of an overlay and copies below them what `paths` and the needed exceptions name; a needed one the checkout lacks is refused by name. */
async function stageOmittedV1(root:string,overlay:string,paths:readonly string[],rule:OmittedFoldersV1,hooks:StageSyncHooksV1,linked:(relative:string)=>boolean,signal?:AbortSignal):Promise<void>{
 for(const needed of rule.needed)if(!existsSync(join(root,needed)))throw refuseStageRunV1("missing","omitted.needed",{path:needed,list:OMITTED_FOLDERS_FILE_V1});
 const real=(path:string):boolean=>{const parts=path.split("/");return parts.slice(0,-1).every((_,index)=>lstatSync(join(overlay,...parts.slice(0,index+1)),{throwIfNoEntry:false})?.isSymbolicLink()!==true);};
 for(const folder of rule.omitted)if(existsSync(join(root,folder))&&existsSync(join(overlay,folder.split("/")[0]!))&&real(folder)){rmSync(join(overlay,folder),{recursive:true,force:true});mkdirSync(join(overlay,folder),{recursive:true});}
 for(const path of omittedMirrorsV1(paths,rule))if(real(path))await stageCopyOmittedV1(root,overlay,path,linked,hooks,signal);
}

/** 📦️ Copies one file or folder below a left-out folder into the overlay; a missing one is left out. */
async function stageCopyOmittedV1(root:string,overlay:string,path:string,linked:(relative:string)=>boolean,hooks:StageSyncHooksV1,signal?:AbortSignal):Promise<void>{
 const source=join(root,path),target=join(overlay,path),found=statSync(source,{throwIfNoEntry:false});
 if(found===undefined)return;
 mkdirSync(dirname(target),{recursive:true});
 if(found.isDirectory())await stageSyncTreeV1(source,target,path,linked,cancelFault,signal,true,{...hooks,omitted:()=>false});
 else copyFileSync(source,target,constants.COPYFILE_FICLONE);
}

/** 🎫️ Gives the test files `files` of an overlay what they need of the left-out folders: a file below one brings its folder, a file or record folder they name literally is copied, and the output folders they name are created. */
async function stageProvideOmittedV1(root:string,overlay:string,files:readonly string[],rule:OmittedFoldersV1,signal?:AbortSignal):Promise<void>{
 const linked=(relative:string):boolean=>names.has(basename(relative));
 for(const file of files){
  if(!existsSync(join(overlay,file)))for(const path of omittedMirrorsV1([file],rule))await stageCopyOmittedV1(root,overlay,path,linked,{},signal);
  if(!statSync(join(overlay,file),{throwIfNoEntry:false})?.isFile())continue;
  const text=landLiveTextV1(join(overlay,file));
  for(const path of omittedNamedPathsV1(text,rule)){
   const source=statSync(join(root,path),{throwIfNoEntry:false});
   if(!existsSync(join(overlay,path))&&(source?.isFile()||source?.isDirectory()&&omittedRecordFolderV1(path,rule)))await stageCopyOmittedV1(root,overlay,path,linked,{},signal);
  }
  for(const folder of omittedOutputFoldersV1(text,rule))mkdirSync(join(overlay,folder),{recursive:true});
 }
}

/** 🩺️ The record of a finished overlay whose last run never listed what it wrote: every change of the overlay since `gated` but the marker becomes `dirty`; a folder the live tree lacks is recorded and not entered. */
async function stageRecoverRecordV1(root:string,overlay:string,held:StageSyncManifestV1&Readonly<{gated:number}>,language:StageRunLanguageV1,notice:(line:string)=>void,now:()=>number,signal?:AbortSignal):Promise<Readonly<{record:StageSyncManifestV1|undefined;files:number;folders:number}>>{
 const manifest=overlay+STAGE_SYNC_POLICY_V1.manifestSuffix,begin=now(),pace=stageSyncPaceV1();
 notice(stageRunTextV1(language,"progress.pool.recover"));
 const listing=landGateListingV1(overlay,[""],held.gated,cancelFault,signal,path=>lstatSync(join(root,path),{throwIfNoEntry:false})===undefined);
 let step=listing.next();
 for(;!step.done;step=listing.next())await stageBreatheV1(pace,step.value);
 const say=(key:Parameters<typeof landTextV1>[1],values:Record<string,string|number>={})=>landTextV1(language,key,values),count=landCloseRecordV1(manifest,held,step.value.filter(path=>path!==landOverlayMarkerV1),{text:say,notice});
 notice(stageRunTextV1(language,"progress.pool.recorded",{paths:Math.max(0,count),files:pace.files,folders:pace.folders,seconds:seconds(begin,now)}));
 return {record:count<0?undefined:readStageSyncManifestV1(manifest),files:pace.files,folders:pace.folders};
}

/** 🧱️ Takes an overlay of the pool, brings it up to date with live plus stage and hands it to `body` under the overlay lock: the rows of the change journal since the last complete sync, or a walk when the journal cannot vouch; what the last run wrote or staged is taken back first and proven against the live tree. An overlay whose build never finished is set aside, never repaired; the marker, written when a build is complete, means finished, and the state after the run is judged by the record, which stays open with `gated`: the next run lists what changed since then. So the lock is free as soon as the body ends or calls `release` (after which it must not touch the overlay), and a killed body costs no rebuild.
 * @see ./🎰️pool/🟦️.ts */
export async function withStageOverlayV1<T>(request:StageRunRequestV1,ports:StageRunPortsV1,body:(overlay:string,changeset:LandChangesetV1,policy:LandPolicyV1,release:()=>Promise<void>)=>Promise<T>,batch?:readonly string[]|StageClosedLockSelectionV1):Promise<T>{
 const policy=ports.policy??readLandPolicyV1(),notice=request.notice??(()=>{}),text=(key:StageRunTextKeyV1,values:Record<string,string|number>={})=>stageRunTextV1(request.language,key,values),now=ports.now??Date.now;
 if(!existsSync(request.directory)||!statSync(request.directory).isDirectory())throw refuseStageRunV1("missing","stage.missing",{directory:request.directory});
 const directory=realpathSync(request.directory),changeset=batch===undefined?landChangesetV1(directory,policy):
  "directories" in batch?await stageClosedLockInputsV1(request.root,batch,policy,request.signal):stageBatchInputsV1(request.root,batch,policy).changeset;
 if(ports.overlayBase===undefined)machineStateUnindexedV1(landOverlayBaseV1(request.root,request.environment));
 const base=ports.overlayBase??landOverlayBaseV1(request.root,request.environment),rule=STAGE_RUN_PROTOCOL_V1,pool=ports.pool??STAGE_POOL_POLICY_V1,omitted=ports.omitted??OMITTED_FOLDERS_V1,maximum=(ports.rule??rule).maximumOverlayCharacters;
 const longest=join(base,pool.prefix+"0");
 if(longest.length>maximum)throw refuseStageRunV1("invalid","overlay.too-long",{overlay:longest,length:longest.length,maximum});
 mkdirSync(base,{recursive:true});
 const count=ports.pool?.count??stagePoolCountV1(undefined,pool),clone=ports.cloneTree??cloneTreeV1;
 const told=new Set<string>();
 const taken=await stagePoolTakeV1({
  blocked:overlay=>{const held=stageImagesHeldV1(overlay,ports.pool?.images);if(held.length&&!told.has(overlay)){told.add(overlay);notice(text("progress.pool.mounted",{overlay,count:held.length,path:held[0]!}));}return held.length>0;},
  base,stage:directory,holder:stagePoolHolderNameV1(request.environment),count,policy:pool,now,cancelled:cancelFault,
  lock:stageOverlayLockV1,realSuffix:rule.realSuffix,busy:error=>(error as {key?:string}).key==="stage-run.overlay.busy",
  finished:overlay=>stagePoolUnfinishedV1(request.root,overlay,rule.realFolders,rule.realSuffix)===undefined,
  report:held=>{notice(text("progress.pool.wait",{count:held.length}));for(const row of held)notice(text("progress.pool.holder",{overlay:row.overlay,holder:row.holder?.holder??"?",stage:row.holder?.stage??"?",since:row.holder?new Date(row.holder.since).toISOString():"?"}));},
  ...request.signal?{signal:request.signal}:{}
 });
 let released=false;
 const release=async():Promise<void>=>{if(released)return;released=true;taken.release();};
 try{
  const overlay=taken.overlay,marker=join(overlay,landOverlayMarkerV1),manifest=overlay+STAGE_SYNC_POLICY_V1.manifestSuffix,journal=ports.journal===undefined?connectChangeJournalV1(request.root,request.environment):ports.journal;
  const stale=landBaseProblemsV1(request.root,changeset).length;
  if(stale>0)notice(text("progress.stale",{count:stale}));
  let why=stagePoolUnfinishedV1(request.root,overlay,rule.realFolders,rule.realSuffix),warm=why===undefined,held=warm?readStageSyncManifestV1(manifest):undefined,listed={files:0,folders:0};
  if(held?.open===true&&held.gated!==undefined){
   const recovered=await stageRecoverRecordV1(request.root,overlay,{...held,gated:held.gated},request.language,notice,now,request.signal);
   held=recovered.record;listed=recovered;warm=held!==undefined;
   if(!warm)why=stagePoolUnfinishedV1(request.root,overlay,rule.realFolders,rule.realSuffix);
  }
  if(!warm){const aside=stagePoolSetAsideV1(overlay,rule.realSuffix,pool);if(aside!==undefined)notice(text("progress.pool.aside",{directory:aside}));}
  notice(text("progress.overlay",{directory:overlay,mode:text(warm?"mode.warm":"mode.cold")}));
  throwIfCancelled(request.signal);
  const excluder=journal?.excluder()??(()=>false),staged=changeset.entries.map(entry=>entry.path),begin=now(),since=landOverlayTimeV1(overlay),pace=stageSyncPaceV1();
  rmSync(marker,{force:true});
  if(held!==undefined)writeStageSyncManifestV1(manifest,{...held,staged:[...new Set([...held.staged,...staged])],open:true});
  const walked=[...new Set(staged.filter(path=>rule.realFolders.includes(path.split("/")[0]!)&&!omittedBelowV1(path,omitted)).flatMap(path=>{const parts=path.split("/");for(let index=2;index<parts.length;index++){const prefix=parts.slice(0,index).join("/");if(excluder(prefix)&&!names.has(basename(prefix)))return [prefix];}return [];}))];
  const reason=(code:string,detail?:string):string=>stageRunReasonV1(request.language,code,detail);
  let plan=await stagePlanSyncV1({manifest,journal,warm,resync:request.resync===true,names:rule.mirrorSkip,walked,now,render:reason,...why===undefined?{}:{cold:why},...request.signal?{signal:request.signal}:{}});
  if(plan.mode==="full")notice(text("progress.sync.full",{reason:plan.reason}));
  else notice(text("progress.sync.journal",{rows:plan.rows.length}));
  throwIfCancelled(request.signal);
  const omit=(path:string):boolean=>omitted.omitted.includes(path)||omittedBelowV1(path,omitted),hooks:StageSyncHooksV1={pace,omitted:path=>omitted.omitted.includes(path)};
  const tops=new Set<string>([...policy.overlay.roots,...policy.overlay.rustRoots,...rule.realFolders,...[...staged,...held?.staged??[]].filter(path=>path.includes("/")).map(path=>path.split("/")[0]!)]);
  const wanted=new Set(staged),named=request.files.flatMap(file=>{try{return [landPathV1(request.root,request.cwd??process.cwd(),file,policy)];}catch{return [];}});
  const judge=():StageResidueV1=>({root:request.root,overlay,linked:plan.linked,real:top=>rule.realFolders.includes(top),mirrored:top=>tops.has(top),skipped:path=>wanted.has(path)||staged.some(entry=>entry.startsWith(path+"/")),omitted:omit,pace,fail:cancelFault,...request.signal?{signal:request.signal}:{}});
  const previous=[...held?.dirty??[],...held?.staged??[]],restoring=now();
  await stageRestoreV1(judge(),previous);
  let proving=now()-restoring;
  const index=warm?undefined:await stageCloneIndexV1(request.root,rule.realFolders,rule.mirrorSkip,omitted.omitted,request.signal),placed=index===undefined?undefined:stageCloneWholeV1(index.places),whole=index===undefined||placed===undefined?undefined:(relative:string):boolean=>!index.walked.includes(relative.split("/")[0]!)&&placed(relative);
  if(!warm&&index===undefined)notice(text("progress.pool.gitless"));
  for(const folder of index?.walked??[])notice(text("progress.pool.unlisted",{folder,seconds:STAGE_CLONE_POLICY_V1.listingMilliseconds/1000}));
  const cloneTop=async(source:string,target:string,signal?:AbortSignal):Promise<void>=>{
   mkdirSync(dirname(target),{recursive:true});
   const started=now();
   let reported=started;
   const progress=(count:Readonly<{entries:number}>):void=>{if(now()-reported<TREE_COPY_POLICY_V1.reportMilliseconds)return;reported=now();notice(text("progress.mirroring",{folder:basename(source),entries:count.entries}));};
   const laid=ports.cloneTree?await clone(source,target,signal):await cloneTreeV1(source,target,signal,{progress,trace:treeCopyTraceV1()});
   throwIfCancelled(signal);
   if(!laid)await landCloneTreeV1(source,target,signal);
   notice(text("progress.mirrored",{folder:basename(source),seconds:seconds(started,now)}));
  };
  const cloning:StageSyncHooksV1=whole===undefined?hooks:{...hooks,clone:(source,target,relative)=>whole(relative)&&clone(source,target,request.signal)};
  const bring=async(refresh:boolean):Promise<void>=>{
   const real=stageRealFoldersV1(request.root,overlay,changeset,rule,plan,request.signal,notice,request.language,false,refresh?hooks:cloning,()=>stageOmittedV1(request.root,overlay,[...named,...staged],omitted,hooks,plan.linked,request.signal));
   const update=async(source:string,target:string,signal?:AbortSignal):Promise<void>=>{
    if(plan.mode==="journal"&&existsSync(target)&&lstatSync(target).isDirectory()){await stageSyncRowsV1(request.root,overlay,basename(source),plan.rows,()=>false,cancelFault,signal,{pace});return;}
    await landUpdateTreeV1(source,target,signal,undefined,pace);
   };
   let settled=false;
   const settle=async():Promise<void>=>{settled=true;await real.restore();};
   try{await (ports.build??landBuildOverlayV1)(request.root,overlay,real.outside,{update,settle,loose:(count,link,name)=>notice(landTextV1(request.language,"overlay.member-loose",{count,link,name})),mirrored:new Set(rule.realFolders),warm:refresh,mark:false,clone:cloneTop,changed:()=>plan.mode==="journal"?[...plan.rows,...[...previous,...staged].map(path=>["m",0,path] as const)]:undefined,phase:(name,spent)=>{if(spent>=1)notice(text("progress.phase",{name,seconds:spent}));},...request.signal?{signal:request.signal}:{}},stageLandPolicyV1(policy,rule));}
   finally{if(!settled)await real.restore();}
   throwIfCancelled(request.signal);
  };
  await bring(warm);
  if(!warm&&index!==undefined&&plan.cursor!==undefined&&journal!==null){
   const answer=await journal.since(plan.cursor,[""],request.signal).catch(()=>undefined);
   let differing:readonly string[]=[];
   if(answer?.exact){
    const rows=answer.rows.filter(row=>row[2]!==""&&!wanted.has(row[2]));
    for(const top of new Set(rows.map(row=>row[2].split("/")[0]!)))if(existsSync(join(overlay,top)))await stageSyncRowsV1(request.root,overlay,top,rows,rule.realFolders.includes(top)?plan.linked:()=>false,cancelFault,request.signal,hooks);
    for(const entry of changeset.entries){const path=join(overlay,entry.path);if(entry.op==="write")landReplaceOverlayFileV1(path,changeset.bytes.get(entry.path)!);else rmSync(path,{force:true});}
    const skipped=(path:string):boolean=>omit(path)||wanted.has(path)||path.split("/").includes("node_modules")||!tops.has(path.split("/")[0]!);
    differing=await stageCloneProofV1(request.root,overlay,index.tracked,rows.map(row=>row[2]),skipped,since,pace,cancelFault,request.signal);
    plan=Object.freeze({...plan,cursor:answer.cursor});
    const strays=await stageCloneStraysV1(overlay,index.tracked,rule.realFolders,omit,pace,cancelFault,request.signal);
    notice(text("progress.pool.strays",{count:strays.length,paths:strays.slice(0,5).join(", ")||"-"}));
    if(!differing.length)notice(text("progress.pool.first",{count:index.tracked.length}));
   }
   if(!answer?.exact||differing.length){
    notice(answer?.exact?text("progress.pool.proof",{count:differing.length,path:differing[0]!}):text("progress.sync.full",{reason:reason(answer?.reason??"unreachable")}));
    await bring(true);
   }
  }
  if(warm){
   const checking=now();
   let differing=await stageProofV1(judge(),previous,since);
   proving+=now()-checking;
   notice(text("progress.pool.proven",{count:previous.length,seconds:Math.round(proving/100)/10}));
   if(differing.length){
    notice(text("progress.pool.proof",{count:differing.length,path:differing[0]!}));
    plan=Object.freeze({mode:"full" as const,reason:"proof",...plan.cursor===undefined?{}:{cursor:plan.cursor},linked:plan.linked,walk:plan.walk});
    await stageRestoreV1(judge(),differing);await bring(true);
    differing=await stageProofV1(judge(),previous,since);
    if(differing.length)throw refuseStageRunV1("refused","proof.differs",{overlay,count:differing.length,path:differing[0]!});
   }
  }
  await stageProvideOmittedV1(request.root,overlay,named,omitted,request.signal);
  const cursor=plan.cursor??{epoch:"0".repeat(16),seq:0},built={version:1 as const,epoch:cursor.epoch,seq:cursor.seq,at:now(),roots:rule.realFolders,staged,open:true};
  writeStageSyncManifestV1(manifest,built);
  writeStagePoolMarkerV1(overlay,{files:listed.files||pace.files,folders:listed.folders||pace.folders,epoch:built.epoch,seq:built.seq,at:built.at});
  notice(text("progress.sync.done",{seconds:seconds(begin,now)}));
  notice(text("progress.pool.judged",{files:pace.files,folders:pace.folders,seconds:seconds(begin,now)}));
  landMarkGatesV1(overlay);
  return await body(overlay,changeset,policy,release);
 }finally{await release();}
}

/** 🩹️ What a patch overlay hands its body: the read patch stage and whether the live door of the checkout compiled it (then the cache and tickets folders of `patchLiveOmit` are not in the overlay). */
export type StagePatchOverlayV1=Readonly<{patch:ReturnType<typeof readPatchStageV1>;live:boolean}>;

/** 🩹️ Builds the owned, throw-away overlay of a patch stage (`patch-stage.json`, never `stage.json` as well): the stage is read and its pinned inputs and preimages are checked before anything is written, the overlay folder must not exist yet and its `.real` sibling is created exclusively and kept by physical identity, the live checkout is mirrored with the patched files on top (the folders `patchLiveOmit` are left out when the live door runs it, and the run is refused when the door changed meanwhile), and the sources and the pinned inputs are checked again, in the overlay too, before `body` runs; the overlay is removed afterwards, whatever happened, and a foreign folder is never touched.
 * @see ./🩹️patch/🟦️.ts the patch stage
 * @see ./🧬️schema/🔣️.json `patchLiveOmit` */
export async function withPatchOverlayV1<T>(request:StageRunRequestV1,ports:StageRunPortsV1,door:(overlay:string)=>"live"|"overlay",body:(overlay:string,stage:StagePatchOverlayV1,policy:LandPolicyV1)=>Promise<T>):Promise<T>{
 const policy=ports.policy??readLandPolicyV1(),notice=request.notice??(()=>{}),text=(key:StageRunTextKeyV1,values:Record<string,string|number>={})=>stageRunTextV1(request.language,key,values),now=ports.now??Date.now,rule=ports.rule??STAGE_RUN_PROTOCOL_V1;
 if(!existsSync(request.directory)||!statSync(request.directory).isDirectory())throw refuseStageRunV1("missing","stage.missing",{directory:request.directory});
 const directory=realpathSync(request.directory),patch=readPatchStageV1(request.root,directory,policy);
 if(ports.overlayBase===undefined)machineStateUnindexedV1(landOverlayBaseV1(request.root,request.environment));
 const overlay=stageOverlayPathV1(ports.overlayBase??landOverlayBaseV1(request.root,request.environment),directory,patch.changeset.stage.lane,ports.rule),release=stageOverlayLockV1(overlay);
 try{
  if(lstatSync(overlay,{throwIfNoEntry:false})!==undefined)throw Error("patch overlay is not owned");
  try{
   const live=door(overlay)==="live",omitted=new Set<string>(live?rule.patchLiveOmit:[]),begin=now();
   notice(text("progress.overlay",{directory:overlay,mode:text("mode.cold")}));
   throwIfCancelled(request.signal);
   const reason=(code:string,detail?:string):string=>stageRunReasonV1(request.language,code,detail);
   const walked=await stagePlanSyncV1({manifest:overlay+STAGE_SYNC_POLICY_V1.manifestSuffix,journal:null,warm:false,resync:true,names:rule.mirrorSkip,walked:[],now,render:reason,...request.signal?{signal:request.signal}:{}});
   const plan=Object.freeze({...walked,linked:(relative:string):boolean=>omitted.has(relative.replaceAll("\\","/"))||walked.linked(relative)}) as StageSyncPlanV1;
   notice(text("progress.sync.full",{reason:plan.mode==="full"?plan.reason:""}));
   throwIfCancelled(request.signal);
   const real=stageRealFoldersV1(request.root,overlay,patch.changeset,rule,plan,request.signal,notice,request.language,true);
   try{await (ports.build??landBuildOverlayV1)(request.root,overlay,real.outside,{...request.signal?{signal:request.signal}:{}},stageLandPolicyV1(policy,rule));}
   finally{await real.restore();}
   throwIfCancelled(request.signal);
   for(const path of omitted){const target=join(overlay,path),held=lstatSync(target,{throwIfNoEntry:false});if(held?.isSymbolicLink())unlinkSync(target);else if(held!==undefined)rmSync(target,{recursive:true,force:true});}
   notice(text("progress.sync.done",{seconds:seconds(begin,now)}));
   patch.verify();patch.verifyInputs(overlay);
   if((door(overlay)==="live")!==live)throw Error("patch live door changed");
   return await body(overlay,{patch,live},policy);
  }finally{await landRemoveOverlayV1(overlay,{},policy);}
 }finally{release();}
}

/** 📍️ The checkout-relative paths named on the command line, each checked to exist in the overlay (staged or live). */
function namedFilesV1(request:StageRunRequestV1,overlay:string,policy:LandPolicyV1):readonly string[]{
 return request.files.map(file=>{
  const path=landPathV1(request.root,request.cwd??process.cwd(),file,policy);
  if(!existsSync(join(overlay,path)))throw omittedBelowV1(path)?refuseStageRunV1("missing","omitted.missing",{path,list:OMITTED_FOLDERS_FILE_V1}):refuseStageRunV1("missing","file.missing",{file:path});
  return path;
 });
}

/** 🧯️ The hint lines for output that reports a path below a left-out folder as not found. */
export const stageOmittedHintsV1=(lines:readonly string[],language:StageRunLanguageV1,rule:OmittedFoldersV1=OMITTED_FOLDERS_V1):readonly string[]=>omittedFailuresV1(lines,rule).map(path=>stageRunTextV1(language,"omitted.missing",{path,list:OMITTED_FOLDERS_FILE_V1}));

const seconds=(begin:number,now:()=>number):number=>Math.round((now()-begin)/100)/10;

/** 🔢️ Counted cases as the lines show them; `?` for a count nobody gave. */
const countedV1=(counts:LandTestCountsV1|undefined):Record<string,string|number>=>({passed:counts?.passed??"?",failed:counts?.failed??"?",skipped:counts?.skipped??"?"});
/** 🕳️ The one count the sentences of a file that showed nothing name. */
const skippedV1=(counts:LandTestCountsV1|undefined):Record<string,number>=>({skipped:counts?.skipped??0});
/** 🗣️ The line of a verdict a worker gave: green, red, or that skipped cases alone show nothing. */
const stageVerdictLineV1=(language:StageRunLanguageV1,verdict:StageFleetVerdictV1,staged:string):string=>stageRunTextV1(language,!verdict.passed?"fleet.counted.failed":landNothingShownV1(verdict.counts)?"fleet.nothing":"fleet.counted.passed",{file:verdict.file,worker:verdict.worker,seconds:verdict.seconds,text:staged,...verdict.passed&&landNothingShownV1(verdict.counts)?skippedV1(verdict.counts):countedV1(verdict.counts)});

/** 📨️ Offers the files to the fleet; nothing when this run has no fleet (`remote: null`, or a replaced test runner without a fleet of its own). */
function stageOffersV1(request:StageRunRequestV1,ports:StageRunPortsV1,changeset:LandChangesetV1,files:readonly string[],policy:LandPolicyV1):StageFleetOffersV1|undefined{
 const port=ports.remote===undefined?ports.tests===undefined?landRemoteFleetV1(request.root,request.environment,{},policy):undefined:ports.remote??undefined;
 if(port===undefined||!files.length||ports.remote===undefined&&request.environment[policy.gates.remote.variable]==="never")return undefined;
 const staged=stagedTextDigestV1(changeset.entries).slice(0,12),notice=request.notice??(()=>{}),told=(verdict:StageFleetVerdictV1):void=>notice(stageVerdictLineV1(request.language,verdict,staged));
 const allowed=files.filter(file=>!landBannedOnWorkerV1(realpathSync(request.root),realpathSync(request.root),[file],request.language));
 if(!allowed.length)return undefined;
 notice(stageRunTextV1(request.language,"fleet.offered",{count:allowed.length}));
 return stageFleetOffersV1({files:allowed,changeset,language:request.language,notice,answered:told,...request.signal?{signal:request.signal}:{}},port,policy,ports.fleet??STAGE_FLEET_POLICY_V1,ports.now);
}

/** 📍️ The named files as checkout paths when each is a test this stage or the live tree holds; nothing otherwise, then the overlay names what is wrong. */
function stageNamedV1(request:StageRunRequestV1,changeset:LandChangesetV1,policy:LandPolicyV1):readonly string[]|undefined{
 const operations=new Map(changeset.entries.map(entry=>[entry.path,entry.op]));
 try{const paths=request.files.map(file=>landPathV1(request.root,request.cwd??process.cwd(),file,policy));return paths.length&&paths.every(path=>operations.get(path)==="write"||operations.get(path)===undefined&&existsSync(join(request.root,path)))?paths:undefined;}catch{return undefined;}
}

/** 🧪️ `repo stage test`: offers the files to workers first and prepares an overlay only for what they leave; runs the named test files (without names: every declared test of the staged paths and, as it runs on this machine only, the nearest affected ones up to the hub's share of the land check's plan; the rest is named by why, and a selection that cannot be made leaves the run unverified) one by one in the overlay with the harness of the land check (`repo test-file` of the overlay, the machine state of the live checkout), with a progress line per file and cancellation between files. */
export async function stageTestV1(request:StageRunRequestV1,ports:StageRunPortsV1={},now:()=>number=Date.now):Promise<StageRunResultV1>{
 const begin=now(),notice=request.notice??(()=>{}),text=(key:Parameters<typeof stageRunTextV1>[1],values:Record<string,string|number>={})=>stageRunTextV1(request.language,key,values);
 if(!existsSync(request.directory)||!statSync(request.directory).isDirectory())throw refuseStageRunV1("missing","stage.missing",{directory:request.directory});
 const early=landChangesetV1(realpathSync(request.directory),ports.policy??readLandPolicyV1()),named=stageNamedV1(request,early,ports.policy??readLandPolicyV1());
 let offers=named===undefined?undefined:stageOffersV1(request,ports,early,named,ports.policy??readLandPolicyV1());
 const staged=stagedTextDigestV1(early.entries).slice(0,12),answered=(verdict:StageFleetVerdictV1):readonly string[]=>[stageVerdictLineV1(request.language,verdict,staged),...verdict.passed?[]:verdict.lines];
 try{
 if(offers!==undefined&&named!==undefined){
  await offers.settled();
  if(named.every(file=>offers!.verdicts.has(file))){
   const rows=named.map(file=>offers!.verdicts.get(file)!);
   return {version:1,command:"test",stage:request.directory,overlay:"",status:request.signal?.aborted?"cancelled":!rows.every(row=>row.passed)?"failed":rows.some(row=>landNothingShownV1(row.counts))?"nothing":"passed",seconds:seconds(begin,now),lines:rows.flatMap(answered)} as StageRunResultV1;
  }
  if(!request.signal?.aborted)notice(text("fleet.here",{count:named.filter(file=>!offers!.verdicts.has(file)).length}));
 }
 return await withStageOverlayV1(request,ports,async(overlay,changeset,policy)=>{
  let files=namedFilesV1(request,overlay,policy),unselected:string|undefined,omitted:readonly string[]=[],unplaced:readonly string[]=[];
  if(!files.length){
   const declared=landDeclaredTestsV1(overlay,changeset);
   let affected:readonly string[]=[];
   if(policy.gates.affected)try{affected=(await (ports.affected??landAffectedTestsV1)({overlay,paths:changeset.entries.map(entry=>entry.path),...request.signal?{signal:request.signal}:{}})).filter(file=>!declared.includes(file));}catch(error){if(!request.signal?.aborted)unselected=text("progress.unselected",{reason:String((error as Error).message??error).split("\n",1)[0]!});if(unselected!==undefined)notice(unselected);}
   const plan=landTestPlanV1(declared,affected,landAffectedLimitV1(),policy.gates.maximumTests);const hub=landHubTestsV1(declared,plan,policy.gates.maximumTests);files=plan.run.filter(file=>hub.has(file));omitted=plan.omitted;unplaced=plan.run.filter(file=>!hub.has(file));
  }
  await stageProvideOmittedV1(request.root,overlay,files,ports.omitted??OMITTED_FOLDERS_V1,request.signal);
  const lines:string[]=[],run=ports.tests??landTestsV1,state=machinePathV1(realpathSync(request.root),".cache");
  if(!files.length)return {version:1,command:"test",stage:request.directory,overlay,status:unselected===undefined?"failed":"unverified",seconds:seconds(begin,now),lines:[unselected??text("none.tests")]} as StageRunResultV1;
  if(unselected!==undefined)lines.push(unselected);
  for(const [why,left] of [["limit",omitted],["no-worker",unplaced]] as const)if(left.length){const line=text(why==="limit"?"progress.omitted":"progress.unplaced",{count:left.length,list:landWriteOmittedV1(landCacheDirectoryV1(request.root,request.environment,policy),changeset.stage.id,left,why)});lines.push(line);notice(line);}
  offers??=stageOffersV1(request,ports,changeset,files,policy);
  notice(text("progress.tests",{count:files.length}));
  let failed=false,unverified=unselected!==undefined,banned=false,nothing=false;
  for(const [index,file] of files.entries()){
   if(request.signal?.aborted)break;
   const there=offers?.take(file);
   if(there!==undefined){lines.push(...answered(there));failed||=!there.passed;nothing||=landNothingShownV1(there.counts);continue;}
   notice(text("progress.test",{index:index+1,count:files.length,file}));
   const outcome:LandTestOutcomeV1=await run({overlay,machineRoot:realpathSync(request.root),state,language:request.language,notice,files:[file],...request.signal?{signal:request.signal}:{}});
   lines.push(...landIncompleteTestLinesV1(request.language,outcome.notVerified??[],[],outcome.expired??[]),...outcome.lines);
   if(outcome.counts!==undefined)lines.push(text(landNothingShownV1(outcome.counts)?"here.nothing":"here.counts",{file,...landNothingShownV1(outcome.counts)?skippedV1(outcome.counts):countedV1(outcome.counts)}));
   nothing||=landNothingShownV1(outcome.counts);
   const incomplete=outcome.unverified===true||Boolean(outcome.notVerified?.some(row=>!row.banned))||Boolean(outcome.expired?.length);
   banned ||= Boolean(outcome.notVerified?.some(row=>row.banned));
   unverified ||= incomplete;
   failed ||= Boolean(outcome.failures?.length)||(!outcome.passed&&!incomplete);
  }
  const status=request.signal?.aborted?"cancelled":failed?"failed":unverified?"unverified":banned?"banned":nothing?"nothing":"passed";
  return {version:1,command:"test",stage:request.directory,overlay,status,seconds:seconds(begin,now),lines:[...lines,...stageOmittedHintsV1(lines,request.language)]} as StageRunResultV1;
 });
 }finally{offers?.close();}
}

/** 🔬️ `repo stage typecheck`: type-checks the named files (without names: the staged scripts and the importers of the deleted ones) and their importers in the overlay with the type check of the land gate (the aliases and dependency links of the overlay). */
export async function stageTypecheckV1(request:StageRunRequestV1,ports:StageRunPortsV1={},now:()=>number=Date.now):Promise<StageRunResultV1>{
 const begin=now(),notice=request.notice??(()=>{}),text=(key:Parameters<typeof stageRunTextV1>[1],values:Record<string,string|number>={})=>stageRunTextV1(request.language,key,values);
 return withStageOverlayV1(request,ports,async(overlay,changeset,policy)=>{
  const named=namedFilesV1(request,overlay,policy),files=named.length?named:landCheckedScriptsV1(overlay,changeset,landCacheDirectoryV1(request.root,request.environment,policy),policy);
  if(!files.length)return {version:1,command:"typecheck",stage:request.directory,overlay,status:"failed",seconds:seconds(begin,now),lines:[text("none.typecheck")]} as StageRunResultV1;
  notice(text("progress.typecheck",{count:files.length}));
  const outcome=await (ports.typecheck??landTypecheckV1)(overlay,files,request.language,request.signal);
  return {version:1,command:"typecheck",stage:request.directory,overlay,status:request.signal?.aborted?"cancelled":outcome.passed?"passed":"failed",seconds:seconds(begin,now),lines:[...outcome.lines,...stageOmittedHintsV1(outcome.lines,request.language)]} as StageRunResultV1;
 });
}
