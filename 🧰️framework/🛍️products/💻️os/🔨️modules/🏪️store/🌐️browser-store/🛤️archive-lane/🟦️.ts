import {browserStoreRefusalV1,createBrowserStoreV1,BROWSER_STORE_POLICY_V1,type BrowserStoreChannelV1,type BrowserStoreNoticeV1,type BrowserStoreV1,type BrowserCustodyAuthorityV1} from "../🟦️.ts";
import {browserCustodyHolderV1,withBrowserCustodyV1} from "../🔒️custody/🟦️.ts";
import {withActiveBrowserCustodyV1} from "../🔒️custody/🧱️active/🟦️.ts";
import {openIndexedRecordStoreV1} from "../🗄️indexed-db/🟦️.ts";

export type ArchiveResponseV1=Readonly<{ok:boolean;status:number;statusText:string;headers:Readonly<{get(name:string):string|null}>;json():Promise<unknown>;text():Promise<string>;arrayBuffer():Promise<ArrayBuffer>}>;
export const ARCHIVE_REFUSAL_HEADER_V1="x-semio-refusal";
const STATUS:Readonly<Partial<Record<BrowserStoreNoticeV1,number>>>={conflict:409,follower:423,quota:507,unavailable:503,newer:503,outdated:503,failed:500};

const respond=(status:number,body:Uint8Array=new Uint8Array(),headers:Readonly<Record<string,string>>={}):ArchiveResponseV1=>({ok:status>=200&&status<300,status,statusText:headers[ARCHIVE_REFUSAL_HEADER_V1]??"",headers:{get:name=>headers[name.toLowerCase()]??null},json:async()=>JSON.parse(new TextDecoder().decode(body)),text:async()=>new TextDecoder().decode(body),arrayBuffer:async()=>body.slice().buffer});

/** 🛤️ The browser store behind the four things the folder lane asks of its transport: read the archive, write it whole, hear of another writer, and learn when a write is confirmed. A write carries the epoch its tab claimed; a tab without one, or whose claim another tab replaced, writes nothing. */
export type BrowserArchiveLaneV1=Readonly<{
 request(documentId:string,init?:Readonly<{method?:"GET"|"PUT";body?:ArrayBuffer|Uint8Array;schema?:string;references?:readonly string[];epoch?:number;custody?:BrowserCustodyAuthorityV1}>):Promise<ArchiveResponseV1>;
 withWriterCustody<T>(documentId:string,epoch:number,run:(scope:Readonly<{custody:BrowserCustodyAuthorityV1;holder:string}>)=>Promise<T>):Promise<T>;
 withCustody<T>(documentId:string,run:(scope:Readonly<{custody:BrowserCustodyAuthorityV1;holder:string}>)=>Promise<T>):Promise<T>;
 watch(documentId:string,changed:()=>void,signal:AbortSignal):void;
 release(documentId:string):void;
 announce(documentId:string,references:readonly string[]):void;
}>;

export function createBrowserArchiveLaneV1(open:()=>Promise<BrowserStoreV1>,channel?:Pick<BrowserStoreChannelV1,"postMessage">,locks:Pick<LockManager,"request">|undefined=typeof navigator==="undefined"?undefined:navigator.locks):BrowserArchiveLaneV1{
 let opened:Promise<BrowserStoreV1>|undefined;
 const revisions=new Map<string,number>();
 const watchers=new Map<string,Set<object>>();
 const store=():Promise<BrowserStoreV1>=>opened??=open().catch(error=>{opened=undefined;throw error;});
 const refused=(reason:BrowserStoreNoticeV1):ArchiveResponseV1=>respond(STATUS[reason]??500,undefined,{[ARCHIVE_REFUSAL_HEADER_V1]:reason});
 const release=(id:string):void=>{revisions.delete(id);};
 return Object.freeze({
  async request(id,init={}){
   try{
    const records=await store();
    if(init.method!=="PUT"){
     const found=await records.read(id);
     if(found===null){revisions.delete(id);return respond(204);}
     revisions.set(id,found.revision);
     return respond(200,found.bytes,found.recovered?{[ARCHIVE_REFUSAL_HEADER_V1]:"recovered"}:{});
    }
    if(init.epoch===undefined||init.custody===undefined)return refused("follower");
    const archive=init.body;
    if(archive===undefined||archive.byteLength===0)return refused("failed");
    const body=archive instanceof Uint8Array?archive:new Uint8Array(archive);
    const written=await records.write(id,body,revisions.get(id)??null,{epoch:init.epoch,custody:init.custody,...init.schema===undefined?{}:{schema:init.schema},...init.references===undefined?{}:{references:init.references}});
    if(!written.ok)return refused(written.reason);
    revisions.set(id,written.revision);
    return respond(200);
   }catch(error){return refused(browserStoreRefusalV1(error));}
  },
  async withWriterCustody(id,epoch,run){const records=await store();return withBrowserCustodyV1(locks,id,async permit=>{const current=await records.authorizeWriterCustody(id,epoch,permit);return run({custody:{generation:current.generation,permit},holder:browserCustodyHolderV1(id,current.generation)});});},
  async withCustody(id,run){return withActiveBrowserCustodyV1(await store(),locks,id,run);},
  watch(id,changed,signal){
   if(signal.aborted)return;
   const token={}, owners=watchers.get(id)??new Set<object>();
   owners.add(token);watchers.set(id,owners);
   let live=true,stop:(()=>void)|undefined;
   const detach=()=>{
    if(!live)return;
    live=false;
    try{stop?.()}finally{
     owners.delete(token);
     if(owners.size===0&&watchers.get(id)===owners){watchers.delete(id);release(id);}
    }
   };
   signal.addEventListener("abort",detach,{once:true});
   void store().then(records=>{
    if(!live||signal.aborted)return;
    const unsubscribe=records.subscribe(change=>{if(live&&change.id===id&&change.revision!==null&&change.revision!==revisions.get(id))changed();});
    if(!live||signal.aborted){unsubscribe();return}
    stop=unsubscribe;
   },()=>undefined);
  },
  release,
  announce:(id,references)=>channel?.postMessage({document:id,references}),
 } satisfies BrowserArchiveLaneV1);
}

let shared:BrowserArchiveLaneV1|undefined;
const channelOfBrowser=():BroadcastChannel|undefined=>typeof BroadcastChannel==="undefined"?undefined:new BroadcastChannel(BROWSER_STORE_POLICY_V1.name);
/** 🌐️ The one lane of this page or worker over IndexedDB, Web Locks and BroadcastChannel. */
export const browserArchiveLaneV1=():BrowserArchiveLaneV1=>shared??=createBrowserArchiveLaneV1(async()=>createBrowserStoreV1(await openIndexedRecordStoreV1(),channelOfBrowser()===undefined?{}:{channel:channelOfBrowser()!}),channelOfBrowser());
