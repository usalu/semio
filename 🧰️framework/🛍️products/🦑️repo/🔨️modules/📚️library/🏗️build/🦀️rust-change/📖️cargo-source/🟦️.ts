import {createHash} from "node:crypto";
import {constants,type BigIntStats} from "node:fs";
import {open,opendir,stat} from "node:fs/promises";
import {join,posix} from "node:path";
import type {RustGraphV1} from "../🟦️.ts";
import rustPolicy from "../🔣️.json" with {type:"json"};
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const policy=schema.definitions.FingerprintRead.const;
const missing=(error:unknown):boolean=>["ENOENT","ENOTDIR"].includes((error as NodeJS.ErrnoException)?.code??"");
const same=(before:BigIntStats,after:BigIntStats):boolean=>before.dev===after.dev&&before.ino===after.ino
 &&before.mode===after.mode&&before.size===after.size&&before.mtimeNs===after.mtimeNs&&before.ctimeNs===after.ctimeNs;
const sourceFlags=process.platform==="win32"?constants.O_RDONLY:constants.O_RDONLY|constants.O_NONBLOCK;
const excludedSegments:ReadonlySet<string>=new Set(rustPolicy.excludedSegments);

/** 🗺️ Keeps one walk per reachable source subtree and preserves mounts behind skipped boundaries. */
export function cargoFingerprintRootsV1(own:string,mounts:readonly string[],graph:Pick<RustGraphV1,"byDirectory">):readonly string[]{
 const roots=new Set<string>([own]);
 for(const directory of mounts.toSorted()){
  let at=directory;
  while(!roots.has(at)&&at!=="."&&at!=="/"&&!graph.byDirectory.has(at)&&!excludedSegments.has(posix.basename(at)))at=posix.dirname(at);
  if(!roots.has(at))roots.add(directory);
 }
 return [...roots];
}

/** 📥️ Streams one Cargo fingerprint's inputs under a shared budget, in the crate owner's sorted depth-first order. */
export function createRustCargoSourceReaderV1(root:string,graph:Pick<RustGraphV1,"byDirectory">,signal?:AbortSignal,limits:Readonly<typeof policy>=policy){
 for(const name of Object.keys(policy) as (keyof typeof policy)[]){
  const value=limits[name];
  if(!Number.isSafeInteger(value)||value<(name==="chunkBytes"?1:0)||value>policy[name])throw Error("cargo-source-limits");
 }
 let remainingEntries=limits.maximumEntries,remainingBytes=BigInt(limits.maximumBytes);
 const buffer=Buffer.allocUnsafe(limits.chunkBytes);
 let reading=false;
 const entry=():void=>{
  signal?.throwIfAborted();
  if(remainingEntries--<=0)throw Error("cargo-source-entries");
 };
 const observe=async(path:string):Promise<BigIntStats|undefined>=>{
  signal?.throwIfAborted();
  const facts=await stat(path,{bigint:true}).catch(error=>{if(missing(error))return undefined;throw error;});
  signal?.throwIfAborted();
  return facts;
 };
 const recheck=async(path:string,before:BigIntStats):Promise<void>=>{
  const after=await observe(path);
  if(after===undefined||!same(before,after))throw Error("cargo-source-changed");
 };
 const read=async(path:string,before:BigIntStats):Promise<string>=>{
  if(!before.isFile())throw Error("cargo-source-file-required");
  if(before.size>remainingBytes)throw Error("cargo-source-bytes");
  if(reading)throw Error("cargo-source-read-in-progress");
  signal?.throwIfAborted();
  remainingBytes-=before.size;
  reading=true;
  try{
   const handle=await open(path,sourceFlags);
   try{
    const opened=await handle.stat({bigint:true});
    if(!opened.isFile()||!same(before,opened))throw Error("cargo-source-changed");
    const hash=createHash("sha256");
    for(let remaining=before.size;remaining>0n;){
     signal?.throwIfAborted();
     const length=remaining>BigInt(buffer.length)?buffer.length:Number(remaining);
     const {bytesRead}=await handle.read(buffer,0,length,null);
     if(bytesRead===0)throw Error("cargo-source-changed");
     hash.update(buffer.subarray(0,bytesRead));remaining-=BigInt(bytesRead);
    }
    if(!same(before,await handle.stat({bigint:true})))throw Error("cargo-source-changed");
    await recheck(path,before);
    signal?.throwIfAborted();
    return hash.digest("hex");
   }finally{await handle.close();}
  }finally{reading=false;}
 };
 async function* walk(directory:string,relative:string,before:BigIntStats,depth:number,ancestors:ReadonlySet<string>):AsyncGenerator<Readonly<{name:string;digest:string}>>{
  if(depth>limits.maximumDepth)throw Error("cargo-source-depth");
  const identity=before.dev+":"+before.ino;
  if(ancestors.has(identity))throw Error("cargo-source-cycle");
  const path=join(root,directory,relative),names:string[]=[],lineage=new Set(ancestors).add(identity);
  for await(const file of await opendir(path)){
   entry();
   if(!excludedSegments.has(file.name))names.push(file.name);
  }
  for(const name of names.sort()){
   const next=relative===""?name:relative+"/"+name,path=join(root,directory,next),facts=await observe(path);
   if(facts===undefined)throw Error("cargo-source-changed");
   if(facts.isDirectory()){
    if(!graph.byDirectory.has(posix.join(directory,next)))yield* walk(directory,next,facts,depth+1,lineage);
   }else yield {name:next,digest:await read(path,facts)};
  }
  await recheck(path,before);
 }
 return {
  async *files(directory:string){
   entry();
   const path=join(root,directory),facts=await observe(path);
   if(facts===undefined&&!graph.byDirectory.has(directory))return;
   if(facts===undefined||!facts.isDirectory())throw Error("cargo-source-directory-required");
   yield* walk(directory,"",facts,0,new Set());
  },
  async digest(path:string){
   entry();
   const full=join(root,path),facts=await observe(full);
   return facts===undefined?undefined:read(full,facts);
  },
 };
}
