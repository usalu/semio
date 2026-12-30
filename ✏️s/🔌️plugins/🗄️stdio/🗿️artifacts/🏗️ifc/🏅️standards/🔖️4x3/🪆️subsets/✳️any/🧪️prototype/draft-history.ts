/** 🗃️ Ticket-only append-only IFC draft revisions, separate from the existing single draft database. */
export type Draft = Readonly<{version:1;edition:"IFC4X3_ADD2"|"IFC4"|"IFC2X3";source:Blob;filename:string;commands:readonly unknown[]}>;
export type Metadata = Readonly<{documentId:string;revision:number;createdAtMs:number;filename:string;edition:Draft["edition"]}>;
export type DocumentCursor = Readonly<{createdAtMs:number;documentId:string}>;
export class DraftConflict extends Error { constructor(){super("IFC draft history head changed");this.name="DraftConflict";} }
export type Capture = (draft: Draft) => Draft;
export type DraftProgress = (completed: number, total: number) => void;
export type DraftStorageEncoding = Readonly<{
  encode(draft: Draft, signal?: AbortSignal, progress?: DraftProgress): Promise<unknown>;
  restore(value: unknown): Draft;
}>;
const databaseName="semio-ifc-prototype-draft-history",heads="heads",entries="entries",revisions="revisions";
const validId=(id:string)=>typeof id==="string"&&/^[A-Za-z0-9_-]{1,128}$/.test(id);
const validHead=(head:number|null)=>head===null||(Number.isSafeInteger(head)&&head>0);
function metadataOf(value:unknown,id:string,revision:number):Metadata{
 if(!validId(id)||!Number.isSafeInteger(revision)||revision<1||!value||typeof value!=="object"||Array.isArray(value))throw Error("Invalid stored draft metadata");
 const row=value as Record<string,unknown>;
 if(Object.keys(row).length!==5||row.documentId!==id||row.revision!==revision||typeof row.createdAtMs!=="number"||!Number.isSafeInteger(row.createdAtMs)||row.createdAtMs<0||typeof row.filename!=="string"||row.filename.length<1||row.filename.length>1024||(row.edition!=="IFC4X3_ADD2"&&row.edition!=="IFC4"&&row.edition!=="IFC2X3"))throw Error("Invalid stored draft metadata");
 return row as unknown as Metadata;
}
function open(signal?:AbortSignal):Promise<IDBDatabase>{
 return new Promise((resolve,reject)=>{
  if(signal?.aborted)return reject(signal.reason);let done=false;const request=indexedDB.open(databaseName,1);
  const finish=(error:unknown)=>{if(done)return;done=true;signal?.removeEventListener("abort",abort);reject(error);};
  const abort=()=>{try{request.transaction?.abort()}catch{}finish(signal?.reason??new DOMException("Cancelled","AbortError"));};
  signal?.addEventListener("abort",abort,{once:true});
  request.onupgradeneeded=()=>{if(done){request.transaction?.abort();return;}request.result.createObjectStore(heads).createIndex("byModified",["createdAtMs","documentId"],{unique:true});request.result.createObjectStore(entries);request.result.createObjectStore(revisions);};
  request.onerror=()=>finish(request.error);request.onblocked=()=>finish(Error("IFC draft history blocked"));
  request.onsuccess=()=>{const db=request.result;if(done||signal?.aborted){db.close();abort();return;}done=true;signal?.removeEventListener("abort",abort);db.onversionchange=()=>db.close();resolve(db);};
 });
}
function writeTransaction(db: IDBDatabase): IDBTransaction {
  const stores = [heads, entries, revisions];
  try { return db.transaction(stores, "readwrite", { durability: "strict" }); }
  catch (error) {
    if (!(error instanceof TypeError) && !(error instanceof DOMException && error.name === "NotSupportedError")) throw error;
    return db.transaction(stores, "readwrite");
  }
}

/** 🧾️ Adds a captured revision only when its persisted head still matches. */
export async function appendDraft(
  id: string, expected: number | null, input: Draft, capture: Capture, createdAtMs: number,
  signal?: AbortSignal, encoding?: DraftStorageEncoding, progress?: DraftProgress,
): Promise<Metadata> {
  if (!validId(id) || !validHead(expected) || !Number.isSafeInteger(createdAtMs) || createdAtMs < 0) {
    throw new Error("Invalid draft history request");
  }
  signal?.throwIfAborted();
  const draft = capture(input);
  try { return await appendCaptured(id, expected, draft, draft, createdAtMs, signal); }
  catch (error) {
    if (!encoding || signal?.aborted || !(error instanceof DOMException) ||
        !["UnknownError", "DataCloneError", "NotSupportedError"].includes(error.name)) throw error;
    const payload = await encoding.encode(draft, signal, progress);
    signal?.throwIfAborted();
    return appendCaptured(id, expected, draft, payload, createdAtMs, signal);
  }
}

async function appendCaptured(
  id: string, expected: number | null, draft: Draft, payload: unknown, createdAtMs: number, signal?: AbortSignal,
): Promise<Metadata> {
 const db=await open(signal);
 try{return await new Promise((resolve,reject)=>{
  if(signal?.aborted){reject(signal.reason);return;}const tx=writeTransaction(db);let failure:unknown,metadata:Metadata|undefined;
  const abort=()=>{failure=signal?.reason??new DOMException("Cancelled","AbortError");try{tx.abort()}catch{}};
  signal?.addEventListener("abort",abort,{once:true});const cleanup=()=>signal?.removeEventListener("abort",abort);
  tx.onabort=()=>{cleanup();reject(failure??tx.error??Error("Draft transaction aborted"));};tx.oncomplete=()=>{cleanup();if(!metadata)reject(Error("Missing draft revision"));else resolve(metadata);};
  const request=tx.objectStore(heads).get(id);request.onsuccess=()=>{try{
   const stored=request.result;const head=stored===undefined?null:metadataOf(stored,id,stored.revision).revision;if(head!==expected)throw new DraftConflict();
   const revision=(head??0)+1;if(!Number.isSafeInteger(revision))throw Error("Draft revision exhausted");
   metadata={documentId:id,revision,createdAtMs,filename:draft.filename,edition:draft.edition};
   const key = [id, revision];
   tx.objectStore(entries).add(payload, key);
   tx.objectStore(revisions).add(metadata, key);
   tx.objectStore(heads).put(metadata, id);
  }catch(error){failure=error;tx.abort();}};
  if(signal?.aborted)abort();
 });}finally{db.close();}
}
/** 📋️ Returns a bounded newest-first page ordered by revision, not wall-clock time. */
export async function listDrafts(id:string,limit:number,before:number|null=null,signal?:AbortSignal):Promise<Metadata[]>{
 if(!validId(id)||!Number.isInteger(limit)||limit<1||limit>100||!validHead(before))throw Error("Invalid draft history query");
 signal?.throwIfAborted();if(before===1)return [];
 const db=await open(signal);try{return await new Promise((resolve,reject)=>{
  if(signal?.aborted){reject(signal.reason);return;}const tx=db.transaction(revisions,"readonly"),rows:Metadata[]=[];let failure:unknown;
  const abort=()=>{failure=signal?.reason??new DOMException("Cancelled","AbortError");try{tx.abort()}catch{}};signal?.addEventListener("abort",abort,{once:true});
  tx.onabort=()=>{signal?.removeEventListener("abort",abort);reject(failure??tx.error);};tx.oncomplete=()=>{signal?.removeEventListener("abort",abort);resolve(rows);};
  const range=IDBKeyRange.bound([id,1],[id,before??Number.MAX_SAFE_INTEGER],false,before!==null);
  const cursor=tx.objectStore(revisions).openCursor(range,"prev");cursor.onsuccess=()=>{const row=cursor.result;if(!row)return;try{const key=row.key as [string,number];rows.push(metadataOf(row.value,id,key[1]));if(rows.length<limit)row.continue();}catch(error){failure=error;tx.abort();}};
  if(signal?.aborted)abort();
 });}finally{db.close();}
}
/** 📂️ Reads a chosen revision through the same envelope validator and capture boundary. */
export async function readDraft(id:string,revision:number,capture: Capture, signal?: AbortSignal, encoding?: DraftStorageEncoding): Promise<Draft | undefined>{
 if(!validId(id)||typeof revision!=="number"||!validHead(revision))throw Error("Invalid draft history revision");
 const db=await open(signal);try{return await new Promise((resolve,reject)=>{
  if(signal?.aborted){reject(signal.reason);return;}const tx=db.transaction(entries,"readonly");let value:unknown,failure:unknown;
  const abort=()=>{failure=signal?.reason??new DOMException("Cancelled","AbortError");try{tx.abort()}catch{}};signal?.addEventListener("abort",abort,{once:true});
  tx.onabort=()=>{signal?.removeEventListener("abort",abort);reject(failure??tx.error);};
  tx.oncomplete=()=>{signal?.removeEventListener("abort",abort);try{resolve(value === undefined ? undefined : encoding ? encoding.restore(value) : capture(value as Draft));}catch(error){reject(error);}};
  const request=tx.objectStore(entries).get([id,revision]);request.onsuccess=()=>{value=request.result;};if(signal?.aborted)abort();
 });}finally{db.close();}
}
/** 🧭️ Returns a bounded newest-first document page; ties sort by descending document ID. */
export async function listDocuments(limit:number,before:DocumentCursor|null=null,signal?:AbortSignal):Promise<{documents:Metadata[];next:DocumentCursor|null}>{
 if(!Number.isInteger(limit)||limit<1||limit>100||before!==null&&(!before||typeof before!=="object"||!validId(before.documentId)||!Number.isSafeInteger(before.createdAtMs)||before.createdAtMs<0))throw Error("Invalid draft document query");
 const db=await open(signal);try{return await new Promise((resolve,reject)=>{
  if(signal?.aborted){reject(signal.reason);return;}const tx=db.transaction(heads,"readonly"),documents:Metadata[]=[];let failure:unknown,more=false;
  const abort=()=>{failure=signal?.reason??new DOMException("Cancelled","AbortError");try{tx.abort()}catch{}};signal?.addEventListener("abort",abort,{once:true});
  tx.onabort=()=>{signal?.removeEventListener("abort",abort);reject(failure??tx.error);};
  tx.oncomplete=()=>{signal?.removeEventListener("abort",abort);const last=documents.at(-1);resolve({documents,next:more&&last?{createdAtMs:last.createdAtMs,documentId:last.documentId}:null});};
  const range=before===null?null:IDBKeyRange.upperBound([before.createdAtMs,before.documentId],true);
  const request=tx.objectStore(heads).index("byModified").openCursor(range,"prev");
  request.onsuccess=()=>{const cursor=request.result;if(!cursor)return;try{
   if(documents.length===limit){more=true;return;}const raw=cursor.value;const value=metadataOf(raw,cursor.primaryKey as string,raw?.revision);documents.push(value);cursor.continue();
  }catch(error){failure=error;tx.abort();}};
  if(signal?.aborted)abort();
 });}finally{db.close();}
}
