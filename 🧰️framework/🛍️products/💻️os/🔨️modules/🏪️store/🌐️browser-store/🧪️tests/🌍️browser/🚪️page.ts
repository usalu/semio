import {browserStoreRefusalV1,createBrowserStoreV1,type BrowserStoreV1} from "../../🟦️.ts";
import {createBrowserTabV1,type BrowserTabV1} from "../../🤝️handover/🟦️.ts";
import {openIndexedRecordStoreV1} from "../../🗄️indexed-db/🟦️.ts";
import {openBrowserFileV1,saveBrowserFileV1} from "../../📄️files/🟦️.ts";
import {withBrowserCustodyV1} from "../../🔒️custody/🟦️.ts";
import {withActiveBrowserCustodyV1} from "../../🔒️custody/🧱️active/🟦️.ts";
import {keepBrowserImagesV1} from "../../🫧️images/🟦️.ts";
import {browserBlobStore} from "../../../👷️worker/🧱️blob-cache/🗄️store/🟦️.ts";
import {EncodeJob} from "../../../../../../../🔨️modules/🔲️pixels/🧱️tiles/🟦️.ts";
import {imageReferenceLines} from "../../../../../../../🔨️modules/📡️replication/🎮️mutation/🖼️image-reference/🟦️.ts";
import { browserLibraryV1, documentFileV1, type BrowserBlobV1 } from "../../📚️library/🟦️.ts";
import { readByteFile, writeByteFile, type ByteReference } from "../../../../../../../🔨️modules/📡️replication/🎮️mutation/🧱️byte-reference/🟦️.ts";
import {runBrowserStoreScenarioV1,type ScenarioStep} from "../🎬️scenario/🟦️.ts";

let store:BrowserStoreV1|undefined;
let captured:Awaited<ReturnType<BrowserStoreV1["savedSnapshot"]>>=null;
const seen:unknown[]=[];
let retirements=0;
const open=async(name:string):Promise<BrowserStoreV1>=>{
 if(store)return store;
 store=await createBrowserStoreV1(await openIndexedRecordStoreV1(indexedDB,name),{channel:new BroadcastChannel(name)});
 await navigator.locks.request(`browser-store-fixture:${name}`,()=>withBrowserCustodyV1(navigator.locks,"a",async permit=>{
  if(await store!.readCustody("a",permit))return;
  const {generation}=await store!.reserveCustody("a",permit);
  await store!.createReserved("a","A","s.draw",undefined,generation,permit);
 }));
 store.subscribe(change=>seen.push(change));
 store.onRetired(()=>{retirements++;});
 return store;
};

let tabOfPage:BrowserTabV1|undefined,shownText="",storable=true,revision:number|null=null,late:string|null=null;
const told:string[]=[];
const join_=async(name:string):Promise<BrowserTabV1>=>{
 const records=await open(name);
 return tabOfPage??=createBrowserTabV1({store:records,locks:navigator.locks,channel:new BroadcastChannel(name),hearMs:700,finishMs:5_000,hooks:{
  handOver:async()=>{told.push("asked");if(late!==null){await new Promise(resolve=>setTimeout(resolve,200));shownText=late;late=null;}return (await save()).ok;},
  handedOver:()=>told.push("handed over"),
  lost:()=>told.push("lost"),
 }});
};
const save=async():Promise<Awaited<ReturnType<BrowserStoreV1["write"]>>>=>{
 if(!storable)return {ok:false,reason:"quota"};
 const written=await withActiveBrowserCustodyV1(store!,navigator.locks,"a",({custody})=>store!.write("a",new TextEncoder().encode(shownText),revision,{epoch:tabOfPage!.epoch("a")??-1,custody}));
 if(written.ok)revision=written.revision;
 return written;
};
const image=()=>{const blobs=new Map<string,Uint8Array>(),job=new EncodeJob(1,1);job.step(Uint8Array.of(9,8,7,255),blobs,Number.MAX_SAFE_INTEGER);return {blobs,lines:imageReferenceLines([job.result!])};};
const kind={description:"Document",mime:"application/octet-stream",extension:".semio-document"} as const;

type RetainedAttachmentFixture = Readonly<{
  original: string;
  copy: string;
  title: string;
  schema: string;
  checkpoint: number[];
  byteSize: number;
  modulo: number;
  weight: number;
}>;

const retainedByte = (position: number, fixture: RetainedAttachmentFixture): number => (position * fixture.weight) % fixture.modulo;
const retainedAttachmentOpen = async (name: string, fixture: RetainedAttachmentFixture) => {
 const records = await createBrowserStoreV1(await openIndexedRecordStoreV1(indexedDB, name));
 const blobs = browserBlobStore({ factory: indexedDB });
 const library = browserLibraryV1(records, blobs, () => fixture.original, navigator.locks);
 try {
  const parts: BrowserBlobV1[] = [];
  const file = await writeByteFile(fixture.byteSize, async (from, to) => Uint8Array.from({ length: to - from }, (_, index) => retainedByte(from + index, fixture)), async batch => {
   for (const blob of batch) parts.push({ ...blob, mediaType: "application/octet-stream", encoding: "identity" });
  });
  const archive = await documentFileV1({ name: fixture.title, schema: fixture.schema }, Uint8Array.from(fixture.checkpoint), parts);
  const reopened = await library.open(archive);
  return { reopened, file, referenceCount: (await records.references(reopened)).length };
 } finally { records.close(); }
};

const retainedAttachmentCopy = async (name: string, fixture: RetainedAttachmentFixture, file: ByteReference) => {
 const records = await createBrowserStoreV1(await openIndexedRecordStoreV1(indexedDB, name));
 const blobs = browserBlobStore({ factory: indexedDB });
 const library = browserLibraryV1(records, blobs, () => fixture.copy, navigator.locks);
 const exactFile = async () => {
  const bytes = await readByteFile(file, async hash => (await blobs.get(hash))?.bytes);
  return bytes.length === fixture.byteSize && bytes.every((value, index) => value === retainedByte(index, fixture));
 };
 try {
  const restored = await records.read(fixture.original);
  const afterReload = restored !== null && await exactFile();
  const copy = await library.duplicate(fixture.original, "Copy");
  await library.remove(fixture.original);
  await library.purge(fixture.original);
  const holderCount = (await blobs.holders()).length;
  const exactAfterPurge = await exactFile();
  const remaining = (await library.list()).map(entry => entry.id);
  const roots = await records.references(copy);
  await library.remove(copy);
  await library.purge(copy);
  return {
   afterReload,
   checkpoint: Array.from(restored?.bytes ?? []),
   exactAfterPurge,
   copy,
   holderCount,
   remaining,
   retainedRoot: roots.includes(file.root),
   finalHolders: (await blobs.holders()).length,
  };
 } finally { records.close(); }
};

Object.assign(window,{harness:{
 retainedAttachmentOpen,
 retainedAttachmentCopy,
 writeRandom:async(name:string,length:number,expected:number)=>{const bytes=new Uint8Array(length);for(let at=0;at<length;at+=65536)crypto.getRandomValues(bytes.subarray(at,at+65536));const target=await open(name);return withActiveBrowserCustodyV1(target,navigator.locks,"a",({custody})=>target.write("a",bytes,expected,{custody}));},
 claim:async(name:string)=>{const claimed=await (await join_(name)).claim("a");revision=(await store!.read("a"))?.revision??null;return claimed.role;},
 takeOver:async(name:string)=>{const got=await (await join_(name)).takeOver("a");const stored=await store!.read("a");revision=stored?.revision??null;shownText=stored?new TextDecoder().decode(stored.bytes):"";return got.role;},
 edit:async(text:string)=>{shownText=text;return save();},
 editLate:(text:string)=>{late=text;},
 refuseStorage:(text:string)=>{storable=false;shownText=text;},
 shown:()=>shownText,
 stall:(milliseconds:number)=>{setTimeout(()=>{const end=Date.now()+milliseconds;while(Date.now()<end);},0);},
 told:()=>told,
 keepImage:async()=>{const {blobs,lines}=image(),store=browserBlobStore({factory:indexedDB});await store.cache([...blobs].map(([hash,bytes])=>({hash,mediaType:"application/octet-stream",bytes})));return withBrowserCustodyV1(navigator.locks,"doc",permit=>keepBrowserImagesV1(store,"doc",lines,undefined,undefined,undefined,undefined,{generation:1,permit}));},
 image:async(hashes:string[])=>{const store=browserBlobStore({factory:indexedDB});return Promise.all(hashes.map(async hash=>(await store.get(hash))?.pinned??null));},
 download:(name:string,text:string)=>{Object.assign(window,{showSaveFilePicker:undefined});return saveBrowserFileV1(window,name,new TextEncoder().encode(text),kind);},
 upload:async()=>{Object.assign(window,{showOpenFilePicker:undefined});const found=await openBrowserFileV1(window,[kind]);return found&&{name:found.name,text:new TextDecoder().decode(found.bytes)};},
 scenario:async(name:string,steps:ScenarioStep[])=>runBrowserStoreScenarioV1(await openIndexedRecordStoreV1(indexedDB,name),steps),
 write:async(name:string,text:string,expected:number|null)=>{
  const target=await open(name);
  try{return await withActiveBrowserCustodyV1(target,navigator.locks,"a",({custody})=>target.write("a",new TextEncoder().encode(text),expected,{custody}));}
  catch(error){return {ok:false,reason:browserStoreRefusalV1(error)};}
 },
 writeWithoutWaiting:async(name:string,text:string,expected:number|null)=>{const target=await open(name);void withActiveBrowserCustodyV1(target,navigator.locks,"a",({custody})=>target.write("a",new TextEncoder().encode(text),expected,{custody}));},
 read:async(name:string)=>{const found=await (await open(name)).read("a");return found&&{text:new TextDecoder().decode(found.bytes),revision:found.revision};},
 capture:async(name:string)=>{captured=await (await open(name)).savedSnapshot("a");return captured?.head.revision??null;},
 thumbnail:async(name:string,text:string)=>captured!==null&&(await open(name)).setThumbnailForHead("a",captured.head,new TextEncoder().encode(text)),
 readThumbnail:async(name:string)=>{const picture=await (await open(name)).thumbnail("a");return picture&&new TextDecoder().decode(picture.bytes);},
 seen:()=>seen,
 retired:()=>retirements,
 outdated:async(name:string)=>(await open(name)).outdated(),
 newer:(name:string)=>new Promise<void>((resolve,reject)=>{const request=indexedDB.open(name,99);request.onsuccess=()=>{request.result.close();resolve();};request.onerror=()=>reject(request.error);}),
 refusal:async(name:string)=>{try{await createBrowserStoreV1(await openIndexedRecordStoreV1(indexedDB,name));return null;}catch(error){return (error as {reason?:string}).reason??String(error);}},
}});
