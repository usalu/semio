import {readdirSync,statSync} from "node:fs";
import {rm} from "node:fs/promises";
import {join} from "node:path";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import {sharedPackedRowStoreV1} from "../../../../🧠️memory/🗜️packed-rows/🟨️.mjs";
import {ownersOfAdmissionMemoV1,packPartialAdmissionMemoV1,readAdmissionMemoV1,writeAdmissionMemoV1,type OwnerFactsEntryV1} from "../🟦️.ts";

const SEGMENT_V1=/^([0-9a-f]{64})\.partial\.(\d{6})\.json$/u;
const MAXIMUM_SEGMENTS_V1=256;

/** 🧩️ Appends the owner facts a read has discovered since its last append as bounded partial memo segments `<scope>.partial.<sequence>.json`, so a periodic publication costs the new owners, never the owners already written; a complete memo compacts the segments away. A write that fails keeps its owners for the next append and never throws.
 * @see ../🟦️.ts
 * @see ./🧪️tests/🟦️.ts */
export function createPartialSegmentWriterV1(input:{readonly directory:string;readonly scope:string;readonly format:string;readonly maximumBytes:number}){
 const written=new Set<string>();let sequence=-1,pending:Promise<unknown>=Promise.resolve();
 const serial=<T>(work:()=>Promise<T>):Promise<T>=>{const run=pending.then(work);pending=run.catch(()=>undefined);return run;};
 const next=():number=>{if(sequence<0){sequence=0;try{for(const name of readdirSync(input.directory)){const found=SEGMENT_V1.exec(name);if(found!==null&&found[1]===input.scope)sequence=Math.max(sequence,Number(found[2])+1);}}catch{}}return sequence;};
 return Object.freeze({
  append(entries:readonly (OwnerFactsEntryV1&{ids?:Uint32Array|undefined;factsText?():string|undefined})[]):Promise<{fresh:number;owners:number;published:boolean|undefined;error?:string}>{return serial(async()=>{
   const fresh=entries.filter(entry=>!written.has(entry.suffix));
   if(fresh.length===0)return {fresh:0,owners:written.size,published:undefined};
   try{
    for(let offset=0;offset<fresh.length;offset+=schema.$defs.Publication.const.maximumOwnersPerSegment){
     const batch=fresh.slice(offset,offset+schema.$defs.Publication.const.maximumOwnersPerSegment),file=join(input.directory,input.scope+".partial."+String(next()).padStart(6,"0")+".json"),published=await writeAdmissionMemoV1(file,packPartialAdmissionMemoV1({format:input.format,scope:input.scope,owners:batch,store:sharedPackedRowStoreV1()}),input.maximumBytes);
     if(published!==true)return {fresh:fresh.length,owners:written.size,published};
     for(const entry of batch)written.add(entry.suffix);sequence++;
    }
    return {fresh:fresh.length,owners:written.size,published:true};
   }catch(error){return {fresh:fresh.length,owners:written.size,published:undefined,error:String((error as Error)?.message??error).slice(0,200)};}
  });},
  compact():Promise<number>{return serial(async()=>{
   let removed=0;
   try{for(const name of readdirSync(input.directory)){const found=SEGMENT_V1.exec(name);if(found!==null&&found[1]===input.scope){await rm(join(input.directory,name),{force:true});removed++;}}}catch{}
   written.clear();sequence=-1;return removed;
  });}
 });
}

/** 🌱️ Seeds the owner facts of the newest partial memo segments of every scope of this format (the facts of an owner never depend on the selection that asked; every seeded entry revalidates its rows before it answers); an owner already known is skipped.
 * @see ./🧪️tests/🟦️.ts */
export async function seedPartialSegmentsV1(input:{readonly directory:string;readonly format:string;readonly known:Set<string>;readonly seed:(suffix:string,facts:unknown,rows:readonly unknown[])=>void;readonly signal?:AbortSignal;readonly scope?:string;readonly newerThan?:number;readonly accept?:(rows:readonly unknown[],storedAt:number)=>boolean}):Promise<{segments:number;owners:number}>{
 const found:{scope:string;file:string;at:number}[]=[];
 try{for(const name of readdirSync(input.directory)){const match=SEGMENT_V1.exec(name);if(match===null||input.scope!==undefined&&match[1]!==input.scope)continue;try{const status=statSync(join(input.directory,name));if(status.isFile()&&(input.newerThan===undefined||status.mtimeMs>input.newerThan))found.push({scope:match[1]!,file:join(input.directory,name),at:status.mtimeMs});}catch{}}}catch{return {segments:0,owners:0};}
 found.sort((a,b)=>b.at-a.at||(a.file<b.file?-1:1));
 let segments=0,owners=0;
 for(const candidate of found.slice(0,MAXIMUM_SEGMENTS_V1)){
  input.signal?.throwIfAborted();
  const lent=await readAdmissionMemoV1(candidate.file,candidate.scope,value=>value.format===input.format&&value.partial===true);
  if(lent===undefined)continue;
  segments++;
  try{for await(const owner of ownersOfAdmissionMemoV1(lent,input.known)){if(input.accept&&!input.accept(owner.rows,lent.storedAt))continue;input.seed(owner.suffix,owner.facts,owner.rows);input.known.add(owner.suffix);owners++;}}finally{await lent.close();}
 }
 return {segments,owners};
}
