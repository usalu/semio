import {createHash,randomUUID} from "node:crypto";
import {mkdirSync,readdirSync,statSync,unlinkSync,writeFileSync} from "node:fs";
import {open,rm,statfs} from "node:fs/promises";
import {basename,join} from "node:path";
import {setImmediate} from "node:timers/promises";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import {sharedPackedRowStoreV1} from "../../../../🧠️memory/🗜️packed-rows/🟨️.mjs";
import {streamJsonObjectV1} from "../🌊️json-stream/🟦️.ts";
import {ownersOfAdmissionMemoV1,packPartialAdmissionMemoV1,readAdmissionMemoV1,writeAdmissionMemoV1,type OwnerFactsEntryV1} from "../🟦️.ts";

const SEGMENT_V1=/^([0-9a-f]{64})\.partial\.(\d{6})\.json$/u;
const STAGING_V1=/^([0-9a-f]{64})\.partial\.\d{6}\.json\.[0-9a-f-]{36}$/u;
const HOLDER_V1=/^([0-9a-f]{64})\.holder\.(\d+)\.[0-9a-f-]{36}$/u;
const MAXIMUM_SEGMENTS_V1=256;
const retention=schema.$defs.Retention.const;

/** ✊️ Marks the segments of one scope as held by this process, so no retention removes them; the answer releases the mark, and the mark of a process that is gone counts for nothing. */
function holdScopeV1(directory:string,scope:string):Readonly<{marker:string;release:()=>void}>|undefined{
 const file=join(directory,scope+".holder."+process.pid+"."+randomUUID());
 try{mkdirSync(directory,{recursive:true});writeFileSync(file,"");}catch{return undefined;}
 return {marker:basename(file),release:()=>{try{unlinkSync(file);}catch{}}};
}

const aliveV1=(pid:number):boolean=>{try{process.kill(pid,0);return true;}catch(error){return (error as NodeJS.ErrnoException).code==="EPERM";}};

/** 🔖️ The admission format a segment names in its header; `null` when the file has none, `undefined` when it cannot be opened. */
async function segmentFormatV1(path:string):Promise<string|null|undefined>{
 const file=await open(path,"r").catch(()=>undefined);
 if(file===undefined)return undefined;
 try{for await(const event of streamJsonObjectV1(file,new Set(["observations","owners"]),retention.headerChunkBytes))if(event.key==="format"&&"value" in event)return String(event.value);return null;}
 catch{return null;}
 finally{await file.close().catch(()=>undefined);}
}

/** 🧹️ Bounds the partial segments of one directory: the segments of another format and abandoned staging files go, then the oldest segments until the total is below the declared share of the volume. A scope with a living holder keeps every file.
 * @see ./🧬️schema/🔣️.json
 * @see ./🧪️tests/🧹️bounded/🟦️.ts */
async function retainPartialSegmentsV1(input:{readonly directory:string;readonly format:string;readonly capacityBytes?:number|undefined;readonly signal?:AbortSignal|undefined},publication?:Readonly<{marker:string;file:string;owns:(path:string)=>boolean;evicted:(path:string)=>void}>):Promise<{removed:number;removedBytes:number;retainedBytes:number;limitBytes:number}>{
 let names:string[],capacity=input.capacityBytes;
 try{names=readdirSync(input.directory);if(capacity===undefined){const volume=await statfs(input.directory);capacity=volume.blocks*volume.bsize;}}catch{return {removed:0,removedBytes:0,retainedBytes:0,limitBytes:0};}
 const limitBytes=Math.min(retention.maximumTotalBytes,Math.floor(capacity*retention.maximumImageShareBasisPoints/10000)),held=new Set<string>();
 for(const name of names){const holder=HOLDER_V1.exec(name);if(holder===null||name===publication?.marker)continue;if(aliveV1(Number(holder[2])))held.add(holder[1]!);else await rm(join(input.directory,name),{force:true}).catch(()=>undefined);}
 let removed=0,removedBytes=0,retainedBytes=0;const oldest:{path:string;scope:string;size:number;at:number}[]=[];
 const ownScope=HOLDER_V1.exec(publication?.marker??"")?.[1];
 const discard=(path:string,scope:string,size:number):boolean=>{
  try{
   const peer=readdirSync(input.directory).some(name=>{const holder=HOLDER_V1.exec(name);return name!==publication?.marker&&holder?.[1]===scope&&aliveV1(Number(holder[2]));});
   if(peer)return false;
   unlinkSync(path);
  }catch{return false;}
  removed++;removedBytes+=size;publication?.evicted(path);return true;
 };
 for(const name of names){
  input.signal?.throwIfAborted();
  const segment=SEGMENT_V1.exec(name),found=segment??STAGING_V1.exec(name);
  if(found===null)continue;
  const path=join(input.directory,name);let status;
  try{status=statSync(path);}catch{continue;}
  const scope=found[1]!;
  if(path!==publication?.file&&!held.has(scope)&&(scope!==ownScope||publication?.owns(path))){
   const named=segment===null?undefined:await segmentFormatV1(path),stale=segment===null?Date.now()-status.mtimeMs>retention.abandonedTemporaryMilliseconds:named!==undefined&&named!==input.format;
   if(stale&&discard(path,scope,status.size))continue;
   if(segment!==null)oldest.push({path,scope,size:status.size,at:status.mtimeMs});
  }
  retainedBytes+=status.size;
 }
 oldest.sort((a,b)=>a.at-b.at||(a.path<b.path?-1:1));
 if(!publication||retainedBytes-oldest.reduce((bytes,row)=>bytes+row.size,0)<=limitBytes){
  for(const candidate of oldest){if(retainedBytes<=limitBytes)break;input.signal?.throwIfAborted();if(discard(candidate.path,candidate.scope,candidate.size))retainedBytes-=candidate.size;}
 }
 if(removed>0)process.stderr.write("[graph-partial-retention] "+JSON.stringify({version:1,removed,removedBytes,retainedBytes,limitBytes,text:{en:`${removed} abandoned partial memo files were removed.`,de:`${removed} verwaiste Teil-Memo-Dateien wurden entfernt.`}})+"\n");
 return {removed,removedBytes,retainedBytes,limitBytes};
}

type IndexedOwnerV1=OwnerFactsEntryV1&{ids?:Uint32Array|undefined;stableIdentity?:object|undefined;factsText?():string|undefined};

/** 🧩️ Appends facts first published or changed while this writer holds the scope. A new holder publishes its own facts because a retained prefix does not establish that its payload is complete.
 * @see ./🧬️schema/🔣️.json
 * @see ./🧪️tests/🟦️.ts */
export function createPartialSegmentWriterV1(input:{readonly directory:string;readonly scope:string;readonly format:string;readonly maximumBytes:number;readonly capacityBytes?:number;readonly signal?:AbortSignal}){
 let hold:ReturnType<typeof holdScopeV1>;
 const written=new Map<string,{digest:string;file:string}>(),files=new Map<string,readonly string[]>(),stable=new WeakMap<object,string>(),rowHashes=new Map<number,string>();let sequence=-1,pending:Promise<unknown>=Promise.resolve();
 const release=():void=>{hold?.release();hold=undefined;written.clear();files.clear();sequence=-1;};
 const evicted=(file:string)=>{for(const suffix of files.get(file)??[]){if(written.get(suffix)?.file===file)written.delete(suffix);}files.delete(file);};
 const serial=<T>(work:()=>Promise<T>):Promise<T>=>{const run=pending.then(work);pending=run.catch(()=>undefined);return run;};
 const next=():number=>{if(sequence<0){sequence=0;try{for(const name of readdirSync(input.directory)){const found=SEGMENT_V1.exec(name);if(found!==null&&found[1]===input.scope)sequence=Math.max(sequence,Number(found[2])+1);}}catch{}}return sequence;};
 const fingerprint=async(entry:IndexedOwnerV1):Promise<string>=>{
  input.signal?.throwIfAborted();const cached=entry.stableIdentity===undefined?undefined:stable.get(entry.stableIdentity);if(cached!==undefined)return cached;
  const hash=createHash("sha256"),facts=entry.factsText?.()??JSON.stringify(entry.facts)??"null";hash.update(String(Buffer.byteLength(facts))+":").update(facts);
  const store=sharedPackedRowStoreV1(),ids=entry.ids,count=ids?.length??entry.rows.length;
  for(let at=0;at<count;at++){
   if(at%schema.$defs.Publication.const.fingerprintYieldRows===0){input.signal?.throwIfAborted();if(at)await setImmediate();}
   const id=ids?.[at];let value=id===undefined?undefined:rowHashes.get(id);
   if(value===undefined){const row=id===undefined?entry.rows[at]:store.unpack(id);value=createHash("sha256").update(JSON.stringify(row)??"null").digest("hex");if(id!==undefined){if(rowHashes.size>=schema.$defs.Publication.const.maximumCachedRowHashes)rowHashes.clear();rowHashes.set(id,value);}}
   hash.update(value);
  }
  input.signal?.throwIfAborted();const result=hash.digest("hex");if(entry.stableIdentity!==undefined)stable.set(entry.stableIdentity,result);return result;
 };
 return Object.freeze({
  append(entries:readonly IndexedOwnerV1[]):Promise<{fresh:number;owners:number;published:boolean|undefined;error?:string}>{return serial(async()=>{
   try{
    input.signal?.throwIfAborted();if(entries.length===0)return {fresh:0,owners:written.size,published:undefined};
    hold??=holdScopeV1(input.directory,input.scope);if(!hold)throw Error("Partial memo scope hold required");
    const hashes=new Map<string,string>(),fresh:IndexedOwnerV1[]=[];
    for(const entry of entries){const digest=await fingerprint(entry);hashes.set(entry.suffix,digest);if(written.get(entry.suffix)?.digest!==digest)fresh.push(entry);}
    if(fresh.length===0)return {fresh:0,owners:written.size,published:undefined};
    for(let offset=0;offset<fresh.length;offset+=schema.$defs.Publication.const.maximumOwnersPerSegment){
     input.signal?.throwIfAborted();
     const batch=fresh.slice(offset,offset+schema.$defs.Publication.const.maximumOwnersPerSegment);
     const memo=packPartialAdmissionMemoV1({format:input.format,scope:input.scope,owners:batch,store:sharedPackedRowStoreV1()});
     let file:string,published:boolean;
     for(let attempt=0;;attempt++){
      const index=next();
      if(index>999999)throw Error("Partial memo sequence exhausted");
      file=join(input.directory,input.scope+".partial."+String(index).padStart(6,"0")+".json");
      try{published=await writeAdmissionMemoV1(file,memo,input.maximumBytes,input.signal);break;}
      catch(error){
       if((error as NodeJS.ErrnoException).code!=="EEXIST"||attempt>=schema.$defs.Publication.const.maximumCollisionRetries)throw error;
       sequence=-1;
      }
     }
     if(published!==true)return {fresh:fresh.length,owners:written.size,published};
     const bound=await retainPartialSegmentsV1({...input,signal:undefined},{marker:hold.marker,file,owns:path=>files.has(path),evicted});if(bound.retainedBytes>bound.limitBytes){await rm(file,{force:true});return {fresh:fresh.length,owners:written.size,published:false};}
     files.set(file,batch.map(entry=>entry.suffix));
     for(const entry of batch)written.set(entry.suffix,{digest:hashes.get(entry.suffix)!,file});sequence++;
    }
    return {fresh:fresh.length,owners:written.size,published:true};
   }catch(error){return {fresh:entries.length,owners:written.size,published:undefined,error:String((error as Error)?.message??error).slice(0,200)};}
  });},
  compact():Promise<number>{return serial(async()=>{
   let removed=0;try{for(const name of readdirSync(input.directory)){const found=SEGMENT_V1.exec(name);if(found!==null&&found[1]===input.scope){await rm(join(input.directory,name),{force:true});removed++;}}}catch{}
   release();return removed;
  });},
  release():Promise<void>{return serial(async()=>{release();});}
 });
}

/** 🌱️ Seeds the owner facts of the newest partial memo segments of every scope of this format (the facts of an owner never depend on the selection that asked; every seeded entry revalidates its rows before it answers); an owner already known is skipped. The directory is bounded first, and each scope is held while it is read.
 * @see ./🧪️tests/🟦️.ts */
export async function seedPartialSegmentsV1(input:{readonly directory:string;readonly format:string;readonly known:Set<string>;readonly seed:(suffix:string,facts:unknown,rows:readonly unknown[])=>void;readonly signal?:AbortSignal;readonly scope?:string;readonly newerThan?:number;readonly capacityBytes?:number;readonly accept?:(rows:readonly unknown[],storedAt:number)=>boolean}):Promise<{segments:number;owners:number}>{
 await retainPartialSegmentsV1(input);
 const found:{scope:string;file:string;at:number}[]=[];
 try{for(const name of readdirSync(input.directory)){const match=SEGMENT_V1.exec(name);if(match===null||input.scope!==undefined&&match[1]!==input.scope)continue;try{const status=statSync(join(input.directory,name));if(status.isFile()&&(input.newerThan===undefined||status.mtimeMs>input.newerThan))found.push({scope:match[1]!,file:join(input.directory,name),at:status.mtimeMs});}catch{}}}catch{return {segments:0,owners:0};}
 found.sort((a,b)=>b.at-a.at||(a.file<b.file?1:-1));
 let segments=0,owners=0;
 for(const candidate of found.slice(0,MAXIMUM_SEGMENTS_V1)){
  input.signal?.throwIfAborted();
  const unhold=holdScopeV1(input.directory,candidate.scope);
  if(unhold===undefined)continue;
  try{
   const lent=await readAdmissionMemoV1(candidate.file,candidate.scope,value=>value.format===input.format&&value.partial===true);
   if(lent===undefined)continue;
   segments++;
   try{for await(const owner of ownersOfAdmissionMemoV1(lent,input.known)){if(input.accept&&!input.accept(owner.rows,lent.storedAt))continue;input.seed(owner.suffix,owner.facts,owner.rows);input.known.add(owner.suffix);owners++;}}finally{await lent.close();}
  }finally{unhold.release();}
 }
 return {segments,owners};
}
