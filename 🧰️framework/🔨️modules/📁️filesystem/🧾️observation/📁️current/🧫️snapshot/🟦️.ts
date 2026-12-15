import {constants} from "node:fs";
import {copyFile,mkdir,rmdir,unlink} from "node:fs/promises";
import {isAbsolute,join,relative,resolve} from "node:path";

const absent=(error:unknown):boolean=>["ENOENT","ENOTDIR"].includes((error as {code?:string}|null)?.code??"");
const inside=(root:string,path:string):boolean=>{const tail=relative(root,path);return tail!==""&&!isAbsolute(tail)&&tail.split(/[\\/]/u)[0]!=="..";};

/** 🧫️ Private immutable clones of files that other processes keep rewriting: each observed file under one of `roots` is cloned once into `directory` (APFS `clonefile`, Linux `FICLONE`, ReFS block clone, else a plain copy), so its claimed bytes stay checkable however a concurrent writer replaces the original. A clone is O(1) and unshared by later writes to the original; nothing else may write `directory`.
 * @see ../../../../../🏃️process/📦️artifacts/🏗️native-build/🧾️receipt/🧪️tests/🟦️.ts */
export class PhysicalSnapshotsV1 {
 private readonly clones=new Map<string,string>();private sequence=0;private ready:Promise<unknown>|undefined;
 readonly directory:string;readonly roots:readonly string[];
 constructor(directory:string,roots:readonly string[]){this.directory=directory;this.roots=roots;for(const path of[directory,...roots])if(!isAbsolute(path)||resolve(path)!==path||path.includes("\0"))throw Error("Canonical snapshot path required");}
 /** 🎯️ Whether an observed file belongs to a shared root whose writers this store defends against. */
 covers(path:string):boolean{return this.roots.some(root=>inside(root,path));}
 /** 🌐️ Whether a directory is a shared root or lies below one: other writers add entries to it while an observer depends on a subset. */
 shares(path:string):boolean{return this.roots.some(root=>root===path||inside(root,path));}
 /** 📸️ Clones `source` and returns the clone's path; a clone this store took of the same source earlier is retired. */
 async take(source:string):Promise<string>{
  this.ready??=mkdir(this.directory,{recursive:true,mode:0o700});await this.ready;
  const destination=join(this.directory,String(++this.sequence)),previous=this.clones.get(source);
  await copyFile(source,destination,constants.COPYFILE_FICLONE|constants.COPYFILE_EXCL);this.clones.set(source,destination);
  if(previous)await unlink(previous).catch(error=>{if(!absent(error))throw error;});
  return destination;
 }
 /** 🧹️ Removes exactly the clones this store took and its then empty directory. */
 async release():Promise<void>{
  const clones=[...this.clones.values()];this.clones.clear();
  for(const path of clones)await unlink(path).catch(error=>{if(!absent(error))throw error;});
  if(this.ready){this.ready=undefined;await rmdir(this.directory).catch(error=>{if(!absent(error)&&(error as {code?:string}).code!=="ENOTEMPTY")throw error;});}
 }
}
