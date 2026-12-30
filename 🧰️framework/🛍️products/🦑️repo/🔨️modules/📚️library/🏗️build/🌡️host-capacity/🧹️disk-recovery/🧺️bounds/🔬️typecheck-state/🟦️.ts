import {createHash} from "node:crypto";
import {existsSync,readFileSync,readdirSync} from "node:fs";
import {dirname,join} from "node:path";
import {typecheckCacheDirectoryV1} from "../../../../🔬️typecheck/🟦️.ts";

/** 🗂️ The folder that holds the type check state of every checkout of this account, one entry per checkout. */
export const typecheckStateRootV1=(environment:Readonly<Record<string,string|undefined>>,home:string,platform:string=process.platform):string=>dirname(typecheckCacheDirectoryV1("",environment as NodeJS.ProcessEnv,undefined,platform,home));

/** 🪪️ The checkout an entry was computed for, pure: the ancestor of one of the paths its configurations extend whose digest is the name of the entry; `undefined` when none is, so an entry that cannot say its checkout is never judged. */
export function typecheckStateCheckoutV1(name:string,paths:readonly string[]):string|undefined{
 for(const path of paths)for(let root=path;;root=dirname(root)){
  if(createHash("sha256").update(root).digest("hex").slice(0,name.length)===name&&name.length>=12)return root;
  if(dirname(root)===root)break;
 }
 return undefined;
}

/** 🪦️ Whether the checkout of an entry is gone: nothing can use the entry then, because its name is the digest of that one path. The judge is the checkout and the last write, never the last read: a file system may leave the access time of a file as it is when somebody reads it (`relatime`, and APFS once it is later than the last write), so an entry in daily use can look unread.
 * @see https://man7.org/linux/man-pages/man8/mount.8.html (`relatime`) */
export function typecheckStateOrphanedV1(directory:string,name:string,exists:(path:string)=>boolean=existsSync):boolean{
 const paths:string[]=[];
 try{
  for(const file of readdirSync(directory))if(file.endsWith(".tsconfig.json")){
   const extended=(JSON.parse(readFileSync(join(directory,file),"utf8")) as{extends?:string|readonly string[]}).extends;
   for(const path of typeof extended==="string"?[extended]:extended??[])paths.push(path);
  }
 }catch{return false;}
 const root=typecheckStateCheckoutV1(name,paths);
 return root!==undefined&&!exists(root);
}
