import {hash} from "node:crypto";
import {closeSync,constants,lstatSync,openSync,readSync,renameSync,rmSync,fsyncSync,writeFileSync,type Stats} from "node:fs";
import {lstat,mkdir,open,readdir,rm,type FileHandle} from "node:fs/promises";
import {dirname,join} from "node:path";
import {rebaseBetweenRootsV1} from "../../../👁️observation/🏚️relocation/🟨️.mjs";
import {validateJsonSchemaSubset} from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {decodeAuthorityObservationsV1,encodeAuthorityObservationsV1} from "../../../👁️observation/🔢️row-table/🟨️.mjs";
import admission from "../../../🧬️schema/🚪️admission.json" with {type:"json"};
import authority from "../../../🧬️schema/📥️authority.json" with {type:"json"};
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import {decodeSharedListsV1,encodeSharedListsV1} from "../🫙️shared-lists/🟦️.ts";

type OwnerEntryV1=Readonly<{facts:unknown;rows:readonly unknown[]}>;
type RecordIndexV1=Readonly<{key:string;bytes:number;hash:string}>;
type HeaderV1=Readonly<{version:1;scope:string;format:string;sequence:number;root?:string;records:readonly RecordIndexV1[]}>;
type BatchV1={path:string;stamp:Stats;root?:string;records:Map<string,LocationV1>};
type LocationV1={batch:BatchV1;offset:number;record:RecordIndexV1};
type CheckpointPortV1=Readonly<{
 check():void;
 refused?(rows:readonly unknown[],storedAt:number):boolean;
 yieldContinuation():Promise<void>;
 publish(paths:readonly string[],plan:{peakBytes:number;retainedDeltaBytes:number},write:()=>void):true|CheckpointDeclineV1;
}>;
/** 🧯️ Why a flush was not written: the volume of the packs has too little room left (`disk-headroom`: what it has, what the pack needs, the reserve to keep and the size of the volume). */
export type CheckpointDeclineV1=Readonly<{reason:"disk-headroom";availableBytes:number;neededBytes:number;reserveBytes:number;capacityBytes:number}>;
/** 💽️ The room a progress pack needs on its volume: the pack and a reserve of 2 GiB, or a tenth of a volume that is smaller than twenty (a 4 GiB image keeps 410 MB, not half of itself), so a small volume that is half full still takes the packs of a graph read. Pure.
 * @see ./🧪️tests/🟦️.ts */
export function progressHeadroomVerdictV1(facts:Readonly<{availableBytes:number;capacityBytes:number;neededBytes:number}>,minimumReserveBytes:number=2*1024**3):true|CheckpointDeclineV1{
 const reserveBytes=Math.min(minimumReserveBytes,Math.floor(facts.capacityBytes/10));
 return facts.availableBytes-facts.neededBytes>=reserveBytes?true:{reason:"disk-headroom",availableBytes:facts.availableBytes,neededBytes:facts.neededBytes,reserveBytes,capacityBytes:facts.capacityBytes};
}

const limits=schema.$defs.Limits.const,kinds=authority.definitions.ObservationKind.enum;
const validity=(kind:"Header"|"Record",value:unknown)=>validateJsonSchemaSubset(schema.$defs[kind],value,schema).length===0;
const ownerFactsSchema={$defs:admission.$defs,$ref:"#/$defs/ownerFacts"};
const digest=(value:string|Uint8Array)=>hash("sha256",value,"hex");
const slotV1=(sequence:number)=>(sequence%limits.slots).toString(16).padStart(2,"0");
const missing=(error:unknown)=>(error as NodeJS.ErrnoException).code==="ENOENT";
const decode=(bytes:Uint8Array)=>new TextDecoder("utf-8",{fatal:true}).decode(bytes);
const same=(a:Stats,b:Stats)=>a.dev===b.dev&&a.ino===b.ino&&a.nlink===b.nlink&&a.size===b.size&&a.mtimeMs===b.mtimeMs&&a.ctimeMs===b.ctimeMs;

function boundedFacts(entry:unknown,key:string,maximum:number,check:()=>void):string{
 check();
 const {text}=encodeSharedListsV1(entry);
 check();
 if(typeof text!=="string"||text.length>maximum)throw Error("Owner checkpoint facts exceed their finite size");
 return '{"key":'+JSON.stringify(key)+',"facts":'+text+"}";
}

async function bytesAt(file:FileHandle,length:number,offset:number,check:()=>void):Promise<Buffer>{
 const bytes=Buffer.alloc(length);
 for(let at=0;at<length;){
  check();
  const {bytesRead}=await file.read(bytes,at,length-at,offset+at);
  if(!bytesRead)throw Error("Incomplete owner checkpoint");
  at+=bytesRead;
 }
 check();
 return bytes;
}

/** 🧷️ Looks up completed owner observations in quota-owned bounded packs. The caller holds the selected graph writer and revalidates every observation before adoption. `root` is the tree the reader runs on: batches record it, and a batch recorded under another root of the same format is read as it reads under this one (see {@link openSiblingOwnerCheckpointsV1}).
 * @see ../../../👁️observation/🏚️relocation/🟨️.mjs `rebaseBetweenRootsV1` */
export async function openOwnerCheckpointV1(directory:string,scope:string,format:string,port:CheckpointPortV1,root?:string){
 const {check}=port,lookups=new Map<string,LocationV1>(),batches=new Map<string,BatchV1>(),pending=new Map<string,Buffer>();
 let pendingBytes=0,sequence=0,lost=0,declined=0,failed=0,written=0,lastFailure:string|undefined,lastDecline:CheckpointDeclineV1|undefined;
 const keyOf=(suffix:string)=>digest(JSON.stringify([format,suffix]));
 check();
 const parent=await lstat(dirname(directory));
 if(!parent.isDirectory())throw Error("Original owner checkpoint parent required");
 await mkdir(directory).catch(error=>{if(error.code!=="EEXIST")throw error;});
 const original=await lstat(directory);
 if(!original.isDirectory()||original.dev!==parent.dev)throw Error("Original owner checkpoint directory required");
 check();
 const directoryHolds=(status:Stats)=>status.isDirectory()&&status.dev===original.dev&&status.ino===original.ino;
 const owned=(stamp:Stats)=>stamp.isFile()&&stamp.nlink===1&&stamp.dev===original.dev&&Number.isSafeInteger(stamp.size)&&stamp.size>=0;
 const regular=(stamp:Stats)=>owned(stamp)&&stamp.size<=limits.maximumPackBytes;
 const read=async<T>(path:string,known:Stats|undefined,body:(file:FileHandle,stamp:Stats)=>Promise<T>):Promise<T|undefined>=>{
  try{
   check();
   const stamp=await lstat(path);
   if(!regular(stamp)||known&&!same(stamp,known)||!directoryHolds(await lstat(directory)))return undefined;
   const file=await open(path,constants.O_RDONLY|(constants.O_NOFOLLOW??0)|(constants.O_NONBLOCK??0));
   try{
    if(!same(stamp,await file.stat()))return undefined;
    const value=await body(file,stamp);
    if(!same(stamp,await file.stat())||!same(stamp,await lstat(path))||!directoryHolds(await lstat(directory)))return undefined;
    check();
    return value;
   }finally{await file.close();}
  }catch{check();return undefined;}
 };
 const adopt=(path:string,stamp:Stats,header:HeaderV1,start:number)=>{
  for(const [key,location] of batches.get(path)?.records??[])if(lookups.get(key)===location)lookups.delete(key);
  const batch:BatchV1={path,stamp,...header.root===undefined?{}:{root:header.root},records:new Map()};
  let offset=start;
  for(const record of header.records){
   const location={batch,offset,record};
   batch.records.set(record.key,location);
   lookups.set(record.key,location);
   offset+=record.bytes;
  }
  batches.set(path,batch);
 };
 const found:{path:string;stamp:Stats;header:HeaderV1;start:number}[]=[];
 for(let slot=0;slot<limits.slots;slot++){
  const name=slotV1(slot),path=join(directory,name+".pack");
  const row=await read(path,undefined,async(file,stamp)=>{
   const bytes=await bytesAt(file,Math.min(stamp.size,limits.maximumHeaderBytes),0,check);
   const newline=bytes.indexOf(10);
   if(newline<0)return undefined;
   const header=JSON.parse(decode(bytes.subarray(0,newline))) as HeaderV1;
   if(!validity("Header",header)||header.scope!==scope||header.format!==format||slotV1(header.sequence)!==name)return undefined;
   const start=newline+1;
   let end=start,kept=0;
   for(const record of header.records){if(end+record.bytes>stamp.size)break;end+=record.bytes;kept++;}
   if(kept===0)return undefined;
   return {path,stamp,header:kept===header.records.length?header:{...header,records:header.records.slice(0,kept)},start};
  });
  if(row)found.push(row);
  if((slot+1)%16===0)await port.yieldContinuation();
 }
 for(const row of found.sort((left,right)=>left.header.sequence-right.header.sequence)){
  adopt(row.path,row.stamp,row.header,row.start);
  sequence=row.header.sequence+1;
 }

 const existing=(path:string)=>{
  let stamp:Stats;
  try{stamp=lstatSync(path);}catch(error){if(missing(error))return undefined;throw error;}
  if(!owned(stamp))throw Error("Original owner checkpoint leaf required");
  return stamp;
 };
 const carried=(path:string,room:number,limit:number)=>{
  const batch=batches.get(path),rows:[string,Buffer][]=[];
  if(batch===undefined||room<=0)return rows;
  let file:number|undefined;
  try{
   for(const [key,location] of batch.records){
    if(rows.length>=room||lookups.get(key)!==location||pending.has(key))continue;
    file??=openSync(path,constants.O_RDONLY|(constants.O_NOFOLLOW??0));
    const bytes=Buffer.alloc(location.record.bytes);
    if(readSync(file,bytes,0,bytes.length,location.offset)!==bytes.length||digest(bytes)!==location.record.hash)continue;
    if(bytes.length>limit)continue;
    limit-=bytes.length;rows.push([key,bytes]);
   }
  }catch{}finally{if(file!==undefined)closeSync(file);}
  return rows;
 };
 const flush=(final=false):boolean=>{
  const verify=final?()=>undefined:check;
  verify();
  if(pending.size===0||sequence>=Number.MAX_SAFE_INTEGER)return lost===0&&pending.size===0;
  const maximum=limits.maximumPackBytes-limits.maximumHeaderBytes,path=join(directory,slotV1(sequence)+".pack"),temporary=path+".tmp",taken:[string,Buffer][]=[];
  let total=0;
  for(const entry of pending){
   if(taken.length>=limits.maximumRecords||total+entry[1].length>maximum&&taken.length>0)break;
   taken.push(entry);total+=entry[1].length;
  }
  const records=[...taken,...carried(path,limits.maximumRecords-taken.length,maximum-total)];
  const listed=records.map(([key,bytes])=>({key,bytes:bytes.length,hash:digest(bytes)}));
  const header:HeaderV1={version:1,scope,format,sequence,...root===undefined?{}:{root},records:listed};
  const index=Buffer.from(JSON.stringify(header)+"\n");
  const bytes=Buffer.concat([index,...records.map(([,value])=>value)]);
  try{
   if(!directoryHolds(lstatSync(directory)))throw Error("Owner checkpoint directory changed");
   const previous=existing(path),staged=existing(temporary),keys=new Set(listed.map(row=>row.key)),dead=[...batches.values()].filter(batch=>batch.path!==path&&batch.records.size>0&&[...batch.records.entries()].every(([key,location])=>keys.has(key)||lookups.get(key)!==location)).map(batch=>({path:batch.path,bytes:batch.stamp.size}));
   const verdict=port.publish([path,temporary,...dead.map(row=>row.path)],{peakBytes:bytes.length,retainedDeltaBytes:bytes.length-(previous?.size??0)-(staged?.size??0)-dead.reduce((sum,row)=>sum+row.bytes,0)},()=>{
    verify();
    if(!directoryHolds(lstatSync(directory)))throw Error("Owner checkpoint directory changed");
    if(staged)rmSync(temporary);
    const file=openSync(temporary,"wx");
    try{writeFileSync(file,bytes);fsyncSync(file);}finally{closeSync(file);}
    verify();
    renameSync(temporary,path);
    for(const row of dead){try{rmSync(row.path);}catch(error){if(!missing(error))throw error;}}
   });
   if(verdict===true){
    written++;
    for(const row of dead)batches.delete(row.path);
    adopt(path,lstatSync(path),header,index.length);
    sequence++;
    for(const [key] of taken){pending.delete(key);}
    pendingBytes=0;for(const value of pending.values())pendingBytes+=value.length;
   }else{declined++;lastDecline=verdict;}
  }catch(error){verify();failed++;lastFailure=error instanceof Error?error.message:String(error);}
  return lost===0&&pending.size===0;
 };

 return {
  async read(suffix:string):Promise<OwnerEntryV1|undefined>{
   const key=keyOf(suffix),location=lookups.get(key);
   if(!location)return undefined;
   return read(location.batch.path,location.batch.stamp,async(file,stamp)=>{
    const bytes=await bytesAt(file,location.record.bytes,location.offset,check);
    if(digest(bytes)!==location.record.hash)return undefined;
    const record=JSON.parse(decode(bytes));
    if(validity("Record",record))record.facts=decodeSharedListsV1(record.facts);
    if(!validity("Record",record)||record.key!==key||validateJsonSchemaSubset(ownerFactsSchema,record.facts).length||record.facts.project.name!==suffix.split("\0",1)[0])return undefined;
    const decoded=decodeAuthorityObservationsV1(record.observations,kinds,check),former=location.batch.root;
    if(!decoded.length)return undefined;
    const moved=root===undefined||former===undefined||former===root?{facts:record.facts,rows:decoded}:rebaseBetweenRootsV1({facts:record.facts,rows:decoded},former,root);
    return moved!==undefined&&!port.refused?.(moved.rows,stamp.mtimeMs)?moved:undefined;
   });
  },
  save(suffix:string,entry:OwnerEntryV1):void{
   check();
   if(!entry.rows.length||sequence>=Number.MAX_SAFE_INTEGER)return;
   const key=keyOf(suffix),maximum=limits.maximumPackBytes-limits.maximumHeaderBytes;
   let bytes:Buffer;
   try{
    const prefix=boundedFacts(entry.facts,key,maximum,check).slice(0,-1)+',"observations":';
    bytes=Buffer.from(prefix+encodeAuthorityObservationsV1(entry.rows as never,maximum-Buffer.byteLength(prefix)-1,check)+"}");
    if(bytes.length>maximum){lost++;return;}
   }catch{check();lost++;return;}
   pendingBytes+=bytes.length-(pending.get(key)?.length??0);
   pending.delete(key);pending.set(key,bytes);
   while(pending.size>limits.maximumRecords||pendingBytes>maximum){const [oldest,value]=pending.entries().next().value!;pending.delete(oldest);pendingBytes-=value.length;lost++;}
   flush();
  },
  flush,
  stats:()=>({lost,declined,failed,written,pending:pending.size,...lastFailure===undefined?{}:{lastFailure},...lastDecline===undefined?{}:{lastDecline}}),
 };
}


/** 🧭️ The owner checkpoints of one read: the packs of its own scope (written under the process' own custody, never charged to the optional cache quota, because they are progress and not cache) and every pack of every other scope of the same admission format, newest scope first. A record is keyed by the owner's question and the admission format alone, so a read in any scope, a retry or a replacement worker reuses every owner of an earlier read; whether the owner still holds is decided by the caller, which revalidates the content facts of the stored observations. Scopes beyond `budgetBytes` of packs (oldest first) and beyond `maximumAgeMilliseconds` are removed when a read opens.
 * @see ./🧪️tests/🧭️content-key/🟦️.ts */
export async function openProgressOwnerCheckpointV1(inferenceDirectory:string,scope:string,format:string,port:CheckpointPortV1,root?:string,{budgetBytes=4*1024**3,maximumAgeMilliseconds=7*86_400_000,now=Date.now()}:{budgetBytes?:number;maximumAgeMilliseconds?:number;now?:number}={}){
 if(!/^[a-f0-9]{64}$/u.test(scope))throw Error("Exact selected graph scope required");
 const base=join(inferenceDirectory,"progress");
 await mkdir(base,{recursive:true});
 const others:{scope:string;directory:string;at:number;bytes:number}[]=[];
 for(const name of await readdir(base)){
  if(name===scope||!/^[a-f0-9]{64}$/u.test(name))continue;
  const directory=join(base,name);let bytes=0,at=0;
  try{
   const status=await lstat(directory);if(!status.isDirectory())continue;
   at=status.mtimeMs;
   for(const file of await readdir(directory)){try{const stat=await lstat(join(directory,file));bytes+=stat.size;at=Math.max(at,stat.mtimeMs);}catch{}}
  }catch{continue;}
  others.push({scope:name,directory,at,bytes});
 }
 others.sort((a,b)=>b.at-a.at||(a.scope<b.scope?-1:1));
 let kept=0;const live:typeof others=[];
 for(const row of others){
  kept+=row.bytes;
  if(now-row.at>maximumAgeMilliseconds||kept>budgetBytes){try{await rm(row.directory,{recursive:true,force:true});}catch{port.check();}continue;}
  live.push(row);
 }
 const own=await openOwnerCheckpointV1(join(base,scope),scope,format,port,root);
 let opened:Promise<readonly Awaited<ReturnType<typeof openOwnerCheckpointV1>>[]>|undefined;
 const others_=()=>opened??=(async()=>{
  const readers:Awaited<ReturnType<typeof openOwnerCheckpointV1>>[]=[];
  for(const row of live){port.check();try{readers.push(await openOwnerCheckpointV1(row.directory,row.scope,format,port,root));}catch{port.check();}}
  return readers;
 })();
 return {
  async read(suffix:string):Promise<OwnerEntryV1|undefined>{
   const entry=await own.read(suffix);if(entry!==undefined)return entry;
   for(const reader of await others_()){const found=await reader.read(suffix);if(found!==undefined)return found;}
   return undefined;
  },
  save:own.save,flush:own.flush,stats:own.stats,
 };
}
