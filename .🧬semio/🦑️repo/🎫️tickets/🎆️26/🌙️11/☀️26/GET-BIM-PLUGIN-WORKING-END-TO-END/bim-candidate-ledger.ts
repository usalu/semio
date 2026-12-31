/** 🧾 Derives the sealed checkout identity from an authenticated baseline and native net changes. */
import { createHash } from "node:crypto";
import { link,lstat,mkdtemp,readlink,rm,symlink,unlink,writeFile } from "node:fs/promises";
import { dirname,join,resolve } from "node:path";
import { setImmediate as yieldTurn } from "node:timers/promises";
import { CheckoutRowTableV1, compareUtf8PathsV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/📦️row-table/🟦️.ts";
import type { LandChangesetV1, LandEntryV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts";
const hex=/^[a-f0-9]{64}$/u;
const pathOK=(path:string)=>typeof path==="string" && !!path && !/[\\:\u0000-\u001f]/u.test(path) && !path.split("/").some(part=>!part || part==="." || part==="..");
const baselinePathOK=(path:string)=>!!path && !/[\u0000\t\n]/u.test(path) && !path.split("/").some(part=>!part || part==="." || part==="..");
const sha=(data:Uint8Array)=>createHash("sha256").update(data).digest("hex");

/** 🧮 Validates preimages and payloads, then hashes the native canonical row stream. */
export async function bimCandidateLedgerV1(baseline:CheckoutRowTableV1, changeset:LandChangesetV1, signal?:AbortSignal):Promise<{digest:string;entries:string[]}> {
 signal?.throwIfAborted();
 const changes=new Map<string,LandEntryV1>();
 for (const row of changeset.entries) {
  signal?.throwIfAborted();
  if (!pathOK(row.path) || changes.has(row.path) || row.base!==null && !hex.test(row.base) || !["write","delete"].includes(row.op)) throw Error("Invalid or duplicate land entry");
  if (row.op==="write") {const data=changeset.bytes.get(row.path);if (!(data instanceof Uint8Array) || !row.after || !hex.test(row.after) || sha(data)!==row.after) throw Error("Write payload differs from its pin");}
  else if (row.after!==null || row.base===null || changeset.bytes.has(row.path)) throw Error("Invalid delete");
  changes.set(row.path,row);
 }
 const table=new CheckoutRowTableV1(), seen=new Set<string>(); let index=0;
 for (const chunk of baseline.textChunks()) {
  signal?.throwIfAborted();
  for(const line of chunk.split("\n").slice(0,-1)) {
   const fields=line.split("\t"),[kind,path,value,mode]=fields;
   if (!path || !baselinePathOK(path) || path!==baseline.pathAt(index) || seen.has(path)) throw Error("Invalid baseline path");
   seen.add(path);const change=changes.get(path);
   if (kind==="f" && fields.length===4 && value && hex.test(value) && (mode==="x" || mode==="-")) {
    if (change) {if(change.base!==value)throw Error("Changed preimage: "+path);if(change.op==="write")table.addFile(path,change.after!,changeset.bytes.get(path)!.byteLength,mode==="x");changes.delete(path);}
    else table.addFile(path,value,baseline.bytesAt(index),mode==="x");
   } else if (kind==="l" && fields.length===3 && value) {if(change)throw Error("Cannot replace or delete a symbolic link: "+path);table.addLink(path,value);}
   else throw Error("Invalid baseline row");
   index++;
  }
  await yieldTurn(undefined,{signal});
 }
 if(index!==baseline.length)throw Error("Incomplete baseline rows");
 for(const row of changes.values()) {signal?.throwIfAborted();if(row.op!=="write" || row.base!==null)throw Error("Missing preimage: "+row.path);table.addFile(row.path,row.after!,changeset.bytes.get(row.path)!.byteLength,false);}
 signal?.throwIfAborted(); table.sort(); signal?.throwIfAborted();
 const roots=new Set<string>(), paths=new Set<string>();
 for(let i=0;i<table.length;i++){if((i&4095)===0){signal?.throwIfAborted();await yieldTurn(undefined,{signal});}const path=table.pathAt(i);if(paths.has(path))throw Error("Duplicate checkout path: "+path);for(let at=path.indexOf("/");at>=0;at=path.indexOf("/",at+1))if(paths.has(path.slice(0,at)))throw Error("Conflicting checkout paths: "+path);paths.add(path);roots.add(path.split("/")[0]!);}
 const hash=createHash("sha256");for(const chunk of table.textChunks()){signal?.throwIfAborted();hash.update(chunk);await yieldTurn(undefined,{signal});}
 return {digest:hash.digest("hex"),entries:[...roots].sort(compareUtf8PathsV1)};
}

/** 📮 Publishes a fully written receipt without replacing another release writer's result. */
export async function publishBimCandidateReceiptV1(path:string,result:unknown,signal:AbortSignal):Promise<string>{
 signal.throwIfAborted();
 const bytes=Buffer.from(JSON.stringify(result,null,2)+"\n"),work=await mkdtemp(join(dirname(path),"cr-"));
 try{
  const pending=join(work,"receipt.json");
  await writeFile(pending,bytes,{flag:"wx",signal});
  signal.throwIfAborted();
  await link(pending,path);
  return sha(bytes);
 }finally{await rm(work,{recursive:true,force:true});}
}

/** 🔗 Restores captured dependency link text in a private overlay without resolving providers. */
export async function restoreCandidateDependencyLinksV1(overlay:string,baseline:CheckoutRowTableV1,signal?:AbortSignal):Promise<void>{
 const root=resolve(overlay);
 for(const chunk of baseline.textChunks())for(const line of chunk.split("\n")){
  signal?.throwIfAborted();
  const [kind,path,target]=line.split("\t");
  if(kind!=="l"||!path||path.split("/").at(-1)!=="node_modules")continue;
  if(!baselinePathOK(path)||!target)throw Error("Invalid captured dependency link");
  const parts=path.split("/");let parent=root;
  for(const part of parts.slice(0,-1)){parent=join(parent,part);const stat=await lstat(parent);if(!stat.isDirectory()||stat.isSymbolicLink())throw Error("Unsafe dependency link parent: "+path);}
  const location=join(parent,"node_modules");let held;
  try{held=await lstat(location);}catch(error){if((error as NodeJS.ErrnoException).code!=="ENOENT")throw error;}
  if(held){if(!held.isSymbolicLink())throw Error("Dependency link would replace an entry: "+path);if(await readlink(location)===target)continue;await unlink(location);}
  await symlink(target,location,"dir");
 }
}
