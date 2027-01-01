/** 🧾 Derives the sealed checkout identity from an authenticated baseline and native net changes. */
import { createHash } from "node:crypto";
import { link,lstat,mkdtemp,readlink,rename,rm,rmdir,symlink,unlink,writeFile } from "node:fs/promises";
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

type DependencyLink = Readonly<{ location: string; target: string }>;

async function* candidateDependencyLinks(overlay: string, baseline: CheckoutRowTableV1, signal?: AbortSignal): AsyncGenerator<DependencyLink> {
 const root = resolve(overlay);
 for (const chunk of baseline.textChunks()) for (const line of chunk.split("\n")) {
  signal?.throwIfAborted();
  const [kind, path, target] = line.split("\t");
  if (kind !== "l" || !path || path.split("/").at(-1) !== "node_modules") continue;
  if (!baselinePathOK(path) || !target) throw Error("Invalid captured dependency link");
  let parent = root;
  for (const part of path.split("/").slice(0, -1)) {
   parent = join(parent, part);
   if (!(await lstat(parent)).isDirectory()) throw Error("Unsafe dependency link parent: " + path);
  }
  yield { location: join(parent, "node_modules"), target };
 }
}

async function entryAt(location: string) {
 try { return await lstat(location); }
 catch (error) {
  if ((error as NodeJS.ErrnoException).code !== "ENOENT") throw error;
 }
}

/** 🔗 Restores captured dependency link text in a private overlay without resolving providers. */
export async function restoreCandidateDependencyLinksV1(overlay: string, baseline: CheckoutRowTableV1, signal?: AbortSignal): Promise<void> {
 for await (const { location, target } of candidateDependencyLinks(overlay, baseline, signal)) {
  const held = await entryAt(location);
  if (held) {
   if (!held.isSymbolicLink()) throw Error("Dependency link would replace an entry: " + location);
   if (await readlink(location) === target) continue;
   await unlink(location);
  }
  await symlink(target, location, "dir");
 }
}

/** 📦 Exposes the frozen dependency links during capture and restores the owned overlay afterward. */
export async function withCandidateDependencyLinksV1<T>(
 overlay: string, baseline: CheckoutRowTableV1, signal: AbortSignal | undefined, capture: () => Promise<T>,
): Promise<T> {
 const root = resolve(overlay);
 if (!(await lstat(root)).isDirectory()) throw Error("Expected a physical dependency overlay");
 let holding: string | undefined;
 const changed: { link: DependencyLink; backup?: string; installed: boolean }[] = [];
 try {
  for await (const link of candidateDependencyLinks(root, baseline, signal)) {
   const previous = await entryAt(link.location);
   if (previous?.isSymbolicLink() && await readlink(link.location) === link.target) continue;
   if (previous && !previous.isSymbolicLink() && !previous.isDirectory()) throw Error("Unsafe dependency overlay entry: " + link.location);
   const change: (typeof changed)[number] = { link, installed: false };
   if (previous) {
    holding ??= await mkdtemp(join(root, ".bd-"));
    const backup = join(holding, String(changed.length));
    await rename(link.location, backup);
    change.backup = backup;
   }
   changed.push(change);
   await symlink(link.target, link.location, "dir");
   change.installed = true;
  }
  signal?.throwIfAborted();
  return await capture();
 } finally {
  const errors: unknown[] = [];
  for (const { link, backup, installed } of changed.reverse()) {
   try {
    const current = await entryAt(link.location);
    if (current) {
     if (!installed || !current.isSymbolicLink() || await readlink(link.location) !== link.target) {
      throw Error("Dependency overlay changed during capture: " + link.location);
     }
     await unlink(link.location);
    }
    if (backup) await rename(backup, link.location);
   } catch (error) { errors.push(error); }
  }
  if (errors.length) throw new AggregateError(errors, "Could not restore dependency overlay" + (holding ? ": " + holding : ""));
  if (holding) await rmdir(holding);
 }
}
