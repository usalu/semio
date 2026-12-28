import {createBrowserStoreV1,type BrowserStoreV1} from "../../🟦️.ts";
import {createBrowserTabV1,type BrowserTabV1} from "../../🤝️handover/🟦️.ts";
import {openIndexedRecordStoreV1} from "../../🗄️indexed-db/🟦️.ts";
import {openBrowserFileV1,saveBrowserFileV1} from "../../📄️files/🟦️.ts";
import {keepBrowserImagesV1} from "../../🫧️images/🟦️.ts";
import {browserBlobStore} from "../../../👷️worker/🧱️blob-cache/🗄️store/🟦️.ts";
import {EncodeJob} from "../../../../../../../🔨️modules/🔲️pixels/🧱️tiles/🟦️.ts";
import {imageReferenceLines} from "../../../../../../../🔨️modules/📡️replication/🎮️mutation/🖼️image-reference/🟦️.ts";
import {runBrowserStoreScenarioV1,type ScenarioStep} from "../🎬️scenario/🟦️.ts";

let store:BrowserStoreV1|undefined;
let captured:Awaited<ReturnType<BrowserStoreV1["savedSnapshot"]>>=null;
const seen:unknown[]=[];
const open=async(name:string):Promise<BrowserStoreV1>=>{
 if(store)return store;
 store=await createBrowserStoreV1(await openIndexedRecordStoreV1(indexedDB,name),{channel:new BroadcastChannel(name)});
 store.subscribe(change=>seen.push(change));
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
 const written=await store!.write("a",new TextEncoder().encode(shownText),revision,{epoch:tabOfPage!.epoch("a")??-1});
 if(written.ok)revision=written.revision;
 return written;
};
const image=()=>{const blobs=new Map<string,Uint8Array>(),job=new EncodeJob(1,1);job.step(Uint8Array.of(9,8,7,255),blobs,Number.MAX_SAFE_INTEGER);return {blobs,lines:imageReferenceLines([job.result!])};};
const kind={description:"Document",mime:"application/octet-stream",extension:".semio-document"} as const;

Object.assign(window,{harness:{
 writeRandom:async(name:string,length:number,expected:number)=>{const bytes=new Uint8Array(length);for(let at=0;at<length;at+=65536)crypto.getRandomValues(bytes.subarray(at,at+65536));return (await open(name)).write("a",bytes,expected);},
 claim:async(name:string)=>{const claimed=await (await join_(name)).claim("a");revision=(await store!.read("a"))?.revision??null;return claimed.role;},
 takeOver:async(name:string)=>{const got=await (await join_(name)).takeOver("a");const stored=await store!.read("a");revision=stored?.revision??null;shownText=stored?new TextDecoder().decode(stored.bytes):"";return got.role;},
 edit:async(text:string)=>{shownText=text;return save();},
 editLate:(text:string)=>{late=text;},
 refuseStorage:(text:string)=>{storable=false;shownText=text;},
 shown:()=>shownText,
 stall:(milliseconds:number)=>{setTimeout(()=>{const end=Date.now()+milliseconds;while(Date.now()<end);},0);},
 told:()=>told,
 keepImage:async()=>{const {blobs,lines}=image(),store=browserBlobStore({factory:indexedDB});await store.cache([...blobs].map(([hash,bytes])=>({hash,mediaType:"application/octet-stream",bytes})));return keepBrowserImagesV1(store,"doc",lines);},
 image:async(hashes:string[])=>{const store=browserBlobStore({factory:indexedDB});return Promise.all(hashes.map(async hash=>(await store.get(hash))?.pinned??null));},
 download:(name:string,text:string)=>{Object.assign(window,{showSaveFilePicker:undefined});return saveBrowserFileV1(window,name,new TextEncoder().encode(text),kind);},
 upload:async()=>{Object.assign(window,{showOpenFilePicker:undefined});const found=await openBrowserFileV1(window,[kind]);return found&&{name:found.name,text:new TextDecoder().decode(found.bytes)};},
 scenario:async(name:string,steps:ScenarioStep[])=>runBrowserStoreScenarioV1(await openIndexedRecordStoreV1(indexedDB,name),steps),
 write:async(name:string,text:string,expected:number|null)=>(await open(name)).write("a",new TextEncoder().encode(text),expected),
 writeWithoutWaiting:async(name:string,text:string,expected:number|null)=>{void (await open(name)).write("a",new TextEncoder().encode(text),expected);},
 read:async(name:string)=>{const found=await (await open(name)).read("a");return found&&{text:new TextDecoder().decode(found.bytes),revision:found.revision};},
 capture:async(name:string)=>{captured=await (await open(name)).savedSnapshot("a");return captured?.head.revision??null;},
 thumbnail:async(name:string,text:string)=>captured!==null&&(await open(name)).setThumbnailForHead("a",captured.head,new TextEncoder().encode(text)),
 readThumbnail:async(name:string)=>{const picture=await (await open(name)).thumbnail("a");return picture&&new TextDecoder().decode(picture);},
 seen:()=>seen,
 outdated:async(name:string)=>(await open(name)).outdated(),
 newer:(name:string)=>new Promise<void>((resolve,reject)=>{const request=indexedDB.open(name,99);request.onsuccess=()=>{request.result.close();resolve();};request.onerror=()=>reject(request.error);}),
 refusal:async(name:string)=>{try{await createBrowserStoreV1(await openIndexedRecordStoreV1(indexedDB,name));return null;}catch(error){return (error as {reason?:string}).reason??String(error);}},
}});
