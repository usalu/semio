export type RecoveryEdition = "IFC4X3_ADD2" | "IFC4" | "IFC2X3";
export type RecoveryRef = Readonly<{sessionId: string; sourceId: string; generation: string}>;
export type RecoveryDraft = {version: 1; edition: RecoveryEdition; source: Blob; filename: string; commands: readonly unknown[]};
export type RecoveryBatch = {id: string; commands: readonly unknown[]};
export type RecoveryAck = {head: number; batchId: string};
export type RecoveryMetadata = {ref: RecoveryRef; head: number; edition: RecoveryEdition; filename: string; createdAtMs: number; updatedAtMs: number};
export type RecoveryCursor = {updatedAtMs: number; sessionId: string};
export type RecoveryPage = {entries: RecoveryMetadata[]; next: RecoveryCursor | null};
type Head = RecoveryMetadata & {sessionId: string; state: "live" | "retired"};
type StoredBatch = {first: number; id: string; commands: unknown[]};
type Receipt = {first: number; count: number};
const databaseName = "semio-ifc-prototype-recovery-journal-v1", heads = "heads", baselines = "baselines", batches = "batches", receipts = "receipts";
export const RECOVERY_MAX_COMMANDS = 16384, RECOVERY_MAX_BATCH = 256, RECOVERY_MAX_PAGE = 100;
const maxCommands = RECOVERY_MAX_COMMANDS, maxBatch = RECOVERY_MAX_BATCH, maxPage = RECOVERY_MAX_PAGE;
const validId = (id: unknown): id is string => typeof id === "string" && /^[A-Za-z0-9_-]{1,128}$/.test(id);
const validHead = (n: unknown): n is number => Number.isSafeInteger(n) && (n as number) > 0 && (n as number) <= maxCommands;
const validEdition = (x: unknown): x is RecoveryEdition => x === "IFC4X3_ADD2" || x === "IFC4" || x === "IFC2X3";
const exactKeys = (x: unknown, names: readonly string[]): boolean => !!x && typeof x === "object" && !Array.isArray(x) && Object.keys(x).length === names.length && names.every(name => Object.hasOwn(x,name));
function checkedRef(value: RecoveryRef): RecoveryRef {
 if (!exactKeys(value,["sessionId","sourceId","generation"]) || !validId(value.sessionId) || !validId(value.sourceId) || !validId(value.generation)) throw Error("recovery.invalid-ref");
 return {sessionId: value.sessionId, sourceId: value.sourceId, generation: value.generation};
}
function sameRef(a: RecoveryRef, b: RecoveryRef): boolean { return a.sessionId === b.sessionId && a.sourceId === b.sourceId && a.generation === b.generation; }
function checkedDraft(value: RecoveryDraft): RecoveryDraft {
 if (!exactKeys(value,["version","edition","source","filename","commands"]) || value.version !== 1 || !validEdition(value.edition) || !(value.source instanceof Blob) || typeof value.filename !== "string" || value.filename.length < 1 || value.filename.length > 1024 || !Array.isArray(value.commands) || value.commands.length > maxCommands) throw Error("recovery.invalid-seed");
 return {version:1, edition:value.edition, filename:value.filename, source:value.source, commands:value.commands};
}
function checkedHead(value: unknown, ref?: RecoveryRef): Head {
 if (!exactKeys(value,["sessionId","ref","state","head","edition","filename","createdAtMs","updatedAtMs"])) throw Error("recovery.invalid-head");
 const row = value as Head;
 const identity = checkedRef(row.ref);
 if (row.sessionId !== identity.sessionId || (row.state !== "live" && row.state !== "retired") || !validHead(row.head) || !validEdition(row.edition) || typeof row.filename !== "string" || row.filename.length < 1 || row.filename.length > 1024 || !Number.isSafeInteger(row.createdAtMs) || row.createdAtMs < 0 || !Number.isSafeInteger(row.updatedAtMs) || row.updatedAtMs < row.createdAtMs) throw Error("recovery.invalid-head");
 if (ref && !sameRef(identity, ref)) throw Error("recovery.stale-identity");
 return row;
}
/** 📸 Capture caller-owned values before yielding to the database. */
export function captureRecoveryAppend(ref: RecoveryRef, expected: number | null, batch: RecoveryBatch, seed?: RecoveryDraft): {ref: RecoveryRef; expected: number | null; batch: RecoveryBatch; seed?: RecoveryDraft} {
 const identity = checkedRef(ref);
 if (expected !== null && !validHead(expected)) throw Error("recovery.invalid-head");
 if (!exactKeys(batch,["id","commands"]) || !validId(batch.id) || !Array.isArray(batch.commands) || batch.commands.length < 1 || batch.commands.length > maxBatch) throw Error("recovery.invalid-batch");
 if ((expected === null) !== (seed !== undefined)) throw Error("recovery.invalid-seed");
 const base = seed && checkedDraft(seed);
 if ((base?.commands.length ?? expected ?? 0) + batch.commands.length > maxCommands) throw Error("recovery.command-limit");
 return structuredClone({ref:identity, expected, batch:{id:batch.id,commands:batch.commands}, ...(base ? {seed:base} : {})});
}
function open(signal?: AbortSignal): Promise<IDBDatabase> {
 return new Promise((resolve,reject) => {
  if (signal?.aborted) { reject(signal.reason); return; }
  if (typeof indexedDB === "undefined") { reject(Error("recovery.unavailable")); return; }
  let done = false, request: IDBOpenDBRequest;
  try { request = indexedDB.open(databaseName, 1); } catch (error) { reject(error); return; }
  const fail = (error: unknown) => { if (done) return; done = true; signal?.removeEventListener("abort", abort); reject(error); };
  const abort = () => { try { request.transaction?.abort(); } catch {} fail(signal?.reason ?? new DOMException("Cancelled", "AbortError")); };
  signal?.addEventListener("abort", abort, {once:true});
  request.onupgradeneeded = () => { if (done) { request.transaction?.abort(); return; } try {
   request.result.createObjectStore(heads).createIndex("live", ["state", "updatedAtMs", "sessionId"], {unique:true});
   request.result.createObjectStore(baselines); request.result.createObjectStore(batches); request.result.createObjectStore(receipts);
  } catch (error) { try { request.transaction?.abort(); } catch {} fail(error); } };
  request.onblocked = () => fail(Error("recovery.blocked"));
  request.onerror = () => fail(request.error ?? Error("recovery.open"));
  request.onsuccess = () => { const db = request.result; if (done || signal?.aborted) { db.close(); abort(); return; } done = true; signal?.removeEventListener("abort", abort); db.onversionchange = () => db.close(); resolve(db); };
  if (signal?.aborted) abort();
 });
}
function transaction(db: IDBDatabase, names: string[], mode: IDBTransactionMode): IDBTransaction {
 if (mode === "readonly") return db.transaction(names, mode);
 try { return db.transaction(names, mode, {durability:"strict"}); }
 catch (error) { if (!(error instanceof TypeError) && !(error instanceof DOMException && error.name === "NotSupportedError")) throw error; return db.transaction(names, mode); }
}
function transact<T>(db: IDBDatabase, names: string[], mode: IDBTransactionMode, signal: AbortSignal | undefined, setup: (tx: IDBTransaction, done: (value:T)=>void, fail:(error:unknown)=>void)=>void): Promise<T> {
 return new Promise((resolve,reject)=>{
  if (signal?.aborted) { reject(signal.reason); return; }
  let tx: IDBTransaction; try { tx = transaction(db,names,mode); } catch (error) { reject(error); return; }
  let result: T, hasResult = false, failure: unknown;
  const abort = () => { try { tx.abort(); failure = signal?.reason ?? new DOMException("Cancelled","AbortError"); } catch {} };
  const fail = (error: unknown) => { failure = error; try { tx.abort(); } catch {} };
  const cleanup = () => signal?.removeEventListener("abort",abort);
  tx.onabort = () => { cleanup(); reject(failure ?? tx.error ?? Error("recovery.aborted")); };
  tx.oncomplete = () => { cleanup(); if (!hasResult) reject(Error("recovery.missing-result")); else resolve(result); };
  signal?.addEventListener("abort",abort,{once:true});
  try { setup(tx,value=>{result=value;hasResult=true;},fail); } catch (error) { fail(error); }
  if (signal?.aborted) abort();
 });
}

/** 💾 Commit an acknowledged batch, initializing its source and seed atomically on the first write. */
export async function appendRecovery(ref: RecoveryRef, expected: number | null, batch: RecoveryBatch, seed: RecoveryDraft | undefined, signal: AbortSignal): Promise<RecoveryAck> {
 if (!signal || typeof signal.addEventListener !== "function") throw Error("recovery.missing-writer-lease");
 signal.throwIfAborted();
 const captured = captureRecoveryAppend(ref,expected,batch,seed);
 const db = await open(signal);
 try { return await transact<RecoveryAck>(db,[heads,baselines,batches,receipts],"readwrite",signal,(tx,done,fail)=>{
  const session = captured.ref.sessionId, request = tx.objectStore(heads).get(session);
  request.onsuccess = () => { try {
   const stored = request.result as unknown;
   if (stored === undefined) {
    if (captured.expected !== null || !captured.seed) throw Error("recovery.conflict");
    const first = captured.seed.commands.length + 1, head = first + captured.batch.commands.length - 1;
    const now = Date.now();
    const metadata: Head = {sessionId:session,ref:captured.ref,state:"live",head,edition:captured.seed.edition,filename:captured.seed.filename,createdAtMs:now,updatedAtMs:now};
    tx.objectStore(baselines).add(captured.seed,session);
    tx.objectStore(batches).add({first,id:captured.batch.id,commands:captured.batch.commands},[session,first]);
    tx.objectStore(receipts).add({first,count:captured.batch.commands.length},[session,captured.batch.id]);
    tx.objectStore(heads).add(metadata,session);
    done({head,batchId:captured.batch.id}); return;
   }
   const metadata = checkedHead(stored,captured.ref);
   if (metadata.state === "retired") throw Error("recovery.retired");
   if (captured.expected !== metadata.head || captured.seed) throw Error("recovery.conflict");
   if (metadata.head + captured.batch.commands.length > maxCommands) throw Error("recovery.command-limit");
   const prior = tx.objectStore(receipts).get([session,captured.batch.id]);
   prior.onsuccess = () => { try {
    if (prior.result !== undefined) throw Error("recovery.duplicate-batch");
    const first = metadata.head + 1, head = metadata.head + captured.batch.commands.length;
    tx.objectStore(batches).add({first,id:captured.batch.id,commands:captured.batch.commands},[session,first]);
    tx.objectStore(receipts).add({first,count:captured.batch.commands.length},[session,captured.batch.id]);
    tx.objectStore(heads).put({...metadata,head,updatedAtMs:Math.max(Date.now(),metadata.updatedAtMs)},session);
    done({head,batchId:captured.batch.id});
   } catch (error) { fail(error); } };
  } catch (error) { fail(error); } };
 }); } finally { db.close(); }
}

/** 📋 Return at most one bounded page of live recovery sessions. */
export async function listRecoveries(cursor: RecoveryCursor | null = null, limit = 20, signal?: AbortSignal): Promise<RecoveryPage> {
 if ((cursor !== null && (!exactKeys(cursor,["updatedAtMs","sessionId"]) || !validId(cursor.sessionId) || !Number.isSafeInteger(cursor.updatedAtMs) || cursor.updatedAtMs < 0)) || !Number.isInteger(limit) || limit < 1 || limit > maxPage) throw Error("recovery.invalid-page");
 const boundary = cursor && {updatedAtMs:cursor.updatedAtMs,sessionId:cursor.sessionId};
 signal?.throwIfAborted(); const db = await open(signal);
 try { return await transact<RecoveryPage>(db,[heads],"readonly",signal,(tx,done,fail)=>{
  const entries: RecoveryMetadata[] = [];
  const range = IDBKeyRange.bound(["live",0,""],boundary ? ["live",boundary.updatedAtMs,boundary.sessionId] : ["live",Number.MAX_SAFE_INTEGER,"\uffff"],false,boundary !== null);
  const request = tx.objectStore(heads).index("live").openCursor(range,"prev");
  request.onsuccess = () => { try {
   const cursorRow = request.result;
   if (!cursorRow || entries.length === limit) { done({entries,next:entries.length === limit ? {updatedAtMs:entries[entries.length-1]!.updatedAtMs,sessionId:entries[entries.length-1]!.ref.sessionId} : null}); return; }
   const row = checkedHead(cursorRow.value);
   if (row.state !== "live") throw Error("recovery.invalid-head");
   entries.push({ref:checkedRef(row.ref),head:row.head,edition:row.edition,filename:row.filename,createdAtMs:row.createdAtMs,updatedAtMs:row.updatedAtMs});
   cursorRow.continue();
  } catch (error) { fail(error); } };
 }); } finally { db.close(); }
}

/** 🗑️ Retire only the exact fenced head; a tombstone prevents late resurrection. */
export async function discardRecovery(ref: RecoveryRef, expected: number, signal?: AbortSignal): Promise<void> {
 const identity = checkedRef(ref); if (!validHead(expected)) throw Error("recovery.invalid-head");
 signal?.throwIfAborted(); const db = await open(signal);
 try { await transact<void>(db,[heads,baselines,batches,receipts],"readwrite",signal,(tx,done,fail)=>{
  const session = identity.sessionId, request = tx.objectStore(heads).get(session);
  request.onsuccess = () => { try {
   if (request.result === undefined) throw Error("recovery.conflict");
   const row = checkedHead(request.result,identity);
   if (row.state === "retired") throw Error("recovery.retired");
   if (row.head !== expected) throw Error("recovery.conflict");
   tx.objectStore(baselines).delete(session);
   tx.objectStore(batches).delete(IDBKeyRange.bound([session,0],[session,Number.MAX_SAFE_INTEGER]));
   tx.objectStore(receipts).delete(IDBKeyRange.bound([session,""],[session,"\uffff"]));
   tx.objectStore(heads).put({...row,state:"retired"},session);
   done(undefined);
  } catch (error) { fail(error); } };
 }); } finally { db.close(); }
}

/** 📖 Restore an exact fenced head and reject incomplete or non-contiguous batches. */
export async function readRecovery(ref: RecoveryRef, expected: number, signal?: AbortSignal, progress?: (completed:number,total:number)=>void): Promise<RecoveryDraft> {
 const identity = checkedRef(ref); if (!validHead(expected)) throw Error("recovery.invalid-head");
 signal?.throwIfAborted(); const db = await open(signal);
 try { return await transact<RecoveryDraft>(db,[heads,baselines,batches],"readonly",signal,(tx,done,fail)=>{
  const session = identity.sessionId, request = tx.objectStore(heads).get(session);
  request.onsuccess = () => { try {
   if (request.result === undefined) throw Error("recovery.conflict");
   const row = checkedHead(request.result,identity);
   if (row.state === "retired") throw Error("recovery.retired");
   if (row.head !== expected) throw Error("recovery.conflict");
   const baseline = tx.objectStore(baselines).get(session);
   baseline.onsuccess = () => { try {
    const draft = checkedDraft(baseline.result as RecoveryDraft);
    if (draft.edition !== row.edition || draft.filename !== row.filename || draft.commands.length >= row.head) throw Error("recovery.invalid-baseline");
    const commands = [...draft.commands]; let next = commands.length + 1;
    const range = IDBKeyRange.bound([session,0],[session,Number.MAX_SAFE_INTEGER]);
    const cursor = tx.objectStore(batches).openCursor(range);
    cursor.onsuccess = () => { try {
     const item = cursor.result;
     if (!item) {
      if (next !== row.head + 1) throw Error("recovery.incomplete");
      done({...draft,commands}); return;
     }
     const key = item.key as [string,number], batch = item.value as StoredBatch;
     if (!Array.isArray(key) || key[0] !== session || key[1] !== next || !exactKeys(batch,["first","id","commands"]) || batch.first !== next || !validId(batch.id) || !Array.isArray(batch.commands) || batch.commands.length < 1 || batch.commands.length > maxBatch || next + batch.commands.length - 1 > row.head) throw Error("recovery.incomplete");
     commands.push(...batch.commands); next += batch.commands.length; progress?.(next-1,row.head); item.continue();
    } catch (error) { fail(error); } };
   } catch (error) { fail(error); } };
  } catch (error) { fail(error); } };
 }); } finally { db.close(); }
}

/** 🔎 Read a durable batch by its immutable ID to reconcile an unobserved commit acknowledgement. */
export async function readRecoveryBatch(ref: RecoveryRef, batchId: string, signal?: AbortSignal): Promise<{batchId:string; head:number; first:number; commands:unknown[]} | undefined> {
 const identity = checkedRef(ref); if (!validId(batchId)) throw Error("recovery.invalid-batch");
 signal?.throwIfAborted(); const db = await open(signal);
 try { return await transact<{batchId:string; head:number; first:number; commands:unknown[]} | undefined>(db,[heads,batches,receipts],"readonly",signal,(tx,done,fail)=>{
  const session = identity.sessionId, request = tx.objectStore(heads).get(session);
  request.onsuccess = () => { try {
   if (request.result === undefined) throw Error("recovery.conflict");
   const row = checkedHead(request.result,identity);
   if (row.state === "retired") throw Error("recovery.retired");
   const receipt = tx.objectStore(receipts).get([session,batchId]);
   receipt.onsuccess = () => { try {
    if (receipt.result === undefined) { done(undefined); return; }
    const found = receipt.result as Receipt;
    if (!exactKeys(found,["first","count"]) || !validHead(found.first) || !Number.isInteger(found.count) || found.count < 1 || found.count > maxBatch || found.first + found.count - 1 > row.head) throw Error("recovery.invalid-receipt");
    const requestBatch = tx.objectStore(batches).get([session,found.first]);
    requestBatch.onsuccess = () => { try {
     const batch = requestBatch.result as StoredBatch;
     if (!exactKeys(batch,["first","id","commands"]) || batch.first !== found.first || batch.id !== batchId || !Array.isArray(batch.commands) || batch.commands.length !== found.count) throw Error("recovery.invalid-receipt");
     done({batchId,head:row.head,first:found.first,commands:batch.commands});
    } catch (error) { fail(error); } };
   } catch (error) { fail(error); } };
  } catch (error) { fail(error); } };
 }); } finally { db.close(); }
}
