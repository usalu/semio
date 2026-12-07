import {closeSync, constants, fstatSync, lstatSync, openSync, readSync, readdirSync, realpathSync} from "node:fs";
import {isAbsolute, join, relative, sep} from "node:path";
import policy from "../🔣️.json" with {type:"json"};

export type LimitsInventoryV1 = Readonly<{
  files:readonly string[];
  manifests:readonly string[];
  inputs:readonly Readonly<{path:string;directory:boolean}>[];
  truncated:boolean;
}>;

const relativeWithin = (path:string,maximumUnits:number):string|undefined => {
  const clean = path.split(sep).join("/");
  if (clean.length>maximumUnits || clean.startsWith("/") || isAbsolute(path) || clean.includes("\\") || clean.includes(":")) return undefined;
  const parts = clean.split("/").filter(part => part !== "" && part !== ".");
  return parts.includes("..") || clean.includes("\0") ? undefined : parts.join("/");
};

export const limitsRelativeV1 = (path:string):string|undefined => relativeWithin(path,256);

/** 📜️ Recognizes admitted source paths using the authored extensions and exclusions. */
export function limitsSourceV1(path:string, limits:typeof policy=policy):boolean {
  return limits.lines.extensions.some(extension=>path.endsWith(extension)) && !path.endsWith(".d.ts") && !path.endsWith(".d.mts") && !path.split("/").some(part=>limits.excludedSegments.includes(part));
}

function metadata(root:string, path:string) {
  let current = root;
  try {
    let found = lstatSync(root);
    for (const part of path === "" ? [] : path.split("/")) {
      if (!found.isDirectory() || found.isSymbolicLink()) return undefined;
      current = join(current,part);
      found = lstatSync(current);
    }
    return found.isSymbolicLink() ? undefined : found;
  } catch {return undefined;}
}

/** 📂️ Checks a directory spelling without following any named components. */
export function limitsPhysicalDirectoryV1(root:string,path:string,maximumUnits=256):boolean{
  const named=relativeWithin(path,maximumUnits);
  return named!==undefined&&metadata(root,named)?.isDirectory()===true;
}

/** 📖️ Reads a bounded physical text input without opening a named link. */
export function readLimitsFileV1(root:string, path:string, maximum:number):Uint8Array|null {
  const named = limitsRelativeV1(path);
  if (!named) return null;
  let fd:number|undefined;
  try {
    const physicalRoot=realpathSync(root), file=join(physicalRoot,named);
    if (relative(physicalRoot,realpathSync(file)).split(sep).join("/") !== named) return null;
    fd = openSync(file, constants.O_RDONLY | (constants.O_NOFOLLOW ?? 0) | (constants.O_NONBLOCK ?? 0));
    const facts=fstatSync(fd);
    if (!facts.isFile() || facts.size > maximum) return null;
    const bytes=Buffer.allocUnsafe(facts.size + 1);
    let at=0;
    while (at < bytes.length) {
      const n=readSync(fd,bytes,at,bytes.length-at,null);
      if (n===0) return bytes.subarray(0,at);
      at+=n;
    }
    return null;
  } catch {return null;}
  finally {if(fd!==undefined)closeSync(fd);}
}

const rank = (row:{path:string;directory:boolean}):string => row.path + (row.directory?"/":"");
const order = (a:{path:string;directory:boolean},b:{path:string;directory:boolean}):number => rank(a)<rank(b)?-1:rank(a)>rank(b)?1:0;

/** 🚶️ Walks physical inputs once and yields progress at bounded intervals. */
export function* limitsInventoryV1(root:string, paths:readonly string[], limits:typeof policy=policy, signal?:AbortSignal):Generator<number,LimitsInventoryV1> {
  const files:string[] = [], manifests:string[] = [], inputs:{path:string;directory:boolean}[] = [];
  const sources = limits.lock.manifest, excluded=new Set(limits.excludedSegments), covered=new Set<string>();
  let visited=0, truncated=false;
  const candidates = [...new Set(paths.map(limitsRelativeV1).filter((path):path is string=>path!==undefined))].sort();
  for (const path of candidates) {
    signal?.throwIfAborted();
    if (++visited%1024===0) yield visited;
    const parts=path===""?[]:path.split("/");
    if (parts.some(part=>excluded.has(part)) || covered.has("") || parts.some((_,i)=>covered.has(parts.slice(0,i+1).join("/")))) continue;
    const facts=metadata(root,path);
    if (!facts?.isFile() && !facts?.isDirectory()) continue;
    const directory=facts.isDirectory();
    if (directory) covered.add(path);
    else if (!path.endsWith("/"+sources) && path!==sources && !limitsSourceV1(path,limits)) continue;
    inputs.push({path,directory});
  }
  inputs.sort(order);
  const stack = [...inputs].reverse();
  while (stack.length) {
    signal?.throwIfAborted();
    if (++visited%1024===0) yield visited;
    const row=stack.pop()!;
    if (row.directory) {
      let entries;
      try {entries=readdirSync(join(root,row.path),{withFileTypes:true});}
      catch {continue;}
      const children=entries.filter(entry=>!excluded.has(entry.name)&&(entry.isDirectory()||entry.isFile())).flatMap(entry=>{
        const path=row.path===""?entry.name:row.path+"/"+entry.name;
        return limitsRelativeV1(path)===path?[{path,directory:entry.isDirectory()}]:[];
      }).sort(order);
      for (let at=children.length-1;at>=0;at--) stack.push(children[at]!);
      continue;
    }
    if(limitsRelativeV1(row.path)!==row.path)continue;
    const manifest=row.path===sources||row.path.endsWith("/"+sources);
    if (!manifest && !limitsSourceV1(row.path,limits)) continue;
    if (files.length+manifests.length>=limits.limits.maximumFiles) {truncated=true;break;}
    (manifest?manifests:files).push(row.path);
  }
  signal?.throwIfAborted();
  return {files,manifests,inputs,truncated};
}

export function synchronousLimitsInventoryV1(root:string, paths:readonly string[], limits:typeof policy, signal?:AbortSignal):LimitsInventoryV1 {
  const steps=limitsInventoryV1(root,paths,limits,signal);
  for (;;) {const next=steps.next();if(next.done)return next.value;}
}

export async function asynchronousLimitsInventoryV1(root:string, paths:readonly string[], limits:typeof policy, signal?:AbortSignal, progress?:(visited:number)=>void):Promise<LimitsInventoryV1> {
  const steps=limitsInventoryV1(root,paths,limits,signal);
  for (;;) {
    const next=steps.next();
    if(next.done)return next.value;
    progress?.(next.value);
    await new Promise<void>(resolve=>setImmediate(resolve));
  }
}
