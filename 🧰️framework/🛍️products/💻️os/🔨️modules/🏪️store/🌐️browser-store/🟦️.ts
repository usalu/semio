import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import { beyondStorageV1 } from "./🧱️readable/🟦️.ts";

export const BROWSER_STORE_POLICY_V1=schema.definitions.Policy.const;
export type BrowserStoreLanguageV1="en"|"de";
export type BrowserStoreNoticeV1=keyof typeof schema.definitions.Messages.const;
export const browserStoreTextV1=(language:BrowserStoreLanguageV1,notice:BrowserStoreNoticeV1):string=>schema.definitions.Messages.const[notice][language];

export type RecordSetV1="meta"|"heads"|"checkpoints"|"events"|"catalogue"|"thumbnails"|"references";
export type RecordKeyV1=readonly (string|number)[];
export type RecordTransactionV1=Readonly<{get(set:RecordSetV1,key:RecordKeyV1):Promise<unknown>;list(set:RecordSetV1,prefix:RecordKeyV1):Promise<readonly Readonly<{key:RecordKeyV1;value:unknown}>[]>;put(set:RecordSetV1,key:RecordKeyV1,value:unknown):void;delete(set:RecordSetV1,key:RecordKeyV1):void}>;
/** 🗄️ The one port to the browser's storage: a transaction commits every record it wrote or none. Its body may await only the transaction's own reads. */
export type RecordStoreV1=Readonly<{transaction<T>(mode:"read"|"write",body:(records:RecordTransactionV1)=>Promise<T>):Promise<T>;onOutdated(listener:()=>void):void;close():void}>;

export type BrowserStoreRefusalV1="follower"|"conflict"|"quota"|"unavailable"|"newer"|"outdated"|"failed";
export class BrowserStoreErrorV1 extends Error{
 readonly reason:BrowserStoreRefusalV1;
 constructor(reason:BrowserStoreRefusalV1,options?:ErrorOptions){super(`browser store: ${reason}`,options);this.reason=reason;this.name="BrowserStoreErrorV1";}
}

/** 🩺️ Names why the browser refused: full, closed to this page, or written by a newer version. */
export function browserStoreRefusalV1(error:unknown):BrowserStoreRefusalV1{
 if(error instanceof BrowserStoreErrorV1)return error.reason;
 const name=(error as {name?:string}|null)?.name;
 if(name==="QuotaExceededError")return "quota";
 if(name==="VersionError")return "newer";
 if(name==="SecurityError"||name==="InvalidStateError"||name==="NotAllowedError")return "unavailable";
 return "failed";
}

export type BrowserHeadV1=Readonly<{revision:number;sha256:string;bytes:number;savedAt:number}>;
export type BrowserSavedHeadV1=BrowserHeadV1&Readonly<{id:string;generation:number}>;
export type BrowserDocumentV1=Readonly<{bytes:Uint8Array;revision:number;savedAt:number;recovered:boolean}>;
export type BrowserEventV1=Readonly<{kind:"created"|"renamed"|"deleted"|"restored"|"purged";id:string;at:number;name?:string;schema?:string;origin?:string}>;
export type BrowserEntryV1=Readonly<{id:string;name:string;schema:string;createdAt:number;changedAt:number;deleted:boolean;origin?:string}>;
export type BrowserWriteV1=Readonly<{ok:true;revision:number}|{ok:false;reason:BrowserStoreRefusalV1}>;

const digest=async(bytes:Uint8Array):Promise<string>=>[...new Uint8Array(await crypto.subtle.digest("SHA-256",bytes as Uint8Array<ArrayBuffer>))].map(byte=>byte.toString(16).padStart(2,"0")).join("");
const admitted=(value:string,maximum:number):string=>{if(!value||value.length>maximum)throw new TypeError("browser store: id or name out of bounds");return value;};
const identity=(id:string):string=>admitted(id,schema.definitions.Id.maxLength);
const label=(name:string):string=>{const trimmed=name.trim();if(trimmed.length>schema.definitions.Name.maxLength)throw new TypeError("browser store: name out of bounds");return trimmed;};

/** 📚️ The read model of the library: what the event log says about each document. */
export function projectBrowserLibraryV1(entry:BrowserEntryV1|undefined,event:BrowserEventV1):BrowserEntryV1|undefined{
 if(event.kind==="created")return entry??{id:event.id,name:event.name!,schema:event.schema??"",createdAt:event.at,changedAt:event.at,deleted:false,...(event.origin?{origin:event.origin}:{})};
 if(entry===undefined||event.kind==="purged")return undefined;
 if(event.kind==="renamed"){const {origin:_example,...named}=entry;return {...named,name:event.name!,changedAt:event.at};}
 return {...entry,deleted:event.kind==="deleted",changedAt:event.at};
}

export type BrowserStoreV1=Readonly<{
 read(id:string):Promise<BrowserDocumentV1|null>;
 previous(id:string):Promise<Uint8Array|null>;
 prove(id:string,bytes:Uint8Array):Promise<boolean>;
 proven(id:string):Promise<Readonly<{revision:number;savedAt:number;bytes:Uint8Array}>|null>;
 write(id:string,bytes:Uint8Array,expected:number|null,about?:Readonly<{schema?:string;references?:readonly string[];epoch?:number}>):Promise<BrowserWriteV1>;
 claim(id:string):Promise<number>;
 references(id:string):Promise<readonly string[]>;
 create(id:string,name:string,schema?:string,origin?:string):Promise<void>;
 rename(id:string,name:string):Promise<void>;
 remove(id:string):Promise<void>;
 restore(id:string):Promise<void>;
 purge(id:string):Promise<void>;
 duplicate(id:string,copy:string,name:string):Promise<void>;
 list(options?:Readonly<{deleted?:boolean}>):Promise<readonly BrowserEntryV1[]>;
 history():Promise<readonly BrowserEventV1[]>;
 savedSnapshot(id:string,options?:Readonly<{unpictured:boolean}>):Promise<Readonly<{head:BrowserSavedHeadV1;bytes:Uint8Array}>|null>;
 unpicturedRevision(id:string):Promise<number|null>;
 setThumbnailForHead(id:string,head:BrowserSavedHeadV1,thumbnail:Uint8Array):Promise<boolean>;
 thumbnail(id:string):Promise<Uint8Array|null>;
 subscribe(listener:(change:Readonly<{id:string;revision:number|null}>)=>void,options?:Readonly<{local:boolean}>):()=>void;
 settle():Promise<void>;
 outdated():boolean;
 close():void;
}>;
export type BrowserStoreChannelV1=Readonly<{postMessage(message:unknown):void;addEventListener(type:"message",listener:(event:{data:unknown})=>void):void;close():void}>;

type Mark=Readonly<{revision:number;sha256:string;savedAt:number}>;
/** 🔖️ The additive record naming the newest checkpoint a program has opened; a store without one is as valid. */
const marked=async(transaction:RecordTransactionV1,id:string):Promise<Mark|undefined>=>await transaction.get("meta",["proven",id]) as Mark|undefined;
const headGeneration=async(transaction:RecordTransactionV1,id:string):Promise<number>=>(await transaction.get("meta",["head-generation",id]) as number|undefined)??0;
const thumbnailGeneration=schema.definitions.ThumbnailGenerationKey.const;
const thumbnailIsCurrent=async(transaction:RecordTransactionV1,id:string,generation:number):Promise<boolean>=>await transaction.get("meta",[thumbnailGeneration,id])===generation;

/** 🏪️ Documents as whole checkpoints of the folder journal format, appended and then pointed at in one transaction. A write names the revision it read, so two writers can never fork a history.
 * @see ./🧬️schema/🔣️.json */
export async function createBrowserStoreV1(records:RecordStoreV1,options:Readonly<{now?:()=>number;channel?:BrowserStoreChannelV1}>={}):Promise<BrowserStoreV1>{
 type Listener=Parameters<BrowserStoreV1["subscribe"]>[0];
 const now=options.now??Date.now,listeners=new Set<Listener>(),localListeners=new Set<Listener>(),pending=new Set<Promise<unknown>>();
 let outdated=false;
 records.onOutdated(()=>{outdated=true;});
 options.channel?.addEventListener("message",event=>{const change=event.data as {id?:unknown;revision?:unknown};if(typeof change?.id==="string"&&(change.revision===null||typeof change.revision==="number"))for(const listener of listeners)listener({id:change.id,revision:change.revision});});
 const track=<T>(task:Promise<T>):Promise<T>=>{pending.add(task);void task.then(()=>pending.delete(task),()=>pending.delete(task));return task;};
 const mutate=<T>(body:(transaction:RecordTransactionV1)=>Promise<T>):Promise<T>=>track((async()=>{
  if(outdated)throw new BrowserStoreErrorV1("outdated");
  try{return await records.transaction("write",body);}catch(error){throw new BrowserStoreErrorV1(browserStoreRefusalV1(error),{cause:error});}
 })());
 const query=async<T>(body:(transaction:RecordTransactionV1)=>Promise<T>):Promise<T>=>{try{return await records.transaction("read",body);}catch(error){throw new BrowserStoreErrorV1(browserStoreRefusalV1(error),{cause:error});}};
 const announce=(id:string,revision:number|null):void=>{
  options.channel?.postMessage({id,revision});
  if(localListeners.size)queueMicrotask(()=>{for(const listener of localListeners)listener({id,revision});});
 };
 const append=async(transaction:RecordTransactionV1,event:BrowserEventV1):Promise<void>=>{
  const sequence=((await transaction.get("meta",["sequence"]) as number|undefined)??0)+1,entry=projectBrowserLibraryV1(await transaction.get("catalogue",[event.id]) as BrowserEntryV1|undefined,event);
  transaction.put("meta",["sequence"],sequence);transaction.put("events",[sequence],event);
  if(entry===undefined)transaction.delete("catalogue",[event.id]);else transaction.put("catalogue",[event.id],entry);
 };
 const command=async(id:string,kind:BrowserEventV1["kind"],name?:string,schema?:string,origin?:string):Promise<void>=>{
  await mutate(async transaction=>{
   const known=await transaction.get("catalogue",[identity(id)]) as BrowserEntryV1|undefined;
   if((kind==="created")===(known!==undefined))throw new TypeError(`browser store: ${kind} refused for ${id}`);
   await append(transaction,{kind,id,at:now(),...name===undefined?{}:{name:label(name)},...schema===undefined?{}:{schema},...origin===undefined?{}:{origin}});
   if(kind!=="purged")return;
   for(const row of await transaction.list("checkpoints",[id]))transaction.delete("checkpoints",row.key);
   transaction.delete("meta",["proven",id]);transaction.delete("meta",["damaged",id]);
   transaction.delete("meta",[thumbnailGeneration,id]);
   const generation=(await transaction.get("meta",["head-generation",id]) as number|undefined)??0;
   transaction.put("meta",["head-generation",id],generation+1);
   transaction.delete("heads",[id]);transaction.delete("thumbnails",[id]);transaction.delete("references",[id]);
  });
  announce(id,null);
 };
 await mutate(async transaction=>{
  const format=await transaction.get("meta",["format"]) as number|undefined;
  if(format===undefined)transaction.put("meta",["format"],BROWSER_STORE_POLICY_V1.format);
  else if(format!==BROWSER_STORE_POLICY_V1.format)throw new BrowserStoreErrorV1("newer");
 });
 /** 🧹️ Frees a full storage: every checkpoint that is neither the newest of its document nor the one a program has opened. */
 const thin=():Promise<number>=>mutate(async transaction=>{
  let freed=0;
  for(const row of await transaction.list("heads",[])){
   const id=row.key[0] as string,head=row.value as BrowserHeadV1,mark=await marked(transaction,id);
   for(const checkpoint of await transaction.list("checkpoints",[id])){
    const revision=checkpoint.key[1] as number;
    if(revision<head.revision&&revision!==mark?.revision){transaction.delete("checkpoints",checkpoint.key);freed++;}
   }
  }
  return freed;
 });
 return Object.freeze({
  async prove(id,bytes){
   const sha256=await digest(bytes.slice());
   return mutate(async transaction=>{
    const head=await transaction.get("heads",[identity(id)]) as BrowserHeadV1|undefined;
    if(head===undefined)return false;
    const rows=await transaction.list("checkpoints",[id]),found=rows.map(row=>({revision:row.key[1] as number,held:row.value as Readonly<{sha256:string;savedAt:number}>})).filter(row=>row.revision<=head.revision&&row.held.sha256===sha256).sort((a,b)=>b.revision-a.revision)[0];
    if(found===undefined)return false;
    const before=await marked(transaction,id);
    if(before!==undefined&&before.revision>=found.revision)return true;
    transaction.put("meta",["proven",id],{revision:found.revision,sha256,savedAt:found.held.savedAt} satisfies Mark);
    if(before!==undefined&&before.revision<=head.revision-BROWSER_STORE_POLICY_V1.kept)transaction.delete("checkpoints",[id,before.revision]);
    return true;
   });
  },
  async proven(id){
   const found=await query(async transaction=>{const mark=await marked(transaction,identity(id));return mark&&{mark,held:await transaction.get("checkpoints",[id,mark.revision]) as Readonly<{sha256:string;bytes:Uint8Array}>|undefined};});
   if(found?.held===undefined||found.held.sha256!==found.mark.sha256||await digest(found.held.bytes)!==found.mark.sha256)return null;
   return {revision:found.mark.revision,savedAt:found.mark.savedAt,bytes:found.held.bytes};
  },
  async previous(id){
   const found=await query(async transaction=>({head:await transaction.get("heads",[identity(id)]) as BrowserHeadV1|undefined,rows:await transaction.list("checkpoints",[id])}));
   for(const row of [...found.rows].sort((a,b)=>(b.key[1] as number)-(a.key[1] as number))){
    const held=row.value as Readonly<{sha256:string;bytes:Uint8Array}>;
    if((row.key[1] as number)<(found.head?.revision??0)&&await digest(held.bytes)===held.sha256)return held.bytes;
   }
   return null;
  },
  async read(id){
   const exact=await query(async transaction=>{
    const head=await transaction.get("heads",[identity(id)]) as BrowserHeadV1|undefined;
    if(head===undefined)return null;
    const checkpoint=await transaction.get("checkpoints",[id,head.revision]) as Readonly<{sha256:string;savedAt:number;bytes:Uint8Array}>|undefined;
    return {head,checkpoint};
   });
   if(exact===null)return null;
   const {head,checkpoint}=exact;
   if(checkpoint!==undefined&&await digest(checkpoint.bytes)===checkpoint.sha256)
    return {bytes:checkpoint.bytes,revision:head.revision,savedAt:checkpoint.savedAt,recovered:false};
   const found=await query(async transaction=>({head:await transaction.get("heads",[identity(id)]) as BrowserHeadV1|undefined,rows:await transaction.list("checkpoints",[id])}));
   if(found.head===undefined)return null;
   for(const row of [...found.rows].sort((a,b)=>(b.key[1] as number)-(a.key[1] as number))){
    const held=row.value as Readonly<{sha256:string;savedAt:number;bytes:Uint8Array}>,revision=row.key[1] as number;
    if(revision>found.head.revision||await digest(held.bytes)!==held.sha256)continue;
    if(revision!==found.head.revision){const damaged=found.head.revision;await mutate(async transaction=>{transaction.put("meta",["damaged",id],damaged);}).catch(()=>{});}
    return {bytes:held.bytes,revision:found.head.revision,savedAt:held.savedAt,recovered:revision!==found.head.revision};
   }
   throw new BrowserStoreErrorV1("failed");
  },
  write:(id,bytes,expected,about={})=>track((async():Promise<BrowserWriteV1>=>{
   if(bytes.byteLength>BROWSER_STORE_POLICY_V1.maximumBytes)return {ok:false,reason:"quota"};
   if(beyondStorageV1(bytes))return {ok:false,reason:"failed"};
   const held=bytes.slice(),sha256=await digest(held);
   for(let freed=false;;)try{
    const revision=await mutate(async transaction=>{
     const head=await transaction.get("heads",[identity(id)]) as BrowserHeadV1|undefined;
     if(about.epoch!==undefined&&await transaction.get("meta",["epoch",id])!==about.epoch)throw new BrowserStoreErrorV1("follower");
     if((head?.revision??null)!==expected)throw new BrowserStoreErrorV1("conflict");
     if(about.references?.length)transaction.put("references",[id],[...new Set([...await transaction.get("references",[id]) as string[]|undefined??[],...about.references])].sort());
     if(head?.sha256===sha256)return head.revision;
     const next=(head?.revision??0)+1,savedAt=now();
     transaction.put("checkpoints",[id,next],{sha256,savedAt,bytes:held});
     transaction.put("heads",[id],{revision:next,sha256,bytes:held.byteLength,savedAt} satisfies BrowserHeadV1);
     const generation=(await transaction.get("meta",["head-generation",id]) as number|undefined)??0;
     transaction.put("meta",["head-generation",id],generation+1);
     const entry=await transaction.get("catalogue",[id]) as BrowserEntryV1|undefined;
     if(entry===undefined)await append(transaction,{kind:"created",id,at:savedAt,name:"",schema:about.schema??""});
     else transaction.put("catalogue",[id],{...entry,changedAt:savedAt});
     if(next>BROWSER_STORE_POLICY_V1.kept&&(await marked(transaction,id))?.revision!==next-BROWSER_STORE_POLICY_V1.kept&&await transaction.get("meta",["damaged",id])!==next-BROWSER_STORE_POLICY_V1.kept)transaction.delete("checkpoints",[id,next-BROWSER_STORE_POLICY_V1.kept]);
     return next;
    });
    announce(id,revision);
    return {ok:true,revision};
   }catch(error){const reason=browserStoreRefusalV1(error);
    if(reason!=="quota"||freed||await thin().catch(()=>0)===0)return {ok:false,reason};
    freed=true;
   }
  })()),
  references:async id=>(await query(transaction=>transaction.get("references",[identity(id)])) as string[]|undefined)??[],
  claim:id=>mutate(async transaction=>{
   const epoch=Math.max((await transaction.get("meta",["epoch",identity(id)]) as number|undefined)??0,(await transaction.get("meta",["epoch-sequence"]) as number|undefined)??0)+1;
   transaction.put("meta",["epoch-sequence"],epoch);transaction.put("meta",["epoch",id],epoch);return epoch;
  }),
  create:(id,name,schema="",origin)=>command(id,"created",name,schema,origin),
  rename:(id,name)=>command(id,"renamed",name),
  remove:id=>command(id,"deleted"),
  restore:id=>command(id,"restored"),
  purge:id=>command(id,"purged"),
  async duplicate(id,copy,name){
   await mutate(async transaction=>{
    if(await transaction.get("catalogue",[identity(copy)])!==undefined)throw new TypeError(`browser store: ${copy} exists`);
    const head=await transaction.get("heads",[identity(id)]) as BrowserHeadV1|undefined,thumbnail=await transaction.get("thumbnails",[id]);
    const checkpoint=head===undefined?undefined:await transaction.get("checkpoints",[id,head.revision]);
    await append(transaction,{kind:"created",id:copy,at:now(),name:label(name),schema:(await transaction.get("catalogue",[id]) as BrowserEntryV1|undefined)?.schema??""});
    const references=await transaction.get("references",[id]);
    if(references!==undefined)transaction.put("references",[copy],references);
    if(head!==undefined&&checkpoint!==undefined){
     const generation=await headGeneration(transaction,copy)+1;
     transaction.put("checkpoints",[copy,1],checkpoint);
     transaction.put("heads",[copy],{...head,revision:1});
     transaction.put("meta",["head-generation",copy],generation);
     if(thumbnail!==undefined&&await thumbnailIsCurrent(transaction,id,await headGeneration(transaction,id)))transaction.put("meta",[thumbnailGeneration,copy],generation);
    }
    if(thumbnail!==undefined)transaction.put("thumbnails",[copy],thumbnail);
   });
   announce(copy,null);
  },
  list:async(filter={})=>(await query(transaction=>transaction.list("catalogue",[]))).map(row=>row.value as BrowserEntryV1).filter(entry=>entry.deleted===(filter.deleted??false)).sort((a,b)=>b.changedAt-a.changedAt||a.name.localeCompare(b.name)),
  history:async()=>(await query(transaction=>transaction.list("events",[]))).map(row=>row.value as BrowserEventV1),
  unpicturedRevision:id=>query(async transaction=>{
   const head=await transaction.get("heads",[identity(id)]) as BrowserHeadV1|undefined;
   if(head===undefined||await thumbnailIsCurrent(transaction,id,await headGeneration(transaction,id)))return null;
   return head.revision;
  }),
  async savedSnapshot(id,options){
   const found=await query(async transaction=>{
    const head=await transaction.get("heads",[identity(id)]) as BrowserHeadV1|undefined;
    if(head===undefined)return null;
    const generation=await headGeneration(transaction,id);
    if(options?.unpictured&&await thumbnailIsCurrent(transaction,id,generation))return null;
    const checkpoint=await transaction.get("checkpoints",[id,head.revision]) as Readonly<{sha256:string;bytes:Uint8Array}>|undefined;
    return {head,generation,checkpoint};
   });
   if(found===null||found.checkpoint===undefined||found.head.sha256!==found.checkpoint.sha256||found.head.bytes!==found.checkpoint.bytes.byteLength||await digest(found.checkpoint.bytes)!==found.head.sha256)return null;
   return {head:{...found.head,id,generation:found.generation},bytes:found.checkpoint.bytes};
  },
  async setThumbnailForHead(id,expected,thumbnail){
   const held=thumbnail.slice(),stored=await mutate(async transaction=>{
    const head=await transaction.get("heads",[identity(id)]) as BrowserHeadV1|undefined;
    const generation=await headGeneration(transaction,id);
    if(head===undefined||expected.id!==id||generation!==expected.generation||head.revision!==expected.revision||head.sha256!==expected.sha256||head.bytes!==expected.bytes||head.savedAt!==expected.savedAt)return false;
    if(await thumbnailIsCurrent(transaction,id,generation))return false;
    transaction.put("thumbnails",[id],held);
    transaction.put("meta",[thumbnailGeneration,id],generation);
    return true;
   });
   if(stored)announce(id,null);return stored;
  },
  thumbnail:async id=>(await query(transaction=>transaction.get("thumbnails",[identity(id)])) as Uint8Array|undefined)??null,
  subscribe(listener,options){
   listeners.add(listener);
   if(options?.local)localListeners.add(listener);
   return ()=>{listeners.delete(listener);localListeners.delete(listener);};
  },
  async settle(){while(pending.size)await Promise.allSettled([...pending]);},
  outdated:()=>outdated,
  close(){listeners.clear();localListeners.clear();options.channel?.close();records.close();},
 } satisfies BrowserStoreV1);
}

/** 🧪️ The port in memory: the same all-or-nothing commit, with a hook that fails a commit the way a browser does. */
export function memoryRecordStoreV1(options:Readonly<{data?:Map<string,unknown>;beforeCommit?:()=>void}>={}):RecordStoreV1&Readonly<{data:Map<string,unknown>;outdate():void}>{
 const data=options.data??new Map<string,unknown>(),outdated=new Set<()=>void>();
 let queue:Promise<unknown>=Promise.resolve();
 const name=(set:RecordSetV1,key:RecordKeyV1):string=>JSON.stringify([set,...key]);
 return Object.freeze({
  data,
  transaction<T>(mode:"read"|"write",body:(records:RecordTransactionV1)=>Promise<T>):Promise<T>{
   const run=queue.then(async()=>{
    const written=new Map<string,{value:unknown}|null>();
    const value=(key:string):unknown=>{const own=written.get(key);return own===undefined?structuredClone(data.get(key)):own===null?undefined:structuredClone(own.value);};
    const result=await body({
     get:async(set,key)=>value(name(set,key)),
     list:async(set,prefix)=>[...new Set([...data.keys(),...written.keys()])].map(key=>({stored:key,parts:JSON.parse(key) as (string|number)[]})).filter(row=>row.parts[0]===set&&prefix.every((part,index)=>row.parts[index+1]===part)&&value(row.stored)!==undefined).sort((a,b)=>a.parts.length===2&&typeof a.parts[1]==="number"?(a.parts[1] as number)-(b.parts[1] as number):a.stored<b.stored?-1:1).map(row=>({key:row.parts.slice(1),value:value(row.stored)})),
     put:(set,key,held)=>{if(mode!=="write")throw Error("read transaction");written.set(name(set,key),{value:structuredClone(held)});},
     delete:(set,key)=>{if(mode!=="write")throw Error("read transaction");written.set(name(set,key),null);},
    });
    if(written.size){options.beforeCommit?.();for(const [key,held] of written)if(held===null)data.delete(key);else data.set(key,held.value);}
    return result;
   });
   queue=run.catch(()=>undefined);
   return run;
  },
  onOutdated:(listener:()=>void)=>{outdated.add(listener);},
  outdate:()=>{for(const listener of outdated)listener();},
  close:()=>{},
 });
}

export type BrowserLocksV1=Pick<LockManager,"request"|"query">;

export type BrowserPersistenceV1="persisted"|"evictable"|"unsupported";
/** 🔒️ Asks the browser not to evict the drawings when space runs low. */
export async function requestBrowserPersistenceV1(storage:Partial<Pick<StorageManager,"persist"|"persisted">>|undefined):Promise<BrowserPersistenceV1>{
 if(!storage?.persist||!storage.persisted)return "unsupported";
 try{return await storage.persisted()||await storage.persist()?"persisted":"evictable";}catch{return "unsupported";}
}

/** 🔒️ Asks the browser to keep the drawings once the first save is committed, not before. */
export function persistOnFirstSaveV1(store:Pick<BrowserStoreV1,"subscribe">,storage:Partial<Pick<StorageManager,"persist"|"persisted">>|undefined,report:(state:BrowserPersistenceV1)=>void):()=>void{
 const stop=store.subscribe(change=>{if(change.revision===null)return;stop();void requestBrowserPersistenceV1(storage).then(report);});
 return stop;
}

/** ⏳️ Holds a site update until everything pending is committed. */
export function holdUpdateUntil(target:Pick<EventTarget,"addEventListener"|"removeEventListener">,settle:()=>Promise<unknown>):()=>void{
 const listener=(event:Event):void=>{(event as CustomEvent<{waitUntil(promise:Promise<unknown>):void}>).detail.waitUntil(settle());};
 target.addEventListener("semio:before-update",listener);
 return ()=>target.removeEventListener("semio:before-update",listener);
}
