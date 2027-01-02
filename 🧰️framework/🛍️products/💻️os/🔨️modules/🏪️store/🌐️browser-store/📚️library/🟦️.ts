import {validateJsonSchemaSubset} from "../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {BROWSER_STORE_POLICY_V1,BrowserStoreErrorV1,type BrowserEntryV1,type BrowserStoreV1,type BrowserCustodyAuthorityV1,type BrowserThumbnailV1,type BrowserRecoverySelectionV1} from "../🟦️.ts";
import {browserCustodyHolderV1,withBrowserCustodyV1,type BrowserCustodyAcknowledgementV1} from "../🔒️custody/🟦️.ts";
import {recoverBrowserCustodyV1} from "../🔒️custody/🧹️recovery/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};

export const BROWSER_DOCUMENT_FILE_V1=schema.definitions.Container.const;
export type BrowserBlobV1=Readonly<{hash:string;mediaType:string;encoding:string;bytes:Uint8Array}>;
/** 🫧️ What the library needs of the pinned blob store; a holder keeps its blobs until it acknowledges. */
export type BrowserBlobsV1=Readonly<{get(hash:string):Promise<BrowserBlobV1|undefined>;pin(holder:string,blobs:readonly BrowserBlobV1[],options?:Readonly<{signal?:AbortSignal}>):Promise<void>;hold(holder:string,hashes:readonly string[],options?:Readonly<{signal?:AbortSignal}>):Promise<readonly string[]>;acknowledge(holder:string):Promise<BrowserCustodyAcknowledgementV1>}>;
/** 🫴️ A document as it is right now, saved or not: its archive, the images its newest edits name, and its name and schema. */
export type BrowserPresentDocumentV1=Readonly<{archive:Uint8Array;references:readonly string[];name:string;schema:string}>;

type BrowserLibraryListenerV1=Parameters<BrowserStoreV1["subscribe"]>[0];

export type BrowserLibraryV1=Readonly<{
 list(options?:Readonly<{deleted?:boolean}>):Promise<readonly BrowserEntryV1[]>;
 create(name:string,schema:string,origin?:string):Promise<string>;
 keepLinkedArchive(name:string,schema:string,documentId:string,archive:Uint8Array,prepare:(id:string,custody:BrowserCustodyAuthorityV1)=>Promise<readonly string[]>,signal:AbortSignal,verifyPublication?:()=>Promise<void>):Promise<string>;
 rename(id:string,name:string):Promise<void>;
 duplicate(id:string,name:string,signal?:AbortSignal):Promise<string>;
 copyVersion(id:string,name:string,selection:BrowserRecoverySelectionV1):Promise<string>;
 remove(id:string):Promise<void>;
 restore(id:string):Promise<void>;
 purge(id:string):Promise<void>;
 thumbnail(id:string):Promise<BrowserThumbnailV1|null>;
 file(id:string,present?:BrowserPresentDocumentV1,signal?:AbortSignal):Promise<Uint8Array>;
 open(file:Uint8Array,signal?:AbortSignal):Promise<string>;
 subscribe(listener:BrowserLibraryListenerV1):()=>void;
}>;

/** 📦️ One self-contained document file: the header, then the archive, then every image it names. */
export async function documentFileV1(about:Readonly<{name:string;schema:string}>,archive:Uint8Array,parts:readonly BrowserBlobV1[]):Promise<Uint8Array>{
 const header=new TextEncoder().encode(JSON.stringify({format:BROWSER_DOCUMENT_FILE_V1.format,schema:about.schema,name:about.name,archive:archive.byteLength,blobs:parts.map(part=>({hash:part.hash,mediaType:part.mediaType,encoding:part.encoding,bytes:part.bytes.byteLength}))}));
 return new Uint8Array(await new Blob([BROWSER_DOCUMENT_FILE_V1.magic,`${header.byteLength}\n`,header,archive as Uint8Array<ArrayBuffer>,...parts.map(part=>part.bytes as Uint8Array<ArrayBuffer>)]).arrayBuffer());
}

/** 🛟️ The file of a drawing as the store holds it, for when nothing else of it works: no program, worker or lane takes part.
 * An image that cannot be read within `patience` is left out and said so; `complete` is then `false`. */
export async function storedDocumentFileV1(store:Pick<BrowserStoreV1,"readBackup">,blobs:Pick<BrowserBlobsV1,"get">,id:string,name:string,patience=schema.definitions.BackupImageReads.const.patienceMilliseconds):Promise<Readonly<{name:string;bytes:Uint8Array;complete:boolean}>>{
 const saved=await store.readBackup(id);
 if(!saved)throw new BrowserStoreErrorV1("failed");
 const {document,entry}=saved,hashes=[...new Set(saved.references)].sort();
 const collected = new Array<BrowserBlobV1 | undefined>(hashes.length);
 const deadline = Promise.withResolvers<undefined>();
 let cursor = 0, expired = false;
 const alarm = setTimeout(() => { expired = true; deadline.resolve(undefined); }, patience);
 const read = async () => {
  while (!expired && cursor < hashes.length) {
   const index = cursor++, hash = hashes[index]!;
   collected[index] = await Promise.race([
    Promise.resolve().then(() => blobs.get(hash)).catch(() => undefined),
    deadline.promise,
   ]);
  }
 };
 try {
  await Promise.all(Array.from({ length: Math.min(hashes.length, schema.definitions.BackupImageReads.const.maximumConcurrent) }, read));
 } finally {
  clearTimeout(alarm);
  deadline.resolve(undefined);
 }
 const parts = collected.filter((part): part is BrowserBlobV1 => part !== undefined);
 const about={name:entry?.name||name,schema:entry?.schema??""};
 return {name:about.name,bytes:await documentFileV1(about,document.bytes,parts),complete:parts.length===hashes.length};
}

/** 🛑️ Lets the caller stop waiting for a read whose storage port cannot cancel it. */
async function readWithSignal<T>(read:()=>Promise<T>,signal?:AbortSignal):Promise<T>{
 if(!signal)return read();
 signal.throwIfAborted();
 const cancelled=Promise.withResolvers<never>(),abort=()=>cancelled.reject(signal.reason);
 signal.addEventListener("abort",abort,{once:true});
 try{return await Promise.race([cancelled.promise,Promise.resolve().then(()=>{signal.throwIfAborted();return read();})]);}
 finally{signal.removeEventListener("abort",abort);}
}

/** 🗝️ Maps an exact artifact identity to the browser key reserved for kept links. */
export function linkedBrowserDocumentKeyV1(documentId: string): string | null {
 const key = `artifact:${documentId}`;
 return documentId.length && key.length <= schema.definitions.Id.maxLength ? key : null;
}

/** 📚️ The library over the browser store and the blob store: a copy holds the same images, a purged document releases them, and a saved file carries them.
 * @see ../🧬️schema/🔣️.json */
export function browserLibraryV1(store:BrowserStoreV1,blobs:BrowserBlobsV1,identity:()=>string=()=>crypto.randomUUID(),locks:Pick<LockManager,"request">|undefined=typeof navigator==="undefined"?undefined:navigator.locks):BrowserLibraryV1{
 const publish=async<T>(id:string,run:(custody:BrowserCustodyAuthorityV1,holder:string)=>Promise<T>,signal?:AbortSignal):Promise<T>=>withBrowserCustodyV1(locks,id,async permit=>{
  signal?.throwIfAborted();await recoverBrowserCustodyV1(store,blobs,id,permit,signal);signal?.throwIfAborted();
  const reserved=await store.reserveCustody(id,permit),custody={generation:reserved.generation,permit},holder=browserCustodyHolderV1(id,reserved.generation);
  try{signal?.throwIfAborted();return await run(custody,holder);}catch(error){
   try{const current=await store.readCustody(id,permit);if(current?.generation===reserved.generation&&current.state==="pending"){if(!await store.retirePendingCustody(id,reserved.generation,permit))throw new Error("browser custody: retirement refused");await recoverBrowserCustodyV1(store,blobs,id,permit);}}catch(cleanup){throw new AggregateError([error,cleanup],"browser custody: cleanup failed");}
   throw error;
  }
 });
 return Object.freeze({
  list:options=>store.list(options),
  async create(name,kind,origin){const id=identity();return publish(id,async custody=>{await store.createReserved(id,name,kind,origin,custody.generation,custody.permit);return id;});},
  async keepLinkedArchive(name,kind,documentId,archive,prepare,signal,verifyPublication){
   const id=linkedBrowserDocumentKeyV1(documentId);
   if(id===null)throw new BrowserStoreErrorV1("failed");
   signal.throwIfAborted();
   if(archive.byteLength>BROWSER_STORE_POLICY_V1.maximumBytes)throw new BrowserStoreErrorV1("quota");
   const bytes=Uint8Array.from(archive);
   return publish(id,async custody=>{
    const references=await prepare(id,custody);
    signal.throwIfAborted();
    const expected=[...new Uint8Array(await crypto.subtle.digest("SHA-256",bytes))].map(value=>value.toString(16).padStart(2,"0")).join("");
    try{
     await store.openReserved(id,name,kind,bytes,references,custody,signal);
     signal.throwIfAborted();
     const saved=await store.savedSnapshot(id);
     signal.throwIfAborted();
     if(saved?.head.revision!==1||saved.head.sha256!==expected)throw new BrowserStoreErrorV1("failed");
     await verifyPublication?.();
     signal.throwIfAborted();
     return id;
    }catch(error){
     try{
      const current=await store.readCustody(id,custody.permit);
      if(current?.generation===custody.generation&&current.state==="active"){
       await store.remove(id);
       await store.purgeReserved(id,custody);
       await recoverBrowserCustodyV1(store,blobs,id,custody.permit);
      }
     }catch(cleanup){throw new AggregateError([error,cleanup],"browser linked archive: cleanup failed");}
     throw error;
    }
   },signal);
  },
  rename:(id,name)=>store.rename(id,name),
  async copyVersion(id,name,selection){
   const selected={kind:selection.kind,revision:selection.revision,savedAt:selection.savedAt,bytes:selection.bytes.slice()},copy=identity();if(copy===id)throw new BrowserStoreErrorV1("failed");
   return publish(copy,async(custody,holder)=>{
    const held=await store.references(id);
    if(held.length&&(await blobs.hold(holder,held)).length)throw new BrowserStoreErrorV1("failed");
    await store.copyVersion(id,copy,name,selected,held,custody);return copy;
   });
  },
  async duplicate(id,name,signal){
   signal?.throwIfAborted();
   const copy=identity();if(copy===id)throw new BrowserStoreErrorV1("failed");
   return publish(copy,async(custody,holder)=>{
    for(let attempt=0;;attempt++){
     const held=await readWithSignal(()=>store.references(id),signal);
     if(held.length&&(await blobs.hold(holder,held,{signal})).length)throw new BrowserStoreErrorV1("failed");
     signal?.throwIfAborted();
     try{await store.duplicate(id,copy,name,{...custody,references:held},signal);return copy;}
     catch(error){if(!(error instanceof BrowserStoreErrorV1)||error.reason!=="conflict"||attempt>=2)throw error;}
    }
   },signal);
  },
  remove:id=>store.remove(id),
  restore:id=>store.restore(id),
  async purge(id){await withBrowserCustodyV1(locks,id,async permit=>{const current=await store.readCustody(id,permit);if(current?.state!=="active")throw new BrowserStoreErrorV1("failed");await store.purgeReserved(id,{generation:current.generation,permit});await recoverBrowserCustodyV1(store,blobs,id,permit);});},
  thumbnail:id=>store.thumbnail(id),
  async file(id,present,signal){
   let about:Readonly<{name:string;schema:string}>,archive:Uint8Array,stored:readonly string[];
   if(present){
    about=present;archive=present.archive;
    stored=await readWithSignal(()=>store.references(id),signal);
   }else{
    const saved=await readWithSignal(()=>store.readBackup(id),signal);
    if(!saved?.entry)throw new BrowserStoreErrorV1("failed");
    about=saved.entry;archive=saved.document.bytes;stored=saved.references;
   }
   const parts:BrowserBlobV1[]=[];
   for(const hash of [...new Set([...stored,...present?.references??[]])].sort()){const blob=await readWithSignal(()=>blobs.get(hash),signal);if(!blob)throw new BrowserStoreErrorV1("failed");parts.push(blob);}
   return readWithSignal(()=>documentFileV1(about,archive,parts),signal);
  },
  async open(file,signal){
   signal?.throwIfAborted();
   const magic=BROWSER_DOCUMENT_FILE_V1.magic;
   for(let i=0;i<magic.length;i++)if(file[i]!==magic.charCodeAt(i))throw new BrowserStoreErrorV1("failed");
   let end=magic.length,length=0,digits=0;
   while(end<file.length&&file[end]!==10){
    const digit=file[end]!-48;
    if(digit<0||digit>9||digits>=schema.definitions.ContainerLength.maxLength||(digits>0&&file[magic.length]===48))throw new BrowserStoreErrorV1("failed");
    length=length*10+digit;digits++;end++;
   }
   if(!digits||end>=file.length||!Number.isSafeInteger(length)||length>file.length-end-1)throw new BrowserStoreErrorV1("failed");
   const start=end+1;
   let header:unknown;
   try{header=JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(file.subarray(start,start+length)));}catch(error){throw new BrowserStoreErrorV1("failed",{cause:error});}
   if(typeof header!=="object"||header===null||Array.isArray(header))throw new BrowserStoreErrorV1("failed");
   const format=(header as {format?:unknown}).format;
   if(typeof format==="number"&&Number.isSafeInteger(format)&&format>BROWSER_DOCUMENT_FILE_V1.format)throw new BrowserStoreErrorV1("newer");
   if(validateJsonSchemaSubset(schema.definitions.ContainerHeader,header,schema).length)throw new BrowserStoreErrorV1("failed");
   const value=header as {format:number;schema:string;name:string;archive:number;blobs:{hash:string;mediaType:string;encoding:string;bytes:number}[]};
   let remaining=file.length-start-length;
   const consume=(count:number):void=>{if(!Number.isSafeInteger(count)||count<0||count>remaining)throw new BrowserStoreErrorV1("failed");remaining-=count;};
   consume(value.archive);for(const blob of value.blobs)consume(blob.bytes);
   if(remaining!==0)throw new BrowserStoreErrorV1("failed");
   let at=start+length;
   const take=(count:number):Uint8Array=>file.slice(at,at+=count),id=identity(),archive=take(value.archive),parts=value.blobs.map(blob=>({hash:blob.hash,mediaType:blob.mediaType,encoding:blob.encoding,bytes:take(blob.bytes)}));
   return publish(id,async(custody,holder)=>{
    signal?.throwIfAborted();
    if(parts.length)await blobs.pin(holder,parts,{signal});
    signal?.throwIfAborted();
    await store.openReserved(id,value.name,value.schema,archive,parts.map(part=>part.hash),custody,signal);
    return id;
   },signal);
  },
  subscribe:listener=>store.subscribe(listener,{local:true}),
 } satisfies BrowserLibraryV1);
}
