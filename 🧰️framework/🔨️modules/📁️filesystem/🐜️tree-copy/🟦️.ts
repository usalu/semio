import {randomBytes} from "node:crypto";
import {constants,type Stats} from "node:fs";
import {chmod,copyFile,lstat,lutimes,mkdir,readdir,readlink,rename,rm,stat,symlink,utimes} from "node:fs/promises";
import {dirname,isAbsolute,join,resolve,sep} from "node:path";
import {setTimeout as delay} from "node:timers/promises";
import {runtimeNativeSystemV1} from "../../../📦️packages/🟦️typescript/⚙️runtime/🧲️native/🟦️.ts";
import {runtimeNativeLibcV1} from "../../../📦️packages/🟦️typescript/⚙️runtime/🧲️native/📚️libc/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 📐️ The declared numbers of a paced folder copy. @see ./🧬️schema/🔣️.json */
export const TREE_COPY_POLICY_V1=Object.freeze({...schema.definitions.Policy.const});
/** 🔢️ What has been laid so far: every entry, of which files, folders and links, and the entries left out because they are none of these. */
export type TreeCopyCountV1=Readonly<{entries:number;files:number;folders:number;links:number;skipped:number}>;
/** 👣️ One trace row (schema definition `TraceRow`): `started` as soon as a copy proves large, then one of `done`, `cancelled`, `failed`; a `started` without a second row was cut off. */
export type TreeCopyTraceRowV1=Readonly<{event:"started"|"done"|"cancelled"|"failed";id:string;pid:number;start:number;end?:number;source:string;target:string;entries?:number;longestStepMilliseconds?:number}>;
/** 🥁️ The portion state copies share, so that many small copies rest like one large one: the entries laid since the last rest and when that portion began. */
export type TreeCopyPaceV1={entries:number;began:number};
/** 🔌️ What a caller decides or a test replaces. `proceed` is asked at the start and after every rest and returns when the copy may go on. `folder` clones a whole small folder in one call and answers false when it cannot; null lays every entry by itself. */
export type TreeCopyOptionsV1=Readonly<{signal?:AbortSignal;progress?:(count:TreeCopyCountV1)=>void;proceed?:(signal?:AbortSignal)=>Promise<void>|void;trace?:(row:TreeCopyTraceRowV1)=>void;file?:(source:string,target:string)=>Promise<void>;folder?:((source:string,target:string)=>boolean)|null;rest?:(milliseconds:number,signal?:AbortSignal)=>Promise<void>;policy?:typeof TREE_COPY_POLICY_V1;pace?:TreeCopyPaceV1;now?:()=>number}>;

/** ✋️ A copy that ended before it was complete: `unfinished` is the folder that holds what was laid (absent when nothing was left), `cause` why it ended. */
export class TreeCopyStoppedV1 extends Error{
 readonly unfinished:string|undefined;
 constructor(cause:unknown,cancelled:boolean,unfinished:string|undefined){
  super(`Folder copy ${cancelled?"cancelled":"failed"}: ${String(cause)} / Ordnerkopie ${cancelled?"abgebrochen":"fehlgeschlagen"}: ${String(cause)}`,{cause});
  this.name=cancelled?"AbortError":"TreeCopyStoppedV1";this.unfinished=unfinished;
 }
}

type Tally=Readonly<{entries:number;files:number;folders:number;links:number;names:readonly string[]}>;
const shared:TreeCopyPaceV1={entries:0,began:0};
const absent=(error:unknown):undefined=>{if((error as NodeJS.ErrnoException).code!=="ENOENT")throw error;return undefined;};
const found=(path:string):Promise<Stats|undefined>=>lstat(path).catch(absent);
const refuse=(code:string,path:string,en:string,de:string):never=>{throw Object.assign(new Error(`${en}: ${path} / ${de}: ${path}`),{code});};
const alive=(pid:number):boolean=>{try{process.kill(pid,0);return true;}catch(error){return (error as NodeJS.ErrnoException).code==="EPERM";}};

/** 🐑️ One `clonefile(2)` of a whole folder on macOS, a link at `source` cloned as a link; false elsewhere or when the system refuses. Only ever called for a folder within `folderCloneEntries`.
 * @see https://keith.github.io/xcode-man-pages/clonefile.2.html */
const cloneSmallFolder=(source:string,target:string):boolean=>{
 if(process.platform!=="darwin")return false;
 try{
  const system=runtimeNativeSystemV1(),library=system.dlopen(runtimeNativeLibcV1(),{clonefile:{args:["ptr","ptr","i32"],returns:"i32"}});
  try{return library.symbols.clonefile!(system.ptr(Buffer.from(source+"\0")),system.ptr(Buffer.from(target+"\0")),1)===0;}
  finally{library.close();}
 }catch{return false;}
};

/** 🧹️ Removes the unfinished folders that ended processes left in `parent`; one of a living process is never touched. */
export async function sweepTreeCopyLeftoversV1(parent:string,policy:typeof TREE_COPY_POLICY_V1=TREE_COPY_POLICY_V1):Promise<void>{
 for(const name of await readdir(parent).catch(()=>[] as string[])){
  if(!name.startsWith(policy.unfinishedPrefix))continue;
  const pid=Number.parseInt(name.slice(policy.unfinishedPrefix.length),10);
  if(!Number.isSafeInteger(pid)||pid<=0||alive(pid))continue;
  await rm(join(parent,name),{recursive:true,force:true}).catch(()=>{});
 }
}

/** 🐜️ Copies the folder, file or link `source` to the absent path `target` in portions with a rest after each. A folder with at most `folderCloneEntries` entries below it is one clone call where the host can, after which the times of its folders are set again, because the system gives them the time of the clone; everything else is laid entry by entry. A file is a copy-on-write clone of its own where the host can, else a plain copy; folders keep modes and times, links stay the links they are and are never followed, an entry that vanishes meanwhile is left out. A folder is laid beside its target in an `unfinishedPrefix` folder and renamed when complete, so `target` exists complete or not at all; a cancelled or failed copy leaves that folder and names it in the thrown {@link TreeCopyStoppedV1}.
 * @see https://nodejs.org/api/fs.html#fspromisescopyfilesrc-dest-mode */
export async function copyTreeV1(source:string,target:string,options:TreeCopyOptionsV1={}):Promise<TreeCopyCountV1>{
 const policy=options.policy??TREE_COPY_POLICY_V1,pace=options.pace??shared,now=options.now??(()=>performance.now()),signal=options.signal;
 const file=options.file??((from:string,to:string)=>copyFile(from,to,constants.COPYFILE_FICLONE|constants.COPYFILE_EXCL));
 const folder=options.folder===undefined?cloneSmallFolder:options.folder,tallies=new Map<string,Tally>();
 const rest=options.rest??((milliseconds:number)=>delay(milliseconds,undefined,signal?{signal}:{}));
 const count={entries:0,files:0,folders:0,links:0,skipped:0},folders:(readonly[string,Stats])[]=[];
 const id=randomBytes(6).toString("hex"),start=Date.now();
 let longest=0,traced=false,laying:string|undefined;
 const trace=(row:Pick<TreeCopyTraceRowV1,"event">&Partial<TreeCopyTraceRowV1>):void=>{try{options.trace?.({id,pid:process.pid,start,source,target,...row});}catch{}};
 const turn=async():Promise<void>=>{
  signal?.throwIfAborted();
  if(pace.entries>=policy.portionEntries){
   options.progress?.({...count});
   await rest(Math.min(policy.restMaximumMilliseconds,Math.max(policy.restMinimumMilliseconds,now()-pace.began)),signal);
   await options.proceed?.(signal);
   signal?.throwIfAborted();
   pace.entries=0;pace.began=now();
  }
  pace.entries++;
 };
 const step=(began:number,entries=1):void=>{
  longest=Math.max(longest,now()-began);count.entries+=entries;
  if(!traced&&count.entries>=policy.tracedFromEntries){traced=true;trace({event:"started"});}
 };
 const tally=async(path:string,room:number):Promise<Tally|undefined>=>{
  const known=tallies.get(path);
  if(known)return known.entries<=room?known:undefined;
  const rows=await readdir(path,{withFileTypes:true}).catch(()=>undefined);
  if(rows===undefined||rows.length>room)return undefined;
  const sum={entries:rows.length,files:0,folders:0,links:0,names:[] as string[]};
  for(const row of rows){
   if(row.isFile())sum.files++;
   else if(row.isSymbolicLink())sum.links++;
   else if(row.isDirectory()){
    const below=await tally(join(path,row.name),room-sum.entries);
    if(below===undefined)return undefined;
    sum.entries+=below.entries;sum.files+=below.files;sum.links+=below.links;sum.folders+=below.folders+1;
    sum.names.push(...below.names.map(name=>join(row.name,name)),row.name);
   }else return undefined;
  }
  tallies.set(path,sum);
  return sum;
 };
 const link=async(from:string,to:string,entry:Stats):Promise<void>=>{
  const text=await readlink(from).catch(absent);
  if(text===undefined)return;
  const type=process.platform==="win32"?(await stat(from).catch(()=>undefined))?.isDirectory()?isAbsolute(text)?"junction":"dir":"file":undefined;
  await symlink(text,to,type);
  await lutimes(to,entry.atimeMs/1000,entry.mtimeMs/1000).catch(()=>{});
  count.links++;
 };
 const lay=async(from:string,to:string,again=true):Promise<void>=>{
  await turn();
  const began=now(),entry=await found(from);
  if(entry===undefined)return;
  if(entry.isSymbolicLink()){await link(from,to,entry);step(began);return;}
  if(entry.isDirectory()){
   const small=folder&&policy.folderCloneEntries>0?await tally(from,policy.folderCloneEntries):undefined;
   if(small){
    if(folder!(from,to)){
     pace.entries+=small.entries;count.files+=small.files;count.links+=small.links;count.folders+=small.folders+1;
     step(began,small.entries+1);
     for(const name of small.names){
      const [held,laid]=await Promise.all([found(join(from,name)),found(join(to,name))]);
      if(held?.isDirectory()&&laid?.isDirectory())folders.push([join(to,name),held]);
     }
     folders.push([to,entry]);
     if(to===laying)await chmod(to,(entry.mode&0o7777)|0o700);
     return;
    }
    await rm(to,{recursive:true,force:true});
   }
   await mkdir(to);
   const names=await readdir(from).catch(error=>(error as NodeJS.ErrnoException).code==="ENOTDIR"?undefined:absent(error)),held=await found(from);
   if(names===undefined||held===undefined||!held.isDirectory()||held.ino!==entry.ino){
    await rm(to,{recursive:true,force:true});
    if(again&&held!==undefined)await lay(from,to,false);
    return;
   }
   count.folders++;step(began);
   for(const name of names)await lay(join(from,name),join(to,name));
   folders.push([to,entry]);
   return;
  }
  if(!entry.isFile()){count.skipped++;return;}
  try{await file(from,to);}catch(error){
   if(await found(from)!==undefined)throw error;
   await rm(to,{force:true});return;
  }
  const after=await found(from);
  if(after?.isSymbolicLink()){await rm(to,{force:true});await link(from,to,after);step(began);return;}
  const laid=await lstat(to);
  if(Math.abs(laid.mtimeMs-entry.mtimeMs)>=1)await utimes(to,entry.atimeMs/1000,entry.mtimeMs/1000);
  if((laid.mode&0o7777)!==(entry.mode&0o7777))await chmod(to,entry.mode&0o7777);
  count.files++;step(began);
 };
 try{
  signal?.throwIfAborted();
  const root=await lstat(source);
  if(await found(target)!==undefined)refuse("EEXIST",target,"The target exists","Das Ziel existiert bereits");
  if(root.isDirectory()&&(resolve(target)+sep).startsWith(resolve(source)+sep))refuse("EINVAL",target,"The target lies inside the source","Das Ziel liegt in der Quelle");
  await options.proceed?.(signal);
  if(pace.entries===0)pace.began=now();
  if(!root.isDirectory())await lay(source,target);
  else{
   await sweepTreeCopyLeftoversV1(dirname(target),policy);
   laying=join(dirname(target),`${policy.unfinishedPrefix}${process.pid}-${randomBytes(3).toString("hex")}`);
   await lay(source,laying);
   if(await found(laying)===undefined)refuse("ENOENT",source,"The source vanished","Die Quelle ist verschwunden");
   const top=folders.pop();
   for(const [path,entry] of folders){await utimes(path,entry.atimeMs/1000,entry.mtimeMs/1000);await chmod(path,entry.mode&0o7777);}
   if(top)await utimes(laying,top[1].atimeMs/1000,top[1].mtimeMs/1000);
   if(await found(target)!==undefined)refuse("EEXIST",target,"The target exists","Das Ziel existiert bereits");
   await rename(laying,target);laying=undefined;
   if(top)await chmod(target,top[1].mode&0o7777);
  }
 }catch(error){
  const cancelled=signal?.aborted===true,unfinished=laying!==undefined&&await lstat(laying).catch(()=>undefined)!==undefined?laying:undefined;
  if(traced)trace({event:cancelled?"cancelled":"failed",end:Date.now(),entries:count.entries,longestStepMilliseconds:Math.round(longest)});
  throw new TreeCopyStoppedV1(error,cancelled,unfinished);
 }
 options.progress?.({...count});
 if(traced)trace({event:"done",end:Date.now(),entries:count.entries,longestStepMilliseconds:Math.round(longest)});
 return Object.freeze({...count});
}
