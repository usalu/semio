import {cpSync,existsSync,lstatSync,mkdirSync,readdirSync,renameSync,rmSync} from "node:fs";
import {dirname,join} from "node:path";
import {cacheLedgerV1} from "../../../../🧾️ledger/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

export const CACHE_IMAGE_CARRY_V1=schema.definitions.Policy.const;

/** 🧳️ The stash beside a partition directory that holds the carried paths of its retired image. */
export function carryStashV1(directory:string):string{return directory+CACHE_IMAGE_CARRY_V1.stashSuffix;}

function sizeV1(path:string,limit:number):number{
 const stat=lstatSync(path,{throwIfNoEntry:false});
 if(stat===undefined)return 0;
 if(!stat.isDirectory())return stat.size;
 let total=0;
 for(const name of readdirSync(path)){total+=sizeV1(join(path,name),limit-total);if(total>limit)return total;}
 return total;
}

const absentV1=(path:string):boolean=>{
 const stat=lstatSync(path,{throwIfNoEntry:false});
 return stat===undefined||stat.isDirectory()&&!stat.isSymbolicLink()&&readdirSync(path).length===0;
};

/** 🧳️ Copies the carried paths that exist under the mounted `root` into the stash before the image is retired whole, in the order the ledger names them and only while they fit `maximumBytes`; the stash appears by one rename, so a cut copy is never restored. Returns what was carried. */
export function carryPathsOutV1(directory:string,root:string,paths:readonly string[],maximumBytes:number=CACHE_IMAGE_CARRY_V1.maximumBytes):readonly string[]{
 const stash=carryStashV1(directory),partial=directory+CACHE_IMAGE_CARRY_V1.partialSuffix,kept:string[]=[];
 rmSync(stash,{recursive:true,force:true});rmSync(partial,{recursive:true,force:true});
 let remaining=maximumBytes;
 try{
  for(const path of paths){
   const source=join(root,path);
   if(absentV1(source))continue;
   const bytes=sizeV1(source,remaining);
   if(bytes>remaining)continue;
   mkdirSync(dirname(join(partial,path)),{recursive:true});
   cpSync(source,join(partial,path),{recursive:true,preserveTimestamps:true,verbatimSymlinks:true});
   remaining-=bytes;kept.push(path);
  }
  if(kept.length>0)renameSync(partial,stash);
 }finally{rmSync(partial,{recursive:true,force:true});}
 return kept;
}

/** 🧳️ Puts the carried paths into the newborn image `root` (a path the image already holds is left alone) and drops the stash; no stash is no work. Returns what was restored. */
export function carryPathsBackV1(directory:string,root:string,paths:readonly string[]):readonly string[]{
 const stash=carryStashV1(directory);
 if(!existsSync(stash))return [];
 const restored:string[]=[];
 for(const path of paths){
  const source=join(stash,path),target=join(root,path);
  if(!existsSync(source)||!absentV1(target))continue;
  rmSync(target,{recursive:true,force:true});
  mkdirSync(dirname(target),{recursive:true});
  cpSync(source,target,{recursive:true,preserveTimestamps:true,verbatimSymlinks:true});
  restored.push(path);
 }
 rmSync(stash,{recursive:true,force:true});
 return restored;
}

/** 🧳️ Drops the stash of a retirement that did not retire the image: while the image file of the partition still exists the stash only duplicates what the image holds, so an unfinished carry is cleared instead of rewritten by every collection; a stash beside a retired image waits for the opener that births it again. Returns whether a stash was dropped. */
export function carryClearWhileImageLivesV1(directory:string):boolean{
 const stash=carryStashV1(directory);
 if(!existsSync(stash)||!existsSync(join(directory,CACHE_IMAGE_CARRY_V1.imageFile)))return false;
 rmSync(stash,{recursive:true,force:true});
 return true;
}

/** 📜️ What the ledger says the image of a partition carries across its whole retirement (nothing for a derived partition). */
export function carriedPathsOfV1(partition:string):readonly string[]{return cacheLedgerV1().areas.find(area=>area.id===partition&&area.kind==="partition")?.carry??[];}
