import {profilePhaseV1} from "../../⏱️profile/🟨️.mjs";
import generatedDependencySchema from "./🧬️schema/🔣️.json" with {type:"json"};
import {spawn} from "node:child_process";
import {createHash,randomBytes} from "node:crypto";
import {constants,copyFileSync,existsSync,lstatSync,mkdirSync,readdirSync,readlinkSync,realpathSync,renameSync,rmSync,statSync,symlinkSync,unlinkSync,utimesSync,writeFileSync,type Dirent} from "node:fs";
import {cp,rm} from "node:fs/promises";
import {basename,dirname,isAbsolute,join,relative,resolve,sep} from "node:path";
import {readLandPolicyV1,type LandChangesetV1,type LandPolicyV1} from "../🟦️.ts";
import {landLiveTextV1} from "../📖️live-read/🟦️.ts";
import {javascriptLockInputFilesV1} from "../../../⚡️caching/🚀️bootstrap/📦️dependencies/🔒️lock-sync/🟦️.ts";
import {GlobV1} from "../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🌐️glob/🟦️.ts";
import {runtimeParseTomlV1} from "../../../../../../../📦️packages/🟦️typescript/⚙️runtime/📄️parse/🟦️.ts";
import type {ChangeRowV1} from "../../../../../../../🔨️modules/📁️filesystem/🧾️observation/📜️changes/🟦️.ts";
import {validateJsonSchemaSubset} from "../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {landTiedChildV1} from "../✂️child/🟦️.ts";
import {landCopyInputsV1} from "../📥️inputs/🟦️.ts";
import {stageBreatheV1,stageSyncPaceV1,type StageSyncPaceV1} from "../🎭️stage-run/🔁️change-sync/🟦️.ts";
import {writeLandCheckoutRecordV1} from "../🏷️checkout/🟦️.ts";
import {refuseLandV1} from "../📖️texts/🟦️.ts";
import {sleepUnlessAborted} from "../../../../../../../🔨️modules/⏳️async/📦️packages/🟦️typescript/🔔️event-wait/🟦️.ts";
import { refuseBuildV1 } from "../../📖️texts/🟦️.ts";
import {cpSync} from "node:fs";

/** 🔌️ The dependencies of overlay creation and cleanup. */
export type LandOverlayPortsV1=Readonly<{loose?:LandLooseLinksV1["notice"];settle?:()=>Promise<void>;mirrored?:ReadonlySet<string>;changed?:()=>readonly ChangeRowV1[]|undefined;phase?:(name:string,seconds:number)=>void;warm?:boolean;mark?:boolean;update?:(source:string,target:string,signal?:AbortSignal)=>Promise<void>;synced?:(name:string)=>void;clone?:(source:string,target:string,signal?:AbortSignal)=>Promise<void>;remove?:(path:string)=>void;sleep?:(milliseconds:number,signal?:AbortSignal)=>Promise<void>;signal?:AbortSignal}>;

/** 🏃️ Waits for a child process and collects its output. */
export const landSpawnWaitV1=(command:string,args:readonly string[],options:Readonly<{cwd?:string;signal?:AbortSignal;environment?:NodeJS.ProcessEnv}>):Promise<Readonly<{status:number|null;output:string}>>=>new Promise((finish,fail)=>{
 const child=spawn(command,[...args],{cwd:options.cwd,stdio:["ignore","pipe","pipe"],env:options.environment??process.env,windowsHide:true,detached:process.platform!=="win32"}),tied=landTiedChildV1(child,options.signal);
 let output="";
 child.stdout.on("data",chunk=>{output+=chunk;});child.stderr.on("data",chunk=>{output+=chunk;});
 child.on("error",error=>{tied.ended();fail(error);});
 child.on("close",status=>{tied.ended();if(options.signal?.aborted)fail(options.signal.reason);else finish({status,output});});
});

/** 🔗️ Makes `path` a link to `target` and never fails because it exists: a link that already points there is kept, a link to another target is replaced atomically (a temporary link renamed over it, so a reader never sees a missing link), a file or folder in the way is removed first. */
export function landSymlinkV1(target:string,path:string,type?:"junction"|"dir"|"file"):void{
 const held=lstatSync(path,{throwIfNoEntry:false});
 if(held?.isSymbolicLink()&&readlinkSync(path)===target)return;
 if(held!==undefined&&!held.isSymbolicLink())rmSync(path,{recursive:true,force:true});
 if(held?.isSymbolicLink()){
  const temporary=`${path}.${process.pid}.tmp`;
  rmSync(temporary,{force:true});symlinkSync(target,temporary,type);renameSync(temporary,path);return;
 }
 symlinkSync(target,path,type);
}

const containsV1=(root:string,path:string):boolean=>{const part=relative(root,path);return part===""||!isAbsolute(part)&&part!==".."&&!part.startsWith("..\\")&&!part.startsWith("../");};
const canonicalV1=(path:string):string=>{
 let current=resolve(path);const suffix:string[]=[];
 while(lstatSync(current,{throwIfNoEntry:false})===undefined){const parent=dirname(current);if(parent===current)throw refuseBuildV1("failed","land.tree-clone-path-has-no-existing-ancestor");suffix.unshift(basename(current));current=parent;}
 try{return resolve(realpathSync(current),...suffix);}catch(error){
  if(suffix.length!==0||(error as NodeJS.ErrnoException).code!=="ENOENT"||!lstatSync(current).isSymbolicLink())throw error;
  return join(realpathSync(dirname(current)),basename(current));
 }
};

/** 🛡️ Checks source existence and resolved root separation before a clone may replace its destination. */
export function requireDisjointCloneRootsV1(source:string,target:string):void{
 lstatSync(source);
 const from=canonicalV1(source),to=canonicalV1(target);
 if(containsV1(from,to)||containsV1(to,from))throw refuseBuildV1("invalid","land.tree-clone-source-and-target-overlap");
}

/** 🪞️ Clones a tree copy-on-write where the file system can (APFS `cp -c`, reflink `cp`), else copies it. */
export async function landCloneTreeV1(source:string,target:string,signal?:AbortSignal,platform:string=process.platform):Promise<void>{
 signal?.throwIfAborted();
 requireDisjointCloneRootsV1(source,target);
 mkdirSync(dirname(target),{recursive:true});
 try{
  const run=platform==="darwin"?await landSpawnWaitV1("cp",["-cR",source,target],{signal}):platform==="linux"?await landSpawnWaitV1("cp",["-a","--reflink=auto",source,target],{signal}):{status:1,output:""};
  signal?.throwIfAborted();
  if(run.status===0)return;
 }catch{signal?.throwIfAborted();}
 await rm(target,{recursive:true,force:true});
 await cp(source,target,{recursive:true,mode:constants.COPYFILE_FICLONE,verbatimSymlinks:true,filter:()=>{signal?.throwIfAborted();return true;}});
 signal?.throwIfAborted();
}

/** 🧹️ Removes a scratch overlay and tolerates a late child: a mounted image still being detached or a test process still closing its files holds a folder busy for a moment, so a refusal whose code the policy lists is tried again after a pause and the last refusal is returned, never thrown, so that a verdict that is already known is never lost to the cleanup; undefined when the overlay is gone.
 * @see ../🔣️.json the declared attempts, pause and codes */
export async function landRemoveOverlayV1(overlay:string,ports:LandOverlayPortsV1={},limits:LandPolicyV1=readLandPolicyV1()):Promise<string|undefined>{
 const remove=ports.remove??((path:string)=>rmSync(path,{recursive:true,force:true})),sleep=ports.sleep??landPauseV1,rule=limits.overlay.removal;
 let last="";
 for(let attempt=1;attempt<=rule.attempts;attempt++){
  try{remove(overlay);return undefined;}catch(error){last=(error as NodeJS.ErrnoException).code??"EUNKNOWN";if(!rule.retryCodes.includes(last)||attempt===rule.attempts)return last;}
  try{await sleep(rule.retryMilliseconds,ports.signal);}catch{return last;}
 }
 return last;
}

/** 🏷️ The marker of an overlay that holds a finished clone of its roots: it is written when a cold build ends and stays through every warm build, which only updates in place and is safe to repeat after it died; a cold build that died leaves none, so a half clone is never mistaken for a tree that can be brought up to date. */
export const landOverlayMarkerV1=".land-overlay";

/** ♻️ Brings the clone `target` of the folder `source` up to date in place: a file whose size and modification time equal the live file's stays untouched, a changed or missing file is cloned again (and gets the live modification time), a link is re-pointed when it differs, and anything the live folder no longer holds is removed. `visit` is told every folder it enters and a cancellation is honoured before every entry. Reads write no file system event, so a run whose tree barely changed writes a handful of events where a clone and a removal write one per file.
 * @see ../🔣️.json `overlay.retain` */
export async function landUpdateTreeV1(source:string,target:string,signal?:AbortSignal,visit?:(directory:string)=>void,pace:StageSyncPaceV1=stageSyncPaceV1()):Promise<void>{
 const live=lstatSync(source);
 if(!live.isDirectory()||!existsSync(target)||!lstatSync(target).isDirectory()){rmSync(target,{recursive:true,force:true});await landCloneTreeV1(source,target,signal);return;}
 await stageBreatheV1(pace,"folders");
 if(signal?.aborted)throw new Error("cancelled");
 visit?.(source);
 const names=new Set(readdirSync(source));
 for(const name of readdirSync(target))if(!names.has(name))rmSync(join(target,name),{recursive:true,force:true});
 for(const name of names){
  if(signal?.aborted)throw new Error("cancelled");
  const from=join(source,name),to=join(target,name),entry=lstatSync(from);
  const held=(()=>{try{return lstatSync(to);}catch{return undefined;}})();
  if(entry.isDirectory()){await landUpdateTreeV1(from,to,signal,visit,pace);continue;}
  await stageBreatheV1(pace,"files");
  if(entry.isSymbolicLink()){
   if(held?.isSymbolicLink()&&readlinkSync(to)===readlinkSync(from))continue;
   rmSync(to,{recursive:true,force:true});landSymlinkV1(readlinkSync(from),to);continue;
  }
  if(held!==undefined&&held.isFile()&&held.size===entry.size&&Math.abs(held.mtimeMs-entry.mtimeMs)<2)continue;
  rmSync(to,{recursive:true,force:true});
  copyFileSync(from,to,constants.COPYFILE_FICLONE);
  utimesSync(to,entry.atime,entry.mtime);
 }
}

/** 🗂️ The folder of the scratch overlay of one lane below the short overlay base: stable per checkout and lane so the compiler's incremental state survives between runs. */
export const landOverlayRootV1=(overlayBase:string,lane:string):string=>join(overlayBase,lane.replace(/[^A-Za-z0-9._-]+/gu,"-").replace(/^[^A-Za-z0-9]+/u,"")||"lane");

const bindingPathV1=(path:string):string=>path.replace(/\\/gu,"/");
const bindingTargetV1=(path:string,destination:string):string=>{
 const literal=readlinkSync(path);
 if(realpathSync(path)!==realpathSync(destination))throw refuseBuildV1("failed","land.overlay-dependency-link-target-changed");
 return literal;
};
/** 🧾️ One exact overlay binding result, relative to the overlay root. */
export type LandBindingMutationV1=Readonly<{kind:"directory";path:string}|{kind:"link";path:string;target:string}|{kind:"removed";path:string}>;

function landDependencyRelocationV1(relocations:ReadonlyMap<string,string>|undefined):((path:string)=>string|undefined)|undefined{
 if(relocations===undefined)return undefined;
 const mappings=[...relocations],roots=mappings.flatMap(([source,destination])=>[source,destination]);
 const within=(root:string,path:string):boolean=>{
  const suffix=relative(root,path);
  return suffix!==".."&&!suffix.startsWith(".."+sep)&&!isAbsolute(suffix);
 };
 const changed=()=>refuseBuildV1("failed","land.overlay-dependency-link-target-changed");
 for(const [index,root] of roots.entries()){
  if(!isAbsolute(root)||relative(root,realpathSync(root))!==""||!statSync(root).isDirectory())throw changed();
  if(roots.slice(0,index).some(prior=>within(prior,root)||within(root,prior)))throw changed();
 }
 return path=>{
  for(const [source,destination] of mappings){
   if(!within(source,path))continue;
   const copy=realpathSync(join(destination,relative(source,path)));
   if(!within(destination,copy))throw changed();
   return copy;
  }
  return undefined;
 };
}

/** 🔗️ Binds the dependencies of an overlay (or of one folder of it, `folder`, which holds its own `node_modules` generation) to the overlay itself: `node_modules` becomes a real folder (an unmanaged namespace, which the launcher accepts for any root, where a link to the managed generation names only the live checkout as its Source) whose entries are the links of the live generation, except the workspace packages, which point to their folder inside the overlay, so a module imported by package name is the overlay's copy and never the live one (a workspace package of any cloned top folder, not only of the declared roots, because the generations of `✏️s` and `🌎️hub` link packages of all three); a link already at `node_modules` (a cloned one, or one a dependency install made) is replaced and never followed, because a write through it would rewrite the links of the generation (the new folder is built under a fresh name this call alone created and swapped in by rename, so a workspace package of a top folder named in `complete`, which the overlay holds as a whole, leads into the overlay even when the overlay lacks it (deleted or moved by the stage), so an import of it fails instead of reading the live bytes; a concurrent writer that turns `node_modules` into a link cannot redirect a write, and a folder of the overlay that resolves outside the overlay is refused) the live checkout shares. */
export function landBindDependenciesV1(root:string,overlay:string,limits:LandPolicyV1=readLandPolicyV1(),folder:string="",trace?:Map<string,boolean>,inventory?:LandBindingMutationV1[],relocations?:ReadonlyMap<string,string>,complete:ReadonlySet<string>=new Set()):void{
 const changes:LandBindingMutationV1[]=[],realRoot=realpathSync(root),source=realpathSync(join(root,folder,"node_modules")),relocate=landDependencyRelocationV1(relocations),inside=(path:string):string|undefined=>{
  const offset=relative(realRoot,path),name=offset.split(/[\\/]/u)[0]!;
  if(offset===""||offset.startsWith("..")||isAbsolute(offset)||name==="node_modules"||(limits.overlay.mirrors as Record<string,number>)[name]!==undefined)return undefined;
  const mapped=join(overlay,offset),found=existsSync(mapped);trace?.set(offset,found);return found||inventory===undefined&&complete.has(name)&&lstatSync(join(overlay,name),{throwIfNoEntry:false})?.isDirectory()===true?mapped:undefined;
 },bind=(from:string,to:string):void=>{
  let real:string;
  try{real=realpathSync(from);}catch{return;}
  const workspace=inside(real),relocated=workspace===undefined?relocate?.(real):undefined,destination=workspace??relocated??real;
  const target=destination!==real&&process.platform!=="win32"?relative(dirname(to),destination):destination;
  try{
   landSymlinkV1(target,to,"junction");
   changes.push({kind:"link",path:bindingPathV1(join(folder,"node_modules",relative(fresh,to))),target:inventory?bindingTargetV1(to,destination):target});
  }catch(error){rmSync(to,{force:true});if(relocated!==undefined)throw error;}
 };
 const parent=join(overlay,folder),home=realpathSync(overlay),held=realpathSync(parent),offset=relative(home,held);
 if(offset.startsWith("..")||isAbsolute(offset))throw refuseBuildV1("failed","land.overlay-dependency-folder-escapes-its-overlay",{parent:String(parent)});
 const fresh=join(held,`node_modules.${process.pid}.${randomBytes(6).toString("hex")}.tmp`),aside=fresh+".old";
 mkdirSync(fresh);changes.push({kind:"directory",path:bindingPathV1(join(folder,"node_modules"))});
 try{
  for(const entry of readdirSync(source,{withFileTypes:true})){
   const from=join(source,entry.name),to=join(fresh,entry.name);
   if(generatedDependencySchema.definitions.GeneratedDependencyCache.enum.includes(entry.name))continue;
   if(entry.name.startsWith("@")&&statSync(from,{throwIfNoEntry:false})?.isDirectory()){
    mkdirSync(to);changes.push({kind:"directory",path:bindingPathV1(join(folder,"node_modules",entry.name))});
    for(const child of readdirSync(from))bind(join(from,child),join(to,child));
   }else bind(from,to);
  }
  const current=join(held,"node_modules");
  if(lstatSync(current,{throwIfNoEntry:false})!==undefined)renameSync(current,aside);
  renameSync(fresh,current);
  rmSync(aside,{recursive:true,force:true});inventory?.push(...changes);
 }catch(error){rmSync(fresh,{recursive:true,force:true});if(!existsSync(join(held,"node_modules"))&&lstatSync(aside,{throwIfNoEntry:false}))renameSync(aside,join(held,"node_modules"));throw error;}
}

/** 🪞️ Mirrors the first `depth` levels of a live folder as real folders whose other entries are links to the live ones, except the files named in `materialized`, which are cloned as physical files (the receipt of a cache partition): the storage laws refuse a symbolic link among the ancestors of a cache partition. */
export function landMirrorDirectoriesV1(source:string,target:string,depth:number,materialized:readonly string[]=[],withheld:readonly string[]=[]):void{
 mkdirSync(target,{recursive:true});
 for(const entry of readdirSync(source,{withFileTypes:true})){
  const from=join(source,entry.name),to=join(target,entry.name),below=withheld.filter(path=>path===entry.name||path.startsWith(entry.name+"/")).map(path=>path.slice(entry.name.length+1));
  if(below.includes(""))continue;
  if(entry.isDirectory()&&(depth>1||below.length>0))landMirrorDirectoriesV1(from,to,depth-1,materialized,below);
  else if(entry.isFile()&&materialized.includes(entry.name)){rmSync(to,{recursive:true,force:true});copyFileSync(from,to,constants.COPYFILE_FICLONE);}
  else landSymlinkV1(from,to,"junction");
 }
}

/** 🙈️ Takes the withheld paths out of an overlay, also the links an earlier binding made. A linked folder on the way is refused: removing below it would reach the live tree. */
export function landWithholdV1(overlay:string,paths:readonly string[]):void{
 for(const path of paths){
  let at=overlay,present=true;
  for(const segment of path.split("/").slice(0,-1)){
   at=join(at,segment);
   const held=lstatSync(at,{throwIfNoEntry:false});
   if(held===undefined){present=false;break;}
   if(held.isSymbolicLink())throw Error(`${at} is a link, so ${path} cannot be withheld from the overlay / ${at} ist eine Verknüpfung, deshalb kann ${path} dem Overlay nicht vorenthalten werden`);
  }
  if(present)rmSync(join(overlay,path),{recursive:true,force:true});
 }
}

/** 📌️ Copies the public files of the withheld folders into the overlay, anew at every binding: what a decision is judged against is there, and what an overlay writes into the copy never reaches the live tree. */
export function landCopyPublicV1(root:string,overlay:string,rows:LandPolicyV1["overlay"]["withheld"]):void{
 for(const row of rows){
  const source=join(root,row.path),patterns=row.public.map(pattern=>new RegExp(pattern,"u"));
  if(!patterns.length||!statSync(source,{throwIfNoEntry:false})?.isDirectory())continue;
  for(const entry of readdirSync(source,{withFileTypes:true})){
   if(!entry.isFile()||!patterns.some(pattern=>pattern.test(entry.name)))continue;
   mkdirSync(join(overlay,row.path),{recursive:true});
   copyFileSync(join(source,entry.name),join(overlay,row.path,entry.name),constants.COPYFILE_FICLONE);
  }
 }
}

/** 🧫️ Clones into the overlay the withheld paths that one of the named test files needs; a clone, so that nothing the test writes reaches the live tree. */
export function landProvideWithheldV1(root:string,overlay:string,files:readonly string[],limits:LandPolicyV1=readLandPolicyV1()):void{
 for(const row of limits.overlay.withheld){
  const source=join(root,row.path);
  if(!row.neededBy.some(file=>files.includes(file))||!existsSync(source))continue;
  landWithholdV1(overlay,[row.path]);
  mkdirSync(dirname(join(overlay,row.path)),{recursive:true});
  cpSync(realpathSync(source),join(overlay,row.path),{recursive:true,dereference:true,mode:constants.COPYFILE_FICLONE});
 }
}

/** 🦀️ The member directories a Cargo workspace manifest names (`[workspace] members`, literal or glob), found as folders holding a `Cargo.toml` below `folder`; a manifest that does not parse or names no members names none. */
export function landCargoMembersV1(folder:string):readonly string[]{
 let members:unknown;
 try{members=(runtimeParseTomlV1(landLiveTextV1(join(folder,"Cargo.toml"))) as {workspace?:{members?:unknown}}).workspace?.members;}catch{return[];}
 if(!Array.isArray(members))return[];
 const found=new Set<string>(),opaque=new Set(["node_modules","target","dist","build"]);
 const walk=(directory:string,matchers:readonly GlobV1[]):void=>{
  for(const entry of readdirSync(join(folder,directory),{withFileTypes:true})){
   if(!entry.isDirectory()||entry.name.startsWith(".")||opaque.has(entry.name))continue;
   const path=directory?directory+"/"+entry.name:entry.name;
   if(matchers.some(matcher=>matcher.match(path))&&existsSync(join(folder,path,"Cargo.toml")))found.add(path);
   walk(path,matchers);
  }
 };
 const globs:GlobV1[]=[];
 for(const member of members){
  if(typeof member!=="string"||member.split("/").includes("..")||isAbsolute(member))continue;
  if(/[*?\[{]/u.test(member))globs.push(new GlobV1(member));
  else if(existsSync(join(folder,member,"Cargo.toml")))found.add(member.replace(/\/+$/u,""));
 }
 if(globs.length)walk("",globs);
 return[...found].sort();
}

/** 📜️ Gives every top-level folder of the live tree that the overlay does not hold (other Cargo workspaces and packages outside the cloned roots) its own manifests and locks, and every project manifest the owner registry of the root names inside such a folder, the `Cargo.toml` of every member its Cargo workspace names (a member whose owner manifest is not its `Cargo.toml` would otherwise be missing from member discovery) and every lock and member manifest the stale-lock check reads (without them the `lock-sync` gate calls every lock with nested members stale), so a law that reads `<folder>/Cargo.toml` or a declared owner finds the same file as on the live tree; the folders stay otherwise empty. */
export function landManifestFoldersV1(root:string,overlay:string,limits:LandPolicyV1=readLandPolicyV1()):void{
 const held=new Set(readdirSync(overlay));
 for(const entry of readdirSync(root,{withFileTypes:true})){
  if(!entry.isDirectory()||existsSync(join(overlay,entry.name))||limits.refusedSegments.includes(entry.name))continue;
  const files=limits.overlay.manifestFiles.filter(name=>existsSync(join(root,entry.name,name)));
  if(!files.length)continue;
  mkdirSync(join(overlay,entry.name));
  for(const name of files)copyFileSync(join(root,entry.name,name),join(overlay,entry.name,name),constants.COPYFILE_FICLONE);
  for(const member of landCargoMembersV1(join(root,entry.name))){
   if(existsSync(join(overlay,entry.name,member,"Cargo.toml")))continue;
   mkdirSync(join(overlay,entry.name,member),{recursive:true});
   copyFileSync(join(root,entry.name,member,"Cargo.toml"),join(overlay,entry.name,member,"Cargo.toml"),constants.COPYFILE_FICLONE);
  }
 }
 let owners:readonly {readonly manifest?:string}[]=[];
 try{owners=JSON.parse(landLiveTextV1(join(root,limits.overlay.ownerRegistry))).owners??[];}catch{}
 for(const owner of owners){
  const manifest=owner.manifest??"",top=manifest.split("/")[0]??"";
  if(!manifest.includes("/")||held.has(top)||limits.refusedSegments.includes(top)||manifest.split("/").includes("..")||!existsSync(join(root,manifest))||existsSync(join(overlay,manifest)))continue;
  mkdirSync(dirname(join(overlay,manifest)),{recursive:true});
  copyFileSync(join(root,manifest),join(overlay,manifest),constants.COPYFILE_FICLONE);
 }
 for(const file of javascriptLockInputFilesV1(root)){
  if(limits.refusedSegments.includes(file.split("/")[0]!)||existsSync(join(overlay,file))||!existsSync(join(root,file)))continue;
  mkdirSync(dirname(join(overlay,file)),{recursive:true});
  copyFileSync(join(root,file),join(overlay,file),constants.COPYFILE_FICLONE);
 }
}

/** 🔗️ One workspace link in the dependency generation of a member folder: the link, the package name it gives and the folder of the checkout it leads to. */
export type LandMemberLinkV1=Readonly<{link:string;name:string;folder:string}>;
/** 🧳️ What a stage says about the member links: the paths it writes or deletes, and where the one line goes when it touches nothing they reach. */
export type LandLooseLinksV1=Readonly<{paths:readonly string[];notice:(count:number,link:string,name:string)=>void}>;

const workspaceLinksV1=(realRoot:string,modules:string,limits:LandPolicyV1):LandMemberLinkV1[]=>{
 const entries=(folder:string):Dirent[]=>{try{return readdirSync(folder,{withFileTypes:true});}catch{return [];}},found:LandMemberLinkV1[]=[];
 const add=(path:string,name:string):void=>{
  let parts:string[];
  try{parts=relative(realRoot,realpathSync(path)).split(sep);}catch{return;}
  if(parts[0]!==".."&&parts[0]!==""&&!isAbsolute(parts[0]!)&&!parts.includes("node_modules")&&(limits.overlay.mirrors as Record<string,number>)[parts[0]!]===undefined)found.push({link:bindingPathV1(relative(realRoot,path)),name,folder:parts.join("/")});
 };
 for(const entry of entries(modules)){
  const path=join(modules,entry.name);
  if(entry.isSymbolicLink())add(path,entry.name);
  else if(entry.name.startsWith("@"))for(const child of entries(path))if(child.isSymbolicLink())add(join(path,child.name),entry.name+"/"+child.name);
 }
 return found;
};
const generationsV1=(realRoot:string):readonly string[]=>["",...readdirSync(realRoot,{withFileTypes:true}).filter(entry=>entry.isDirectory()&&entry.name!=="node_modules").map(entry=>entry.name)].map(top=>join(realRoot,top,"node_modules")).filter(path=>statSync(path,{throwIfNoEntry:false})?.isDirectory()===true);

/** 🕵️ The workspace links in the dependency generations of member folders (`w/<n>/node_modules` beside each root and top generation). Member folders link their generation as it is, so such a link reads the live bytes. */
export function landMemberLinksV1(root:string,limits:LandPolicyV1=readLandPolicyV1()):readonly LandMemberLinkV1[]{
 const realRoot=realpathSync(root),found=new Map<string,LandMemberLinkV1>();
 for(const generation of generationsV1(realRoot)){
  const members=join(dirname(realpathSync(generation)),"w");
  let names:string[];try{names=readdirSync(members);}catch{continue;}
  for(const member of names)for(const row of workspaceLinksV1(realRoot,join(members,member,"node_modules"),limits))found.set(row.link,row);
 }
 return [...found.values()].sort((left,right)=>left.link<right.link?-1:1);
}

/** 🚧️ The first member link whose package, or a workspace package it depends on (directly or through others), holds one of `paths`; nothing when no path lies in anything a link reaches. */
export function landTouchedMemberLinkV1(root:string,links:readonly LandMemberLinkV1[],paths:readonly string[],limits:LandPolicyV1=readLandPolicyV1()):Readonly<{link:string;name:string;path:string}>|undefined{
 const realRoot=realpathSync(root),folders=new Map<string,string>();
 for(const row of [...generationsV1(realRoot).flatMap(generation=>workspaceLinksV1(realRoot,realpathSync(generation),limits)),...links])folders.set(row.name,row.folder);
 for(const row of links){
  const seen=new Set<string>(),pending=[row.folder];
  while(pending.length){
   const folder=pending.pop()!;
   if(seen.has(folder))continue;
   seen.add(folder);
   const path=paths.find(path=>path===folder||path.startsWith(folder+"/"));
   if(path!==undefined)return Object.freeze({link:row.link,name:row.name,path});
   let manifest:Record<string,Record<string,string>|undefined>={};
   try{manifest=JSON.parse(landLiveTextV1(join(realRoot,folder,"package.json")));}catch{}
   for(const name of Object.keys({...manifest.dependencies,...manifest.peerDependencies,...manifest.optionalDependencies})){const next=folders.get(name);if(next!==undefined)pending.push(next);}
  }
 }
 return undefined;
}

/** 🧷️ The one binding of a built overlay: the root `node_modules` and every top folder's are bound to the overlay (`landBindDependenciesV1`), then the nested links are checked. It runs when every folder holds its final content, so no workspace package link is decided before its package is there. */
export function landBindOverlayV1(root:string,overlay:string,limits:LandPolicyV1,complete:ReadonlySet<string>,folders?:readonly string[],seen?:(folder:string)=>void,mirrored:ReadonlySet<string>=new Set(),phase:(name:string,seconds:number)=>void=()=>{},stage:LandLooseLinksV1={paths:[],notice:()=>{}}):void{
 const timed=(name:string,run:()=>void):void=>{const begin=Date.now();profilePhaseV1(name,run);phase(name,Math.round((Date.now()-begin)/100)/10);};
 const loose=landMemberLinksV1(root,limits);
 if(loose.length){
  const touched=landTouchedMemberLinkV1(root,loose,stage.paths,limits);
  if(touched!==undefined)throw refuseLandV1("refused","overlay.member-link",{link:touched.link,name:touched.name,path:touched.path});
  stage.notice(loose.length,loose[0]!.link,loose[0]!.name);
 }
 if(limits.overlay.links.includes("node_modules")&&existsSync(join(root,"node_modules")))timed("land.link.dependencies",()=>landBindDependenciesV1(root,overlay,limits,"",undefined,undefined,undefined,complete));
 timed("land.link.nested-dependencies",()=>landBindNestedDependenciesV1(root,overlay,limits,folders,undefined,undefined,undefined,seen,complete,mirrored));
}

/** 🔗️ Attaches each copied top folder's dependency generation, including when a source snapshot omitted `node_modules`. Workspace packages resolve to the overlay's captured copies. */
export function landBindNestedDependenciesV1(root:string,overlay:string,limits:LandPolicyV1=readLandPolicyV1(),folders?:readonly string[],trace?:Map<string,boolean>,inventory?:LandBindingMutationV1[],relocations?:ReadonlyMap<string,string>,seen?:(folder:string)=>void,complete:ReadonlySet<string>=new Set(),mirrored:ReadonlySet<string>=new Set()):void{
 for(const entry of readdirSync(overlay,{withFileTypes:true}))if(entry.isDirectory()&&entry.name!=="node_modules"&&statSync(join(root,entry.name,"node_modules"),{throwIfNoEntry:false})?.isDirectory())landBindDependenciesV1(root,overlay,limits,entry.name,trace,inventory,relocations,complete);
 landRelinkDependenciesV1(root,overlay,()=>{},folders,inventory,relocations,seen,mirrored);
}

/** 📇️ The folders of a source closure that can hold a `node_modules` link: the root, every top folder and every folder with a `package.json`, from the paths of the closure, so a relink looks at a few hundred folders instead of walking every directory of the overlay (about 155,000, minutes under load). A folder below an opaque one is never listed, as the walk never enters it.
 * @see landRelinkDependenciesV1 */
export function landDependencyFoldersV1(paths:Iterable<string>):readonly string[]{
 const opaque=new Set(["node_modules","target","dist","build",".git",".cache"]),found=new Set<string>([""]);
 for(const path of paths){
  const parts=path.split("/"),folder=parts.slice(0,-1);
  if(folder.length===0||folder.some(part=>opaque.has(part)))continue;
  found.add(folder[0]!);
  if(parts[parts.length-1]==="package.json")found.add(folder.join("/"));
 }
 return [...found].sort();
}

/** 📇️ The folders a relink of a warm overlay has to look at: the ones the last pass saw, the root and the top folders, the folder of every changed `package.json` or `node_modules`, and, for a folder that was added, removed or renamed, every folder below it that holds one now. A folder that lost its package drops out of the list of the next pass by itself.
 * @see landRelinkDependenciesV1 */
export function landPackageFoldersV1(overlay:string,held:readonly string[],changed:readonly ChangeRowV1[]):readonly string[]{
 const opaque=new Set(["node_modules","target","dist","build",".git",".cache"]),found=new Set<string>(["",...held]),marks=new Set(["package.json","node_modules"]);
 for(const entry of readdirSync(overlay,{withFileTypes:true}))if(entry.isDirectory()&&!opaque.has(entry.name))found.add(entry.name);
 for(const [kind,directory,path] of changed){
  const parts=path.split("/"),name=parts.at(-1)!;
  if(parts.slice(0,-1).some(part=>opaque.has(part)))continue;
  if(marks.has(name))found.add(parts.slice(0,-1).join("/"));
  if(directory!==1||kind==="m"||opaque.has(name))continue;
  const pending=[path];
  while(pending.length){
   const folder=pending.pop()!;let entries:import("node:fs").Dirent[];
   try{entries=readdirSync(join(overlay,folder),{withFileTypes:true});}catch{continue;}
   if(entries.some(entry=>marks.has(entry.name)))found.add(folder);
   for(const entry of entries)if(entry.isDirectory()&&!opaque.has(entry.name))pending.push(folder+"/"+entry.name);
  }
 }
 return [...found].sort();
}

/** 🗒️ Where the list of package folders of an overlay is kept: beside it. */
export const landPackagesFileV1=(overlay:string):string=>overlay+".packages.json";
const readPackagesV1=(overlay:string):readonly string[]|undefined=>{
 try{const value:unknown=JSON.parse(landLiveTextV1(landPackagesFileV1(overlay)));return validateJsonSchemaSubset(generatedDependencySchema.definitions.Packages,value,generatedDependencySchema).length?undefined:(value as {folders:readonly string[]}).folders;}catch{return undefined;}
};

/** 🩹️ Makes every `node_modules` link of a cloned overlay name a live generation: a cloned link whose target is gone (the generation was retired after the clone) is relinked to the link the live checkout holds at the same place, or removed when the live checkout holds none; a directory of the overlay whose live twin holds a resolving link and which holds none itself gets that link, so a lane is never missing a dependency the live tree has and never keeps one that dangles. Real `node_modules` folders (a bound overlay) and the opaque folders are never entered. Returns the repaired paths, relative to the overlay; `seen` is told every entered folder that holds a `package.json` or a `node_modules`, the list a later run passes as `folders`; a walk does not enter the top folders `mirrored`, whose links the caller keeps itself.
 * @see ../../../../⚡️caching/🚀️bootstrap/📦️dependencies/🔗️consumers/🟦️.ts `repairDanglingDependencyLinksV1` */
export function landRelinkDependenciesV1(root:string,overlay:string,checkpoint:()=>void=()=>{},folders?:readonly string[],inventory?:LandBindingMutationV1[],relocations?:ReadonlyMap<string,string>,seen?:(folder:string)=>void,mirrored:ReadonlySet<string>=new Set()):readonly string[]{
 const repaired:string[]=[],pending=folders===undefined?[""]:[...folders],opaque=new Set(["node_modules","target","dist","build",".git",".cache"]),resolves=(path:string):boolean=>statSync(path,{throwIfNoEntry:false})!==undefined,relocate=landDependencyRelocationV1(relocations);
 while(pending.length){
  checkpoint();const folder=pending.pop()!;let entries:import("node:fs").Dirent[];
  try{entries=readdirSync(join(overlay,folder),{withFileTypes:true});}catch{continue;}
  const live=join(root,folder,"node_modules"),own=join(overlay,folder,"node_modules"),held=lstatSync(own,{throwIfNoEntry:false}),twin=lstatSync(live,{throwIfNoEntry:false})?.isSymbolicLink()===true&&resolves(live);
  if(held!==undefined||entries.some(entry=>entry.name==="package.json"))seen?.(folder);
  const link=held?.isSymbolicLink()===true,missing=held===undefined&&(folder===""||entries.some(entry=>entry.name==="package.json")),stale=link&&!resolves(own);
  const target=twin&&(missing||stale||link&&relocate!==undefined)?realpathSync(live):undefined;
  const relocated=target===undefined?undefined:relocate?.(target);
  const position=join(folder,"node_modules"),destination=relocated??(missing||stale?target:undefined);
  if(destination!==undefined){
   if(stale)rmSync(own,{force:true});
   landSymlinkV1(destination,own,"junction");
   inventory?.push({kind:"link",path:bindingPathV1(position),target:bindingTargetV1(own,destination)});
   repaired.push(position);
  }else if(stale){
   rmSync(own,{force:true});
   inventory?.push({kind:"removed",path:bindingPathV1(position)});
   repaired.push(position);
  }
  if(folders===undefined)for(const entry of entries)if(entry.isDirectory()&&!opaque.has(entry.name)&&!(folder===""&&mirrored.has(entry.name)))pending.push(join(folder,entry.name));
 }
 return Object.freeze(repaired.sort());
}

/** 🦀️ Gives a Rust root of the live tree (`✏️s`) to the overlay as a real folder: its heavy members are linked, because the source capture refuses a symbolic link inside it, and every other member is cloned when the overlay does not hold it yet and brought up to date in place when it does, so a warm overlay never clones the whole Rust tree again; a member the live root no longer holds is removed. */
export async function landLinkRustRootV1(root:string,overlay:string,name:string,clone:(source:string,target:string,signal?:AbortSignal)=>Promise<void>=landCloneTreeV1,signal?:AbortSignal,limits:LandPolicyV1=readLandPolicyV1()):Promise<void>{
 const live=join(realpathSync(join(root,name))),target=join(overlay,name),children=readdirSync(live);
 mkdirSync(target,{recursive:true});
 for(const held of readdirSync(target))if(!children.includes(held))rmSync(join(target,held),{recursive:true,force:true});
 for(const child of children){
  const from=join(live,child),to=join(target,child),present=lstatSync(to,{throwIfNoEntry:false});
  if(signal?.aborted)throw new Error("cancelled");
  if(limits.overlay.heavyMembers.includes(child)){
   landSymlinkV1(from,to,"junction");
  }else if(statSync(from).isDirectory()){
   if(present?.isDirectory())await landUpdateTreeV1(from,to,signal);else{rmSync(to,{recursive:true,force:true});await clone(from,to,signal);}
  }else{rmSync(to,{recursive:true,force:true});copyFileSync(from,to,constants.COPYFILE_FICLONE);}
 }
}

/** 🧷️ What a lane remembers of its last dependency binding: the workspace folders it was bound for (`offsets` are the paths below the checkout that its links resolved to, mapped into the lane when the lane held them) and the hash of every fact the binding read. */
export type LandDependencyStampV1=Readonly<{version:1;offsets:readonly string[];hash:string}>;
/** 🔌️ How a link run is told about the binding: `current` skips the binding of the dependencies (the lane still holds exactly what the last run made), `trace` collects the offsets the links resolved to. */
export type LandBindingsV1=Readonly<{current:boolean;trace:Map<string,boolean>}>;

function landFactsV1(path:string):string{
 const held=lstatSync(path,{bigint:true,throwIfNoEntry:false});
 if(held===undefined)return "none";
 const target=statSync(path,{bigint:true,throwIfNoEntry:false});
 return [held.isSymbolicLink()?"link:"+readlinkSync(path):held.isDirectory()?"directory":"file",held.ino,held.mtimeNs,target===undefined?"dangling":target.ino+":"+target.mtimeNs].join("|");
}

/** #️⃣ The hash of every fact a dependency binding reads or leaves: for each folder the identity of the live `node_modules` (link target and the generation it resolves to) and of the lane's own, and for each offset whether the lane holds it. A generation is immutable once installed, so an equal hash means a binding would build the same links again.
 * @see ./🧪️tests/🧷️stamp.test.ts */
export function landDependencyHashV1(root:string,overlay:string,folders:readonly string[],offsets:readonly string[]):string{
 const hash=createHash("sha256");
 for(const folder of folders)hash.update(folder+"\0"+landFactsV1(join(root,folder,"node_modules"))+"\0"+landFactsV1(join(overlay,folder,"node_modules"))+"\n");
 for(const offset of offsets)hash.update("@"+offset+"\0"+existsSync(join(overlay,offset))+"\n");
 return hash.digest("hex");
}

/** 🧷️ The stamp of a binding that just ran: the offsets its links resolved to and the hash of the facts it left. */
export const landDependencyStampV1=(root:string,overlay:string,folders:readonly string[],trace:ReadonlyMap<string,boolean>):LandDependencyStampV1=>{
 const offsets=[...trace.keys()].sort();
 return {version:1,offsets,hash:landDependencyHashV1(root,overlay,folders,offsets)};
};

/** ✅️ Whether a saved stamp still describes the lane: the hash of today's facts for its offsets equals the saved one. */
export function landDependenciesCurrentV1(root:string,overlay:string,folders:readonly string[],stamp:unknown):boolean{
 const saved=stamp as Partial<LandDependencyStampV1>|null|undefined;
 if(saved?.version!==1||typeof saved.hash!=="string"||!Array.isArray(saved.offsets)||saved.offsets.some(offset=>typeof offset!=="string"))return false;
 try{return landDependencyHashV1(root,overlay,folders,saved.offsets)===saved.hash;}catch{return false;}
}

/** 🔗️ Binds the overlay or snapshot to the current workspace dependency generation and links any missing root files, mirrors, Rust members and declared inputs; the Rust roots named in `refresh` are brought up to date in place when the overlay holds them. */
export async function landLinkWorkspaceV1(root:string,overlay:string,clone:(source:string,target:string,signal?:AbortSignal)=>Promise<void>=landCloneTreeV1,signal?:AbortSignal,limits:LandPolicyV1=readLandPolicyV1(),refresh:ReadonlySet<string>=new Set(),folders?:readonly string[],bindings?:LandBindingsV1,phase:(name:string,seconds:number)=>void=()=>{},seen?:(folder:string)=>void):Promise<void>{
 const timed=async(name:string,run:()=>unknown):Promise<void>=>{const begin=Date.now();await profilePhaseV1(name,run as never);phase(name,Math.round((Date.now()-begin)/100)/10);};
 const rootFiles=limits.overlay.rootFiles.includes("*")?readdirSync(root,{withFileTypes:true}).filter(entry=>entry.isFile()).map(entry=>entry.name):limits.overlay.rootFiles;
 for(const name of rootFiles)if(existsSync(join(root,name))&&!existsSync(join(overlay,name)))copyFileSync(join(root,name),join(overlay,name),constants.COPYFILE_FICLONE);
 for(const name of limits.overlay.links)if(existsSync(join(root,name))&&(name==="node_modules"||refresh.has(name)||!existsSync(join(overlay,name)))){
  if(name==="node_modules"){if(bindings?.current!==true)await timed("land.link.dependencies",()=>landBindDependenciesV1(root,overlay,limits,"",bindings?.trace));}
  else if((limits.overlay.mirrors as Record<string,number>)[name]!==undefined)landMirrorDirectoriesV1(realpathSync(join(root,name)),join(overlay,name),(limits.overlay.mirrors as Record<string,number>)[name]!,limits.overlay.materialized,limits.overlay.withheld.flatMap(row=>row.path.startsWith(name+"/")?[row.path.slice(name.length+1)]:[]));
  else if(limits.overlay.rustRoots.includes(name)&&statSync(join(root,name)).isDirectory())await landLinkRustRootV1(root,overlay,name,clone,signal,limits);
  else landSymlinkV1(realpathSync(join(root,name)),join(overlay,name),"junction");
 }
 landWithholdV1(overlay,limits.overlay.withheld.map(row=>row.path));
 landCopyPublicV1(root,overlay,limits.overlay.withheld);
 await timed("land.link.manifest-folders",()=>landManifestFoldersV1(root,overlay,limits));
 await timed("land.link.inputs",()=>landCopyInputsV1(root,overlay,limits.overlay.inputs,clone,signal));
 for(const name of limits.overlay.rustRoots)if(existsSync(join(overlay,name))&&existsSync(join(root,name)))for(const child of limits.overlay.heavyMembers)if(existsSync(join(root,name,child))&&!existsSync(join(overlay,name,child)))landSymlinkV1(join(realpathSync(join(root,name)),child),join(overlay,name,child),"junction");
 if(bindings?.current!==true)await timed("land.link.nested-dependencies",()=>landBindNestedDependenciesV1(root,overlay,limits,folders,bindings?.trace,undefined,undefined,seen));
}

/** 📐️ The tracked land policy and its schema: a staged policy is judged by the staged schema when the stage carries one. */
export const landPolicyFileV1="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🔣️.json",landSchemaFileV1="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🧬️schema/🔣️.json";
/** 🛡️ The policy a changeset stages, read under the schema the same changeset stages (else the live one); nothing when it stages no policy.
 * @see ../🧬️schema/🔣️.json */
export function landStagedPolicyV1(changeset:LandChangesetV1):LandPolicyV1|undefined{
 const decode=(bytes:Uint8Array):unknown=>JSON.parse(new TextDecoder().decode(bytes)),policyBytes=changeset.bytes.get(landPolicyFileV1),schemaBytes=changeset.bytes.get(landSchemaFileV1);
 return policyBytes===undefined?undefined:readLandPolicyV1(decode(policyBytes),schemaBytes===undefined?undefined:decode(schemaBytes));
}

/** 🧰️ Replaces a file in a writable overlay without changing the source inode or executable bits. */
export function landReplaceOverlayFileV1(path:string,bytes:Uint8Array):void{
 mkdirSync(dirname(path),{recursive:true});
 const inherited=lstatSync(path,{throwIfNoEntry:false});
 rmSync(path,{force:true});
 const mode=inherited?.isFile()?(inherited.mode&0o777)|0o200:undefined;
 writeFileSync(path,bytes,{flag:"wx",mode});
}

/** 🧱️ Builds the scratch overlay of the live tree and leaves the record of its checkout in the base of the overlays (the sweep removes the base once the checkout is gone) (a Rust root that is not staged is a real folder: its small members are cloned, its heavy members linked, because the source capture refuses a symbolic link inside it): the clone of the declared roots (and the top folder of every staged path), the root files, the mirrors and inputs, then the staged writes and deletes, then the inputs a staged land policy declares, then what `settle` puts in place and at last the dependency links (a staged policy is the policy of its own overlay). The live tree is only read. */
export async function landBuildOverlayV1(root:string,overlay:string,changeset:LandChangesetV1,ports:LandOverlayPortsV1={},limits:LandPolicyV1=readLandPolicyV1()):Promise<void>{
 const clone=ports.clone??landCloneTreeV1,top=new Set<string>(limits.overlay.roots),rust=changeset.entries.some(entry=>limits.gates.rustExtensions.some(extension=>entry.path.endsWith(extension)));
 const staged=new Set(changeset.entries.map(entry=>entry.path.split("/")[0]!));
 for(const name of staged)top.add(name);
 if(rust)for(const name of limits.overlay.rustRoots){top.add(name);staged.add(name);}
 const marker=join(overlay,landOverlayMarkerV1),kept=new Set([...top].filter(name=>!(limits.overlay.links.includes(name)&&!staged.has(name))&&existsSync(join(root,name))&&statSync(join(root,name)).isDirectory()));
 const warm=ports.warm??(limits.overlay.retain&&existsSync(marker));
 if(warm){
  for(const name of readdirSync(overlay))if(name!==landOverlayMarkerV1&&!kept.has(name)&&!limits.overlay.rustRoots.includes(name))rmSync(join(overlay,name),{recursive:true,force:true});
 }else{
  const stuck=await landRemoveOverlayV1(overlay,ports,limits);
  if(stuck!==undefined)throw refuseLandV1("refused","overlay.stuck",{directory:overlay,code:stuck});
 }
 mkdirSync(overlay,{recursive:true});
 writeLandCheckoutRecordV1(dirname(overlay),root);
 const update=ports.update??landUpdateTreeV1,phase=ports.phase??(()=>{}),copying=Date.now();
 for(const name of [...top].sort()){
  if(limits.overlay.links.includes(name)&&!staged.has(name))continue;
  if(ports.signal?.aborted)throw refuseLandV1("cancelled","cancelled");
  const source=join(root,name);
  if(existsSync(source)&&statSync(source).isDirectory())await(warm?update:clone)(source,join(overlay,name),ports.signal);
  else if(existsSync(source))copyFileSync(source,join(overlay,name));
  ports.synced?.(name);
 }
 phase("land.roots",Math.round((Date.now()-copying)/100)/10);
 const found=new Set<string>(),folders=():readonly string[]|undefined=>{
  const changed=warm?ports.changed?.():undefined,held=changed===undefined?undefined:readPackagesV1(overlay);
  rmSync(landPackagesFileV1(overlay),{force:true});
  return held===undefined?undefined:landPackageFoldersV1(overlay,held,changed!);
 };
 await landLinkWorkspaceV1(root,overlay,clone,ports.signal,limits,new Set(warm?limits.overlay.rustRoots.filter(name=>!staged.has(name)):[]),undefined,{current:true,trace:new Map()},phase);
 for(const entry of changeset.entries){
  const path=resolve(overlay,entry.path);
  if(entry.op==="write")landReplaceOverlayFileV1(path,changeset.bytes.get(entry.path)!);else rmSync(path,{force:true});
 }
 const stagedPolicy=landStagedPolicyV1(changeset);
 if(stagedPolicy!==undefined)await landCopyInputsV1(root,overlay,stagedPolicy.overlay.inputs,clone,ports.signal);
 await ports.settle?.();
 landBindOverlayV1(root,overlay,limits,new Set([...top,...limits.overlay.rustRoots,...ports.mirrored??[]]),folders(),folder=>{found.add(folder);},ports.mirrored,phase,{paths:changeset.entries.map(entry=>entry.path),notice:ports.loose??(()=>{})});
 if(limits.overlay.retain){const temporary=landPackagesFileV1(overlay)+"."+process.pid;writeFileSync(temporary,JSON.stringify({version:1,folders:[...found].sort()}));renameSync(temporary,landPackagesFileV1(overlay));}
 if(limits.overlay.retain&&ports.mark!==false)writeFileSync(marker,"1\n");
}

/** ⏳️ Sleeps for `milliseconds`; rejects at once when `signal` aborts. */
export const landPauseV1=async(milliseconds:number,signal?:AbortSignal):Promise<void>=>{
 await sleepUnlessAborted(milliseconds,signal);
 if(signal?.aborted)throw new Error("aborted");
};

