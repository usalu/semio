import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {validateJsonSchemaSubset} from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {SEMIO_POLICY_V1 as policy,semioHashV1,semioOutputsDigestV1,type SemioEntryV1} from "../🟦️.ts";
import {sleepUnlessAborted} from "../../../../../../../../🔨️modules/⏳️async/📦️packages/🟦️typescript/🔔️event-wait/🟦️.ts";

/** 🌐️ The shared cache a build may read from and write to besides its local store; every failure is a miss, never a build failure. */
export interface SemioRemoteV1{
 get(key:string,signal?:AbortSignal):Promise<Uint8Array|undefined>;
 put(key:string,bytes:Uint8Array,signal?:AbortSignal):Promise<void>;
}

const encoder=new TextEncoder(),decoder=new TextDecoder("utf-8",{fatal:true});

/** 📦️ Packs an entry and the blobs it names into one archive: magic, header length, header JSON, then the blobs in header order. */
export async function packSemioEntryV1(entry:SemioEntryV1,readBlob:(sha:string)=>Promise<Uint8Array>,signal?:AbortSignal):Promise<Uint8Array>{
 signal?.throwIfAborted();
 const blobs:Uint8Array[]=[],shas=[...new Set(entry.files.filter(file=>file.kind==="file").map(file=>file.sha256!))].sort(),magic=encoder.encode(policy.archiveMagic);
 let size=magic.length+4;
 for(const sha of shas){
  const blob=await readBlob(sha);
  signal?.throwIfAborted();
  size+=blob.length;
  if(size>policy.maximumEntryBytes)throw Error("Bounded cache entry size required");
  blobs.push(blob);
 }
 const header=encoder.encode(JSON.stringify({entry,blobs:shas.map((sha,at)=>({sha256:sha,length:blobs[at]!.length}))}));
 size+=header.length;
 if(size>policy.maximumEntryBytes)throw Error("Bounded cache entry size required");
 const output=new Uint8Array(size),view=new DataView(output.buffer);
 output.set(magic,0);view.setUint32(magic.length,header.length);output.set(header,magic.length+4);
 let at=magic.length+4+header.length;
 for(const blob of blobs){output.set(blob,at);at+=blob.length;}
 return output;
}

/** 📭️ Verifies the complete archive and its content before admitting any blob to the local store. */
export async function unpackSemioEntryV1(bytes:Uint8Array,key:string,writeBlob:(sha:string,bytes:Uint8Array)=>Promise<void>,accept?:(entry:SemioEntryV1)=>boolean|Promise<boolean>,signal?:AbortSignal):Promise<SemioEntryV1>{
 signal?.throwIfAborted();
 const magic=encoder.encode(policy.archiveMagic);
 if(bytes.length>policy.maximumEntryBytes||bytes.length<magic.length+4||!magic.every((value,at)=>bytes[at]===value))throw Error("Closed cache archive required");
 const view=new DataView(bytes.buffer,bytes.byteOffset,bytes.byteLength),length=view.getUint32(magic.length),start=magic.length+4;
 if(start+length>bytes.length)throw Error("Closed cache archive required");
 let header:{entry:SemioEntryV1;blobs:{sha256:string;length:number}[]};
 try{header=JSON.parse(decoder.decode(bytes.subarray(start,start+length)));}catch{throw Error("Closed cache archive required");}
 if(validateJsonSchemaSubset(schema.definitions.CacheArchiveHeader,header,schema).length||header.entry.key!==key||header.blobs.length>policy.maximumOutputFiles||(accept&&!await accept(header.entry))||semioOutputsDigestV1(header.entry.files)!==header.entry.digest)throw Error("Closed cache archive required");
 let at=start+length;
 const wanted=new Set(header.entry.files.filter(file=>file.kind==="file").map(file=>file.sha256!)),verified=new Map<string,Uint8Array>();
 if(header.blobs.length!==wanted.size)throw Error("Closed cache archive required");
 for(const {sha256, length} of header.blobs){
  signal?.throwIfAborted();
  if(!Number.isSafeInteger(length)||length>bytes.length-at||!wanted.delete(sha256))throw Error("Closed cache archive required");
  const body=bytes.subarray(at,at+length);at+=length;
  if(semioHashV1(body)!==sha256)throw Error("Closed cache archive required");
  verified.set(sha256,body);
 }
 if(at!==bytes.length)throw Error("Closed cache archive required");
 for(const [sha256,body] of verified){
  signal?.throwIfAborted();
  await writeBlob(sha256,body);
 }
 signal?.throwIfAborted();
 return header.entry;
}

const discard=(response:Response|undefined)=>{void response?.body?.cancel().catch(()=>undefined);};

async function readArchive(response:Response,signal:AbortSignal):Promise<Uint8Array|undefined>{
 if(Number(response.headers.get("content-length"))>policy.maximumEntryBytes){discard(response);return undefined;}
 if(!response.body)return new Uint8Array();
 const reader=response.body.getReader(),chunks:Uint8Array[]=[];
 const cancel=()=>{void reader.cancel().catch(()=>undefined);};
 let size=0,complete=false;
 signal.addEventListener("abort",cancel,{once:true});
 try{
  signal.throwIfAborted();
  for(;;){
   const {done,value}=await reader.read();
   signal.throwIfAborted();
   if(done){complete=true;break;}
   if(value.byteLength>policy.maximumEntryBytes-size)return undefined;
   if(value.byteLength){chunks.push(value);size+=value.byteLength;}
  }
  if(chunks.length===1)return chunks[0];
  const bytes=new Uint8Array(size);
  let at=0;
  for(const chunk of chunks){bytes.set(chunk,at);at+=chunk.length;}
  return bytes;
 }finally{
  signal.removeEventListener("abort",cancel);
  if(!complete)cancel();
  reader.releaseLock();
 }
}

/** 🛰️ Speaks the write-once blob route of the in-house cache server (`/v1/cache/<key>` with an optional bearer token). A miss, an error and a timeout all answer "nothing"; an existing key (409) counts as stored. Every attempt is bounded by `timeoutMilliseconds` (the contract's `timeoutSeconds`, else the policy's) and a transport failure or a 5xx answer is repeated up to `retries` times (the contract's `retries`, else not at all) with a short jittered back-off before it counts as a miss. */
export function semioHttpRemoteV1(options:Readonly<{url:string;token?:string;fetch?:typeof fetch;timeoutMilliseconds?:number;retries?:number;backoffMilliseconds?:number}>):SemioRemoteV1{
 const call=options.fetch??fetch,base=options.url.replace(/\/+$/u,"")+policy.remotePath+policy.remoteKeyPrefix,headers=options.token?{authorization:"Bearer "+options.token}:{} as Record<string,string>;
 const limit=options.timeoutMilliseconds??policy.remoteTimeoutMilliseconds,retries=options.retries??0,backoff=options.backoffMilliseconds??100;
 const timeout=(signal?:AbortSignal)=>signal?AbortSignal.any([signal,AbortSignal.timeout(limit)]):AbortSignal.timeout(limit);
 const attempt=async(url:string,init:()=>RequestInit,signal?:AbortSignal)=>{
  for(let at=0;;at++){
   signal?.throwIfAborted();
   const deadline=timeout(signal);
   let response:Response|undefined;
   try{response=await call(url,{...init(),signal:deadline});}catch{signal?.throwIfAborted();}
   if(response!==undefined&&response.status<500)return {response,deadline};
   discard(response);
   if(at>=retries)return undefined;
   await sleepUnlessAborted(backoff*2**at*(0.5+Math.random()),signal);
  }
 };
 const remote:SemioRemoteV1={
  async get(key,signal){
   const result=await attempt(base+key,()=>({headers}),signal);
   if(!result?.response.ok){discard(result?.response);signal?.throwIfAborted();return undefined;}
   try{return await readArchive(result.response,result.deadline);}catch{signal?.throwIfAborted();return undefined;}
  },
  async put(key,bytes,signal){
   const result=await attempt(base+key,()=>({method:"PUT",headers:{...headers,"content-type":"application/octet-stream"},body:bytes as BodyInit}),signal);
   discard(result?.response);
   signal?.throwIfAborted();
  }
 };
 return Object.freeze(remote);
}
