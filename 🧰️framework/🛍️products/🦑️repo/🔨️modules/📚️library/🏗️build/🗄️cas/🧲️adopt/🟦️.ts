import {createHash,randomUUID} from "node:crypto";
import {constants} from "node:fs";
import {chmod,copyFile,link,lstat,mkdir,open,readFile,readdir,rename,unlink,utimes,writeFile} from "node:fs/promises";
import type {Stats} from "node:fs";
import {dirname,join} from "node:path";
import {touchCasObjectSyncV1} from "../🗃️store/🔁️sync/🟦️.ts";
import {casObjectPathV1} from "../🗃️store/🟦️.ts";
import {lstatEachV1} from "../../⚡️concurrent-stat/🟦️.ts";
import {CAS_ADOPTION_V1,CAS_POLICY_V1,type CasAdoptionPolicyV1,type CasPlaceV1} from "../🧬️schema/🟦️.ts";

/** 🧲️ A place to adopt: a directory with the id its report carries and the subtrees below it that adoption never enters. */
export type CasAdoptPlaceV1=Readonly<{id:string;directory:string;mode:"hardlink"|"reflink";exclude:readonly string[]}>;
/** 🧲️ What one adoption run needs. */
export type CasAdoptOptionsV1=Readonly<{
 root:string;places:readonly CasAdoptPlaceV1[];leave?:readonly string[];policy?:CasAdoptionPolicyV1;dryRun?:boolean;signal?:AbortSignal;now?():number;
 progress?(event:Readonly<{entries:number;savedBytes:number}>):void|Promise<void>;
}>;
/** 🧾️ What an adoption run did: files now sharing an object, new objects created, bytes released, files left alone by reason. */
export type CasAdoptionV1=Readonly<{partial:boolean;dryRun:boolean;scanned:number;linked:number;objects:number;savedBytes:number;failed:number;skipped:Readonly<Record<"young"|"small"|"volatile"|"linked"|"device"|"mode"|"changed"|"clone",number>>}>;

const sorted=(names:string[]):string[]=>names.sort((left,right)=>left<right?-1:left>right?1:0);

async function digest(path:string,signal?:AbortSignal):Promise<string|undefined>{
 let handle;try{handle=await open(path,constants.O_RDONLY|(constants.O_NOATIME??0)).catch(()=>open(path,"r"));}catch{return undefined;}
 try{const hash=createHash("sha256"),buffer=Buffer.allocUnsafe(1<<20);for(;;){signal?.throwIfAborted();const{bytesRead}=await handle.read(buffer,0,buffer.length,null);if(!bytesRead)break;hash.update(buffer.subarray(0,bytesRead));}return hash.digest("hex");}
 catch(error){if(signal?.aborted)throw error;return undefined;}
 finally{await handle.close().catch(()=>undefined);}
}

/** 🚶️ The finished files of a place in name order, so the file that joins the store first is always the same: directories and links are never read and the files of a directory are read a few at a time. */
async function* walkOrdered(directory:string,left:ReadonlySet<string>,signal?:AbortSignal):AsyncGenerator<Readonly<{path:string;info:Stats}>>{
 let entries;try{entries=(await readdir(directory,{withFileTypes:true})).sort((first,second)=>first.name<second.name?-1:first.name>second.name?1:0);}catch{return;}
 for(let from=0;from<entries.length;from+=CAS_POLICY_V1.checkEvery){
  signal?.throwIfAborted();
  const chunk=entries.slice(from,from+CAS_POLICY_V1.checkEvery),readable=chunk.filter(entry=>!entry.isDirectory()&&!entry.isSymbolicLink()),answers=await lstatEachV1(readable.map(entry=>join(directory,entry.name)),CAS_POLICY_V1.statConcurrency),facts=new Map(readable.map((entry,index)=>[entry,answers[index]!]));
  for(const entry of chunk){
   signal?.throwIfAborted();const path=join(directory,entry.name);
   if(entry.isDirectory()){if(!left.has(path))yield*walkOrdered(path,left,signal);continue;}
   const info=facts.get(entry);
   if(info!==undefined&&!(info instanceof Error)&&info.isFile())yield{path,info};
  }
 }
}

/** 🚶️ A preview of the finished files of a place with the facts read once: directories and links are never read, several directories are listed at a time and the files of each are read a few at a time, so the walk keeps the volume busy instead of waiting on one entry. A buffer bounds what waits for the consumer; the order is that of completion, not of names. */
async function* walkUnordered(directory:string,left:ReadonlySet<string>,signal?:AbortSignal):AsyncGenerator<Readonly<{path:string;info:Stats}>>{
 const pending=[directory],ready:{path:string;info:Stats}[]=[];let active=0,wake:(()=>void)|undefined,failure:unknown;
 const visit=async(folder:string):Promise<void>=>{
  let entries;try{entries=await readdir(folder,{withFileTypes:true});}catch{return;}
  for(let from=0;from<entries.length;from+=CAS_POLICY_V1.checkEvery){
   signal?.throwIfAborted();
   const chunk=entries.slice(from,from+CAS_POLICY_V1.checkEvery),readable=chunk.filter(entry=>!entry.isDirectory()&&!entry.isSymbolicLink()),answers=await lstatEachV1(readable.map(entry=>join(folder,entry.name)),CAS_POLICY_V1.statConcurrency),facts=new Map(readable.map((entry,index)=>[entry,answers[index]!]));
   for(const entry of chunk){
    const path=join(folder,entry.name);
    if(entry.isDirectory()){if(!left.has(path))pending.push(path);continue;}
    const info=facts.get(entry);
    if(info!==undefined&&!(info instanceof Error)&&info.isFile())ready.push({path,info});
   }
  }
 };
 const pump=():void=>{
  while(active<CAS_POLICY_V1.walkConcurrency&&pending.length&&ready.length<CAS_POLICY_V1.walkBuffer){
   active++;
   visit(pending.pop()!).catch(error=>{failure??=error;}).finally(()=>{active--;const notify=wake;wake=undefined;notify?.();pump();});
  }
 };
 try{
  pump();
  for(;;){
   signal?.throwIfAborted();
   if(failure!==undefined)throw failure;
   if(ready.length>0){for(const item of ready.splice(0))yield item;pump();continue;}
   if(active===0&&pending.length===0)return;
   await new Promise<void>(resolve=>{wake=resolve;});
  }
 }finally{pending.length=0;}
}

const cloneStamp=(info:Readonly<{dev:number;ino:number;mtimeMs:number;size:number}>):string=>`${info.dev}:${info.ino}:${info.mtimeMs}:${info.size}`;
const readCloneLedger=async(path:string):Promise<Set<string>>=>{try{const rows=JSON.parse(await readFile(path,"utf8"));return new Set(Array.isArray(rows)?rows.filter((row):row is string=>typeof row==="string"):[]);}catch{return new Set();}};
const writeCloneLedger=async(path:string,rows:ReadonlySet<string>):Promise<void>=>{await mkdir(dirname(path),{recursive:true});const temporary=`${path}.${process.pid}-${randomUUID().slice(0,8)}.tmp`;await writeFile(temporary,JSON.stringify([...rows].sort()));await rename(temporary,path);};
/** 📒️ The ledger of the files of a copy-on-write place that already are clones of a stored object, keyed by device, inode, modification time and size: a clone shares its blocks without a second link, so only the ledger keeps a later run from cloning the same file again and changing its inode under its owner. */
export const casCloneLedgerPathV1=(root:string,directory:string):string=>join(root,"v1","r",createHash("sha256").update(directory).digest("hex").slice(0,32)+".json");
/** 🧲️ Makes the finished files of the declared places share one host object per content: the first file with a content joins the store as a hard link (its write bits cleared), every later file with equal bytes, mode and size is replaced by a hard link of that object, atomically (a temporary link renamed over the file after the file was seen unchanged). A file on another volume than the store, still being written, small, volatile, executable differently from its object or already shared stays as it is. Hashing never touches access times, the run is cancellable and reports progress, and the store collector treats an object that workspaces still link as in use. */
export async function adoptCasV1(options:CasAdoptOptionsV1):Promise<CasAdoptionV1>{
 const policy=options.policy??CAS_ADOPTION_V1,now=options.now??Date.now,skip=new RegExp(policy.skipPattern,"u"),fan=CAS_POLICY_V1.fanOutHexLength,signal=options.signal;
 const skipped={young:0,small:0,volatile:0,linked:0,device:0,mode:0,changed:0,clone:0};const planned=new Set<string>();let scanned=0,linked=0,objects=0,saved=0,failed=0,partial=false,last=-Infinity,counter=0;
 await mkdir(join(options.root,"v1","o"),{recursive:true});const storeDevice=(await lstat(join(options.root,"v1","o"))).dev;
 const report=async():Promise<void>=>{signal?.throwIfAborted();const at=now();if(at-last<CAS_POLICY_V1.progressMs)return;last=at;await options.progress?.({entries:scanned,savedBytes:saved});signal?.throwIfAborted();};
 const unchanged=async(path:string,stamp:{ino:number;mtimeMs:number;size:number}):Promise<boolean>=>{const again=await lstat(path).catch(()=>undefined);return again!==undefined&&again.isFile()&&again.ino===stamp.ino&&again.mtimeMs===stamp.mtimeMs&&again.size===stamp.size;};
 try{
  const roots=new Set([...options.places.map(place=>place.directory),...(options.leave??[])]),cloneable=new Map<string,boolean>();
  const storeSizes=new Set<number>(),buckets=new Map<number,{path:string;hash?:string}>();
  if(options.dryRun)for await(const{info}of walkUnordered(join(options.root,"v1","o"),new Set(),signal))storeSizes.add(info.size);
  const mustHash=async(path:string,size:number):Promise<boolean>=>{
   const prior=buckets.get(size);
   if(prior===undefined){buckets.set(size,{path});return storeSizes.has(size);}
   if(prior.hash===undefined){const first=await digest(prior.path,signal);if(first!==undefined){prior.hash=first;planned.add(first);}}
   return true;
  };
  for(const place of options.places){
   const ledger=place.mode==="reflink"?casCloneLedgerPathV1(options.root,place.directory):undefined,cloned=ledger===undefined?new Set<string>():await readCloneLedger(ledger),kept=new Set<string>();
   try{for await(const{path,info}of (options.dryRun?walkUnordered:walkOrdered)(place.directory,new Set([...roots,...place.exclude].filter(root=>root!==place.directory)),signal)){
   scanned++;if(scanned%CAS_POLICY_V1.checkEvery===0)await report();
   const name=path.slice(path.lastIndexOf("/")+1);
   if(skip.test(name)){skipped.volatile++;continue;}
   if(info.size<policy.minBytes){skipped.small++;continue;}
   if(now()-info.mtimeMs<policy.quietMs){skipped.young++;continue;}
   if(info.nlink>1){skipped.linked++;continue;}
   if(info.dev!==storeDevice){skipped.device++;continue;}
   if(ledger!==undefined&&cloned.has(cloneStamp(info))){kept.add(cloneStamp(info));skipped.linked++;continue;}
   if(place.mode==="reflink"){
    let can=cloneable.get(place.id);
    if(can===undefined){const probe=join(options.root,"v1","t",`.clone-${process.pid}`);can=await (async()=>{try{await mkdir(dirname(probe),{recursive:true});await copyFile(path,probe,constants.COPYFILE_FICLONE_FORCE);return true;}catch{return false;}finally{await unlink(probe).catch(()=>undefined);}})();cloneable.set(place.id,can);}
    if(!can){skipped.clone++;continue;}
   }
   if(options.dryRun&&!await mustHash(path,info.size)){linked++;objects++;continue;}
   const hash=await digest(path,signal);if(hash===undefined)continue;
   const object=casObjectPathV1(options.root,hash,fan),stamp={ino:info.ino,mtimeMs:info.mtimeMs,size:info.size},mode=(info.mode&0o7777)&(policy.clearWriteBits?~0o222:0o7777);
   if(place.mode==="reflink"){
    try{
     let existing=await lstat(object).catch(()=>undefined);
     if(!existing){
      if(options.dryRun){if(planned.has(hash)){linked++;saved+=info.size;}else{planned.add(hash);linked++;objects++;}continue;}
      if(!await unchanged(path,stamp)){skipped.changed++;continue;}
      const seed=join(options.root,"v1","t",`${process.pid}-${randomUUID().slice(0,12)}`);
      await mkdir(dirname(object),{recursive:true});await copyFile(path,seed,constants.COPYFILE_FICLONE_FORCE);await chmod(seed,0o444);
      try{await rename(seed,object);objects++;}catch(error){await unlink(seed).catch(()=>undefined);if((error as NodeJS.ErrnoException).code!=="EEXIST")throw error;}
      existing=await lstat(object).catch(()=>undefined);
     }
     if(!existing)continue;
     if(options.dryRun){linked++;saved+=info.size;continue;}
     if(existing.size!==info.size){skipped.mode++;continue;}
     const temporary=join(dirname(path),`.adopt-${process.pid}-${randomUUID().slice(0,8)}`);
     await copyFile(object,temporary,constants.COPYFILE_FICLONE_FORCE);await chmod(temporary,info.mode&0o7777);await utimes(temporary,info.atime,info.mtime);
     if(!await unchanged(path,stamp)){await unlink(temporary).catch(()=>undefined);skipped.changed++;continue;}
     try{await rename(temporary,path);}catch(error){await unlink(temporary).catch(()=>undefined);throw error;}
     kept.add(cloneStamp(await lstat(path)));linked++;saved+=info.size;touchCasObjectSyncV1(options.root,hash,now());
    }catch(error){if(signal?.aborted)throw error;failed++;}
    continue;
   }
   try{
    let existing=await lstat(object).catch(()=>undefined);
    if(!existing){
     if(options.dryRun){if(planned.has(hash)){linked++;saved+=info.size;}else{planned.add(hash);linked++;objects++;}continue;}
     if(!await unchanged(path,stamp)){skipped.changed++;continue;}
     if(policy.clearWriteBits&&mode!==(info.mode&0o7777))await chmod(path,mode);
     await mkdir(dirname(object),{recursive:true});
     try{await link(path,object);linked++;objects++;touchCasObjectSyncV1(options.root,hash,now());continue;}
     catch(error){if((error as NodeJS.ErrnoException).code!=="EEXIST")throw error;existing=await lstat(object).catch(()=>undefined);}
    }
    if(!existing)continue;
    if(existing.ino===info.ino&&existing.dev===info.dev)continue;
    if(existing.size!==info.size||(existing.mode&0o7777)!==mode||existing.dev!==info.dev){skipped.mode++;continue;}
    if(options.dryRun){linked++;saved+=info.size;continue;}
    const temporary=join(dirname(path),`.adopt-${process.pid}-${randomUUID().slice(0,8)}`);
    await link(object,temporary);
    if(!await unchanged(path,stamp)){await unlink(temporary).catch(()=>undefined);skipped.changed++;continue;}
    try{await rename(temporary,path);}catch(error){await unlink(temporary).catch(()=>undefined);throw error;}
    linked++;saved+=info.size;touchCasObjectSyncV1(options.root,hash,now());
   }catch(error){if(signal?.aborted)throw error;failed++;}
   counter++;
   }}finally{if(ledger!==undefined&&!options.dryRun)await writeCloneLedger(ledger,kept);}
  }
 }catch(error){if(signal?.aborted)partial=true;else throw error;}
 return Object.freeze({partial,dryRun:options.dryRun===true,scanned,linked,objects,savedBytes:saved,failed,skipped:Object.freeze(skipped)});
}

/** 🧲️ The places of one workspace: the declared relative paths below its root. */
export const casPlacesOfWorkspaceV1=(workspace:string,places:readonly CasPlaceV1[]=CAS_ADOPTION_V1.places):readonly CasAdoptPlaceV1[]=>places.map(place=>{const directory=join(workspace,...place.path.split("/"));return {id:place.id,directory,mode:place.mode,exclude:place.exclude.map(path=>join(directory,...path.split("/")))};});
