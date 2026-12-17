import {createHash, randomBytes} from "node:crypto";
import {chmod, cp, lstat, mkdir, readFile, rm, writeFile} from "node:fs/promises";
import {join, resolve} from "node:path";

export type GuardedCutEdit = Readonly<{path:string; base:string|null; after:Uint8Array|null; executable?:boolean}>;
const hash=(bytes:Uint8Array)=>createHash("sha256").update(bytes).digest("hex");

/** 🧩 Composes retained edits into a disposable physical copy of a held, verified base cut. */
export async function composeGuardedCut(base:string, parent:string, edits:readonly GuardedCutEdit[], admitted:(path:string)=>boolean, signal:AbortSignal):Promise<string>{
 const names=new Set<string>();
 for(const edit of edits){
  const path=edit.path;
  if(!path || path.length>256 || path.includes("\\") || path.startsWith("/") || path.split("/").some(part=>!part||part==="."||part==="..") || names.has(path) || !admitted(path))throw Error(`invalid path: ${path}`);
  if(edit.base!==null&&!/^[a-f0-9]{64}$/.test(edit.base))throw Error(`invalid base: ${path}`);
  if(edit.after===null&&edit.base===null)throw Error(`invalid deletion: ${path}`);
  names.add(path);
 }
 const root=join(resolve(parent),`.guarded-${randomBytes(12).toString("hex")}`);
 await mkdir(root);
 try{
  await cp(base,root,{recursive:true,dereference:false,verbatimSymlinks:true,force:true});
  for(const edit of edits){
   signal.throwIfAborted();
   const parts=edit.path.split("/"), target=join(root,...parts);
   if(target.length>256)throw Error(`path too long: ${edit.path}`);
   let current=root;
   for(const part of parts.slice(0,-1)){
    current=join(current,part);
    const entry=await lstat(current).catch((error:NodeJS.ErrnoException)=>{if(error.code!=="ENOENT")throw error;});
    if(entry&&!entry.isDirectory())throw Error(`unsafe parent: ${edit.path}`);
    if(!entry)await mkdir(current);
   }
   const entry=await lstat(target).catch((error:NodeJS.ErrnoException)=>{if(error.code!=="ENOENT")throw error;});
   if(entry&&!entry.isFile())throw Error(`unsafe target: ${edit.path}`);
   if(edit.base===null ? !!entry : !entry||hash(await readFile(target))!==edit.base)throw Error(`stale base: ${edit.path}`);
   if(edit.after===null)await rm(target);
   else {
    if(entry)await rm(target);
    await writeFile(target,edit.after,{flag:"wx",mode:edit.executable?0o755:0o644});
    await chmod(target,edit.executable?0o755:0o644);
   }
  }
  signal.throwIfAborted();
  return root;
 }catch(error){await rm(root,{recursive:true,force:true});throw error;}
}
