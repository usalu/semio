import {preparePersistentPhysicalLockV1} from "../../../../../../../🔨️modules/🏃️process/🔒️leases/📁️physical/🟦️.ts";
import {createHash} from "node:crypto";
import {existsSync,lstatSync,mkdirSync,realpathSync,renameSync,rmSync,statSync,unlinkSync,writeFileSync} from "node:fs";
import {basename,dirname,join,resolve} from "node:path";
import {landCacheDirectoryV1,landBaseProblemsV1,landChangesetV1,landPathV1,readLandPolicyV1,readLandStageV1,type LandChangesetV1,type LandPolicyV1} from "../🟦️.ts";
import {landOverlayBaseV1} from "../🏠️overlay-base/🟦️.ts";
import {landBindDependenciesV1,landBuildOverlayV1,landOverlayMarkerV1,landRemoveOverlayV1,landUpdateTreeV1} from "../🪟️overlay/🟦️.ts";
import {readPatchStageV1} from "./🩹️patch/🟦️.ts";
import {connectChangeJournalV1} from "../../🏡️resident/📜️journal/🟦️.ts";
import {STAGE_SYNC_POLICY_V1,readStageSyncManifestV1,stageKeepSyncManifestV1,stagePlanSyncV1,stageSyncRowsV1,stageSyncTreeV1,writeStageSyncManifestV1,type StageSyncJournalV1,type StageSyncPlanV1} from "./🔁️change-sync/🟦️.ts";
import {landIncompleteTestLinesV1,landAffectedTestsV1,landCheckedScriptsV1,landDeclaredTestsV1,landTypecheckV1,landTestsV1,type LandGatePortsV1,type LandTestOutcomeV1} from "../🔬️gates/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import {machineStateUnindexedV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {refuseStageRunV1,stageRunReasonV1,stageRunTextV1,type StageRunTextKeyV1} from "./📖️texts/🟦️.ts";
import {machinePathV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";

/** 🏷️ The declared protocol of a stage overlay (`./🧬️schema/🔣️.json`). */
export const STAGE_RUN_PROTOCOL_V1=Object.freeze({...schema.definitions.Protocol.const});
/** 🔤️ The language of the texts of a run. */
export type StageRunLanguageV1="en"|"de";
/** 🎬️ The commands of `repo stage`. */
export type StageRunCommandV1="test"|"typecheck"|"lock"|"cargo"|"quickcheck";
/** 🧾️ The verdict of a run: a result of the land check, named by the command that ran. */
export type StageRunResultV1=Readonly<{version:1;command:StageRunCommandV1;stage:string;overlay:string;status:"passed"|"failed"|"unverified"|"cancelled";seconds:number;lines:readonly string[]}>;
/** 🔌️ The seams of a run; tests replace them, the defaults are the land gates. */
export type StageRunPortsV1=Readonly<Pick<LandGatePortsV1,"tests"|"typecheck"|"affected">&{build?:typeof landBuildOverlayV1;policy?:LandPolicyV1;overlayBase?:string;rule?:typeof STAGE_RUN_PROTOCOL_V1;journal?:StageSyncJournalV1|null;now?:()=>number}>;
/** 🎛️ What one run needs besides its ports. */
export type StageRunRequestV1=Readonly<{root:string;directory:string;files:readonly string[];language:StageRunLanguageV1;environment:NodeJS.ProcessEnv;cwd?:string;notice?:(line:string)=>void;signal?:AbortSignal;resync?:boolean}>;

/** 🏷️ The name of the overlay of one stage: the lane (letters, digits and `._-`, at most 16 characters) and the first 6 hex of the SHA-256 of the absolute stage folder, so one stage is always one warm overlay.
 * @see ./🧪️tests/🐍️overlay-path.py the Python oracle of the mapping */
export function stageOverlayNameV1(directory:string,lane:string,rule:typeof STAGE_RUN_PROTOCOL_V1=STAGE_RUN_PROTOCOL_V1):string{
 const label=lane.replace(/[^A-Za-z0-9._-]+/gu,"-").replace(/^[^A-Za-z0-9]+/u,"").slice(0,rule.maximumLabelCharacters)||rule.fallbackLabel;
 return rule.prefix+label+"-"+createHash("sha256").update(directory,"utf8").digest("hex").slice(0,rule.hashCharacters);
}

/** 🗂️ The overlay folder of a stage below the overlay base of its checkout; refused when the path outgrows the declared maximum. */
export function stageOverlayPathV1(base:string,directory:string,lane:string,rule:typeof STAGE_RUN_PROTOCOL_V1=STAGE_RUN_PROTOCOL_V1):string{
 const overlay=join(base,stageOverlayNameV1(directory,lane,rule));
 if(overlay.length>rule.maximumOverlayCharacters)throw refuseStageRunV1("invalid","overlay.too-long",{overlay,length:overlay.length,maximum:rule.maximumOverlayCharacters});
 return overlay;
}

/** 🔒️ Holds the stage writer until release or process exit. */
export function stageOverlayLockV1(overlay:string):()=>void{
 const writer=preparePersistentPhysicalLockV1(overlay+STAGE_RUN_PROTOCOL_V1.writerLockSuffix);
 try{
  if(!writer.tryLock("exclusive"))throw refuseStageRunV1("refused","overlay.busy",{overlay});
  writer.verify();
  return writer.close;
 }catch(error){writer.close();throw error;}
}

/** 🪞️ Mirrors the live folder `source` as a real folder `target`, in place and incrementally (see `stageSyncTreeV1`): a member named in `skip` (dependencies, build output, the repository) is linked to the live one, because such a folder is read-only for tests and a copy of it would cost more than it protects. No folder of the mirror is a link to a folder with sources, so a child process that resolves a sibling path stays inside the overlay. */
export function stageMirrorTreeV1(source:string,target:string,skip:readonly string[],signal?:AbortSignal):void{
 stageSyncTreeV1(source,target,"",relative=>skip.includes(basename(relative)),()=>refuseStageRunV1("cancelled","cancelled"),signal);
}

const cancelFault=():Error=>refuseStageRunV1("cancelled","cancelled");

/** 🆔️ The physical identity (device and inode) of a folder, `undefined` when it is gone. */
const physicalIdentityV1=(path:string):string|undefined=>{const stat=lstatSync(path,{throwIfNoEntry:false});return stat===undefined?undefined:stat.dev+":"+stat.ino;};

/** 🧱️ Makes the sibling folders of the live checkout that the land overlay only links (`realFolders`) real folders of the overlay and puts the staged writes and deletes below them on top; the real folders of an earlier run are set aside while the land build runs (it removes what it does not clone) and put back before they are brought up to date, by the rows of the change journal or by a walk (`plan`). Folders a killed run left set aside replace whatever half folder stands in the overlay, and `unsynced` drops the sync record before a folder is mirrored from nothing, so that a partial mirror is never taken for a complete one.
 * @see ./🧪️tests/📌️interrupted-run/🟦️.ts */
function stageRealFoldersV1(root:string,overlay:string,changeset:LandChangesetV1,rule:typeof STAGE_RUN_PROTOCOL_V1,plan:StageSyncPlanV1,signal:AbortSignal|undefined,notice:(line:string)=>void,language:StageRunLanguageV1,exclusive:boolean=false,unsynced:()=>void=()=>{}):Readonly<{outside:LandChangesetV1;restore:()=>void}>{
 const keep=overlay+rule.realSuffix,inside=(path:string):boolean=>rule.realFolders.includes(path.split("/")[0]!);
 const outside=Object.freeze({...changeset,entries:Object.freeze(changeset.entries.filter(entry=>!inside(entry.path)))}) as LandChangesetV1;
 if(exclusive){mkdirSync(dirname(keep),{recursive:true});mkdirSync(keep);}else{
  for(const name of rule.realFolders)if(lstatSync(join(keep,name),{throwIfNoEntry:false})?.isDirectory()){rmSync(join(overlay,name),{recursive:true,force:true});renameSync(join(keep,name),join(overlay,name));}
  rmSync(keep,{recursive:true,force:true});mkdirSync(keep,{recursive:true});
 }
 const identity=exclusive?physicalIdentityV1(keep):undefined;
 for(const name of rule.realFolders)if(lstatSync(join(overlay,name),{throwIfNoEntry:false})?.isDirectory())renameSync(join(overlay,name),join(keep,name));
 return {outside,restore:()=>{
  if(identity!==undefined&&physicalIdentityV1(keep)!==identity)throw Error("patch real identity changed");
  try{
   for(const name of rule.realFolders){
    const source=join(root,name),target=join(overlay,name),held=lstatSync(target,{throwIfNoEntry:false});
    if(held?.isSymbolicLink())rmSync(target,{force:true});
    if(!existsSync(join(keep,name))&&!existsSync(target)&&!existsSync(source))continue;
    const warm=existsSync(join(keep,name));
    if(warm){rmSync(target,{recursive:true,force:true});renameSync(join(keep,name),target);}
    if(existsSync(source)&&statSync(source).isDirectory()){
     if(!warm)unsynced();
     notice(stageRunTextV1(language,"progress.mirror",{folder:name}));
     if(plan.mode==="journal"&&warm){stageSyncRowsV1(root,overlay,name,plan.rows,plan.linked,cancelFault,signal);for(const walk of plan.walk)if(walk.split("/")[0]===name)stageSyncTreeV1(join(root,walk),join(overlay,walk),walk,plan.linked,cancelFault,signal);}
     else stageSyncTreeV1(source,target,name,plan.linked,cancelFault,signal);
    }
   }
   for(const entry of changeset.entries)if(inside(entry.path)){
    const path=join(overlay,entry.path);
    if(entry.op==="write"){mkdirSync(dirname(path),{recursive:true});rmSync(path,{force:true});writeFileSync(path,changeset.bytes.get(entry.path)!);}else rmSync(path,{force:true});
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

/** 📌️ Binds the installed packages of every real folder to the overlay: `stageSyncTreeV1` links a nested `node_modules` to the live checkout, whose workspace packages resolve into live sources instead of the sources of the overlay.
 * @see ../🪟️overlay/🟦️.ts `landBindDependenciesV1` */
export function stageBindNestedDependenciesV1(root:string,overlay:string,policy:LandPolicyV1=readLandPolicyV1()):void{
 for(const folder of STAGE_RUN_PROTOCOL_V1.realFolders)if(statSync(join(root,folder,"node_modules"),{throwIfNoEntry:false})?.isDirectory()&&existsSync(join(overlay,folder)))landBindDependenciesV1(root,overlay,policy,folder);
}

/** 🧱️ Brings the warm overlay of a stage up to date with live plus stage (the build of the land check: the first run clones, later runs refresh only what changed: the rows of the change journal since the last complete sync, or a walk when the journal cannot vouch) and hands it to `body` under the overlay lock. */
export async function withStageOverlayV1<T>(request:StageRunRequestV1,ports:StageRunPortsV1,body:(overlay:string,changeset:LandChangesetV1,policy:LandPolicyV1)=>Promise<T>):Promise<T>{
 const policy=ports.policy??readLandPolicyV1(),notice=request.notice??(()=>{}),text=(key:StageRunTextKeyV1,values:Record<string,string|number>={})=>stageRunTextV1(request.language,key,values),now=ports.now??Date.now;
 if(!existsSync(request.directory)||!statSync(request.directory).isDirectory())throw refuseStageRunV1("missing","stage.missing",{directory:request.directory});
 const directory=realpathSync(request.directory),changeset=landChangesetV1(directory,policy),stage=readLandStageV1(directory);
 if(ports.overlayBase===undefined)machineStateUnindexedV1(landOverlayBaseV1(request.root,request.environment));
 const overlay=stageOverlayPathV1(ports.overlayBase??landOverlayBaseV1(request.root,request.environment),directory,stage.lane,ports.rule),release=stageOverlayLockV1(overlay);
 try{
  const stale=landBaseProblemsV1(request.root,changeset).length;
  if(stale>0)notice(text("progress.stale",{count:stale}));
  const warm=existsSync(join(overlay,landOverlayMarkerV1)),manifest=overlay+STAGE_SYNC_POLICY_V1.manifestSuffix,journal=ports.journal===undefined?connectChangeJournalV1(request.root,request.environment):ports.journal;
  notice(text("progress.overlay",{directory:overlay,mode:text(warm?"mode.warm":"mode.cold")}));
  throwIfCancelled(request.signal);
  const excluder=journal?.excluder()??(()=>false),staged=changeset.entries.map(entry=>entry.path);
  const walked=[...new Set(staged.filter(path=>STAGE_RUN_PROTOCOL_V1.realFolders.includes(path.split("/")[0]!)).flatMap(path=>{const parts=path.split("/");for(let index=2;index<parts.length;index++){const prefix=parts.slice(0,index).join("/");if(excluder(prefix)&&!names.has(basename(prefix)))return [prefix];}return [];}))];
  const reason=(code:string,detail?:string):string=>stageRunReasonV1(request.language,code,detail);
  const begin=now(),plan=await stagePlanSyncV1({manifest,journal,warm,resync:request.resync===true,names:STAGE_RUN_PROTOCOL_V1.mirrorSkip,walked,now,render:reason,...request.signal?{signal:request.signal}:{}});
  writeStageSyncManifestV1(manifest,stageKeepSyncManifestV1(readStageSyncManifestV1(manifest),plan,staged));
  if(plan.mode==="full")notice(text("progress.sync.full",{reason:plan.reason}));
  else notice(text("progress.sync.journal",{rows:plan.rows.length}));
  throwIfCancelled(request.signal);
  const real=stageRealFoldersV1(request.root,overlay,changeset,STAGE_RUN_PROTOCOL_V1,plan,request.signal,notice,request.language,false,()=>writeStageSyncManifestV1(manifest,undefined));
  const update=async(source:string,target:string,signal?:AbortSignal):Promise<void>=>{
   if(plan.mode==="journal"&&existsSync(target)&&lstatSync(target).isDirectory()){stageSyncRowsV1(request.root,overlay,basename(source),plan.rows,()=>false,cancelFault,signal);return;}
   await landUpdateTreeV1(source,target,signal);
  };
  try{await (ports.build??landBuildOverlayV1)(request.root,overlay,real.outside,{update,...request.signal?{signal:request.signal}:{}},stageLandPolicyV1(policy,STAGE_RUN_PROTOCOL_V1));}
  finally{real.restore();}
  stageBindNestedDependenciesV1(request.root,overlay,policy);
  throwIfCancelled(request.signal);
  writeStageSyncManifestV1(manifest,plan.cursor===undefined?undefined:{version:1,epoch:plan.cursor.epoch,seq:plan.cursor.seq,at:now(),roots:STAGE_RUN_PROTOCOL_V1.realFolders,staged});
  notice(text("progress.sync.done",{seconds:seconds(begin,now)}));
  return await body(overlay,changeset,policy);
 }finally{release();}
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
   finally{real.restore();}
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
  if(!existsSync(join(overlay,path)))throw refuseStageRunV1("missing","file.missing",{file:path});
  return path;
 });
}

const seconds=(begin:number,now:()=>number):number=>Math.round((now()-begin)/100)/10;

/** 🧪️ `repo stage test`: runs the named test files (without names: the declared and affected tests of the staged paths, as the land check selects them, at most the declared maximum) one by one in the overlay with the harness of the land check (`repo test-file` of the overlay, checkout-test offload off, the machine state of the live checkout), with a progress line per file and cancellation between files. */
export async function stageTestV1(request:StageRunRequestV1,ports:StageRunPortsV1={},now:()=>number=Date.now):Promise<StageRunResultV1>{
 const begin=now(),notice=request.notice??(()=>{}),text=(key:Parameters<typeof stageRunTextV1>[1],values:Record<string,string|number>={})=>stageRunTextV1(request.language,key,values);
 return withStageOverlayV1(request,ports,async(overlay,changeset,policy)=>{
  let files=namedFilesV1(request,overlay,policy);
  if(!files.length){
   const declared=landDeclaredTestsV1(overlay,changeset);
   let affected:readonly string[]=[];
   if(policy.gates.affected)try{affected=(await (ports.affected??landAffectedTestsV1)({overlay,paths:changeset.entries.map(entry=>entry.path)})).filter(file=>!declared.includes(file));}catch{}
   const all=[...declared,...affected];files=all.slice(0,policy.gates.maximumTests);
   if(all.length>files.length)notice(text("progress.truncated",{count:all.length,maximum:policy.gates.maximumTests}));
  }
  const lines:string[]=[],run=ports.tests??landTestsV1,state=machinePathV1(realpathSync(request.root),".cache");
  if(!files.length)return {version:1,command:"test",stage:request.directory,overlay,status:"failed",seconds:seconds(begin,now),lines:[text("none.tests")]} as StageRunResultV1;
  notice(text("progress.tests",{count:files.length}));
  let failed=false,unverified=false;
  for(const [index,file] of files.entries()){
   if(request.signal?.aborted)break;
   notice(text("progress.test",{index:index+1,count:files.length,file}));
   const outcome:LandTestOutcomeV1=await run({overlay,machineRoot:realpathSync(request.root),state,language:request.language,notice,files:[file],...request.signal?{signal:request.signal}:{}});
   lines.push(...landIncompleteTestLinesV1(request.language,outcome.notVerified??[],[],outcome.expired??[]),...outcome.lines);
   const incomplete=outcome.unverified===true||Boolean(outcome.notVerified?.length)||Boolean(outcome.expired?.length);
   unverified ||= incomplete;
   failed ||= Boolean(outcome.failures?.length)||(!outcome.passed&&!incomplete);
  }
  const status=request.signal?.aborted?"cancelled":failed?"failed":unverified?"unverified":"passed";
  return {version:1,command:"test",stage:request.directory,overlay,status,seconds:seconds(begin,now),lines} as StageRunResultV1;
 });
}

/** 🔬️ `repo stage typecheck`: type-checks the named files (without names: the staged scripts and the importers of the deleted ones) and their importers in the overlay with the type check of the land gate (the aliases and dependency links of the overlay). */
export async function stageTypecheckV1(request:StageRunRequestV1,ports:StageRunPortsV1={},now:()=>number=Date.now):Promise<StageRunResultV1>{
 const begin=now(),notice=request.notice??(()=>{}),text=(key:Parameters<typeof stageRunTextV1>[1],values:Record<string,string|number>={})=>stageRunTextV1(request.language,key,values);
 return withStageOverlayV1(request,ports,async(overlay,changeset,policy)=>{
  const named=namedFilesV1(request,overlay,policy),files=named.length?named:landCheckedScriptsV1(overlay,changeset,landCacheDirectoryV1(request.root,request.environment,policy),policy);
  if(!files.length)return {version:1,command:"typecheck",stage:request.directory,overlay,status:"failed",seconds:seconds(begin,now),lines:[text("none.typecheck")]} as StageRunResultV1;
  notice(text("progress.typecheck",{count:files.length}));
  const outcome=await (ports.typecheck??landTypecheckV1)(overlay,files,request.language,request.signal);
  return {version:1,command:"typecheck",stage:request.directory,overlay,status:request.signal?.aborted?"cancelled":outcome.passed?"passed":"failed",seconds:seconds(begin,now),lines:outcome.lines} as StageRunResultV1;
 });
}
