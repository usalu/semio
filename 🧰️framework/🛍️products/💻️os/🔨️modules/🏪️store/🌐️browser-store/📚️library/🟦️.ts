import {validateJsonSchemaSubset} from "../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {BrowserStoreErrorV1,type BrowserEntryV1,type BrowserStoreV1} from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};

export const BROWSER_DOCUMENT_FILE_V1=schema.definitions.Container.const;
export type BrowserBlobV1=Readonly<{hash:string;mediaType:string;encoding:string;bytes:Uint8Array}>;
/** 🫧️ What the library needs of the pinned blob store; a holder keeps its blobs until it acknowledges. */
export type BrowserBlobsV1=Readonly<{get(hash:string):Promise<BrowserBlobV1|undefined>;pin(holder:string,blobs:readonly BrowserBlobV1[]):Promise<void>;hold(holder:string,hashes:readonly string[]):Promise<readonly string[]>;acknowledge(holder:string):Promise<unknown>}>;
export const browserBlobHolderV1=(id:string):string=>`browser:${id}`;
/** 🫴️ A document as it is right now, saved or not: its archive, the images its newest edits name, and its name and schema. */
export type BrowserPresentDocumentV1=Readonly<{archive:Uint8Array;references:readonly string[];name:string;schema:string}>;

type BrowserLibraryListenerV1=Parameters<BrowserStoreV1["subscribe"]>[0];

export type BrowserLibraryV1=Readonly<{
 list(options?:Readonly<{deleted?:boolean}>):Promise<readonly BrowserEntryV1[]>;
 create(name:string,schema:string,origin?:string):Promise<string>;
 rename(id:string,name:string):Promise<void>;
 duplicate(id:string,name:string):Promise<string>;
 remove(id:string):Promise<void>;
 restore(id:string):Promise<void>;
 purge(id:string):Promise<void>;
 thumbnail(id:string):Promise<Uint8Array|null>;
 file(id:string,present?:BrowserPresentDocumentV1):Promise<Uint8Array>;
 open(file:Uint8Array):Promise<string>;
 subscribe(listener:BrowserLibraryListenerV1):()=>void;
}>;

/** 📦️ One self-contained document file: the header, then the archive, then every image it names. */
export async function documentFileV1(about:Readonly<{name:string;schema:string}>,archive:Uint8Array,parts:readonly BrowserBlobV1[]):Promise<Uint8Array>{
 const header=new TextEncoder().encode(JSON.stringify({format:BROWSER_DOCUMENT_FILE_V1.format,schema:about.schema,name:about.name,archive:archive.byteLength,blobs:parts.map(part=>({hash:part.hash,mediaType:part.mediaType,encoding:part.encoding,bytes:part.bytes.byteLength}))}));
 return new Uint8Array(await new Blob([BROWSER_DOCUMENT_FILE_V1.magic,`${header.byteLength}\n`,header,archive as Uint8Array<ArrayBuffer>,...parts.map(part=>part.bytes as Uint8Array<ArrayBuffer>)]).arrayBuffer());
}

/** 🛟️ The file of a drawing as the store holds it, for when nothing else of it works: no program, worker or lane takes part.
 * An image that cannot be read within `patience` is left out and said so; `complete` is then `false`. */
export async function storedDocumentFileV1(store:Pick<BrowserStoreV1,"read"|"list"|"references">,blobs:Pick<BrowserBlobsV1,"get">,id:string,name:string,patience=3_000):Promise<Readonly<{name:string;bytes:Uint8Array;complete:boolean}>>{
 const document=await store.read(id);
 if(!document)throw new BrowserStoreErrorV1("failed");
 const kept=await store.list().then(rows=>rows.find(row=>row.id===id),()=>undefined);
 let complete=true;
 const hashes=await store.references(id).catch(()=>{complete=false;return [] as readonly string[];});
 const within=(hash:string)=>Promise.race([blobs.get(hash).catch(()=>undefined),new Promise<undefined>(resolve=>setTimeout(resolve,patience))]);
 const parts=(await Promise.all([...new Set(hashes)].sort().map(within))).filter((part):part is BrowserBlobV1=>part!==undefined);
 const about={name:kept?.name||name,schema:kept?.schema??""};
 return {name:about.name,bytes:await documentFileV1(about,document.bytes,parts),complete:complete&&parts.length===new Set(hashes).size};
}

/** 📚️ The library over the browser store and the blob store: a copy holds the same images, a purged document releases them, and a saved file carries them.
 * @see ../🧬️schema/🔣️.json */
export function browserLibraryV1(store:BrowserStoreV1,blobs:BrowserBlobsV1,identity:()=>string=()=>crypto.randomUUID()):BrowserLibraryV1{
 const entry=async(id:string):Promise<BrowserEntryV1>=>{const found=(await store.list()).find(row=>row.id===id)??(await store.list({deleted:true})).find(row=>row.id===id);if(!found)throw new BrowserStoreErrorV1("failed");return found;};
 return Object.freeze({
  list:options=>store.list(options),
  async create(name,kind,origin){const id=identity();await store.create(id,name,kind,origin);return id;},
  rename:(id,name)=>store.rename(id,name),
  async duplicate(id,name){
   const copy=identity(),held=await store.references(id);
   if(held.length&&(await blobs.hold(browserBlobHolderV1(copy),held)).length){await blobs.acknowledge(browserBlobHolderV1(copy));throw new BrowserStoreErrorV1("failed");}
   await store.duplicate(id,copy,name);return copy;
  },
  remove:id=>store.remove(id),
  restore:id=>store.restore(id),
  async purge(id){await store.purge(id);await blobs.acknowledge(browserBlobHolderV1(id));},
  thumbnail:id=>store.thumbnail(id),
  async file(id,present){
   let about:Readonly<{name:string;schema:string}>,archive:Uint8Array,stored:readonly string[];
   if(present){
    about=present;archive=present.archive;
    stored=await store.references(id);
   }else{
    const document=await store.read(id);
    if(!document)throw new BrowserStoreErrorV1("failed");
    about=await entry(id);archive=document.bytes;stored=await store.references(id);
   }
   const parts:BrowserBlobV1[]=[];
   for(const hash of [...new Set([...stored,...present?.references??[]])].sort()){const blob=await blobs.get(hash);if(!blob)throw new BrowserStoreErrorV1("failed");parts.push(blob);}
   return documentFileV1(about,archive,parts);
  },
  async open(file){
   const text=new TextDecoder(),magic=BROWSER_DOCUMENT_FILE_V1.magic,end=file.indexOf(10,magic.length);
   if(text.decode(file.subarray(0,magic.length))!==magic||end<0)throw new BrowserStoreErrorV1("failed");
   const length=Number(text.decode(file.subarray(magic.length,end))),start=end+1;
   let header:{format:number;schema:string;name:string;archive:number;blobs:{hash:string;mediaType:string;encoding:string;bytes:number}[]};
   try{header=JSON.parse(text.decode(file.subarray(start,start+length)));}catch(error){throw new BrowserStoreErrorV1("failed",{cause:error});}
   if(header.format>BROWSER_DOCUMENT_FILE_V1.format)throw new BrowserStoreErrorV1("newer");
   if(validateJsonSchemaSubset(schema.definitions.ContainerHeader,header,schema).length||start+length+header.archive+header.blobs.reduce((sum,blob)=>sum+blob.bytes,0)!==file.byteLength)throw new BrowserStoreErrorV1("failed");
   let at=start+length;
   const take=(count:number):Uint8Array=>file.slice(at,at+=count),id=identity(),archive=take(header.archive),parts=header.blobs.map(blob=>({hash:blob.hash,mediaType:blob.mediaType,encoding:blob.encoding,bytes:take(blob.bytes)}));
   if(parts.length)await blobs.pin(browserBlobHolderV1(id),parts);
   await store.create(id,header.name,header.schema);
   const written=await store.write(id,archive,null,{references:parts.map(part=>part.hash)});
   if(!written.ok)throw new BrowserStoreErrorV1(written.reason);
   return id;
  },
  subscribe:listener=>store.subscribe(listener,{local:true}),
 } satisfies BrowserLibraryV1);
}
