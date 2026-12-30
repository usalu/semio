import schema from './draft-store.schema.json';
import type { Camera } from './render.ts';

export type StoredIfcDraft = {
  version: 1;
  edition: 'IFC4X3_ADD2' | 'IFC4' | 'IFC2X3';
  source: Blob;
  filename: string;
  commands: readonly unknown[];
  camera?: Camera;
};
type ChunkedSource = { encoding: string; type: string; parts: ArrayBuffer[] };
type IndexedIfcDraft = Omit<StoredIfcDraft, 'source'> & { source: Blob | ChunkedSource };

const storage = schema['x-storage'];
const keys = schema.required;
const cameraShape = schema.properties.camera;

function cancelled(signal?: AbortSignal): unknown { return signal?.reason ?? new DOMException('IFC draft operation cancelled', 'AbortError'); }
function restoreSource(value: unknown): Blob | undefined {
  if (value instanceof Blob) return value;
  if (!value || typeof value !== 'object' || Array.isArray(value) || Object.keys(value).length !== 3) return;
  const { encoding, type, parts } = value as Record<string, unknown>;
  const format = storage.sourceFallback;
  if (encoding !== format.encoding || typeof type !== 'string' || !Array.isArray(parts)) return;
  if (!parts.every((part, index) => part instanceof ArrayBuffer && part.byteLength > 0 && part.byteLength <= format.chunkBytes &&
      (index === parts.length - 1 || part.byteLength === format.chunkBytes))) return;
  return new Blob(parts, { type });
}

/** 📷 Captures a finite camera inside the local draft viewport limits. */
  export function captureDraftCamera(value: unknown): Camera | undefined {
    if (!value || typeof value !== 'object' || Array.isArray(value)) return;
    const camera = value as Record<keyof Camera, unknown>;
    const names = Object.keys(camera);
    if (names.length !== cameraShape.required.length) return;
    for (const key of cameraShape.required as (keyof Camera)[]) {
      const current = camera[key], { minimum, maximum } = cameraShape.properties[key];
      if (!names.includes(key) || typeof current !== 'number' || !Number.isFinite(current) || current < minimum || current > maximum) return;
    }
    const { yaw, pitch, zoom, panX, panY } = camera as Camera;
    return { yaw, pitch, zoom, panX, panY };
  }

  function requireDraft(value: unknown, capture = false): StoredIfcDraft {
  if (value === null || typeof value !== 'object' || Array.isArray(value)) throw new Error('Invalid IFC draft envelope');
  const row = value as Record<string, unknown>;
  const names = Object.keys(row);
  const hasCamera = Object.hasOwn(row, 'camera');
  if (names.length !== keys.length + Number(hasCamera) || keys.some(key => !Object.hasOwn(row, key)) ||
      row.version !== schema.properties.version.const || typeof row.edition !== 'string' || !schema.properties.edition.enum.includes(row.edition) ||
      typeof row.filename !== 'string' || row.filename.length < 1 ||
      row.filename.length > schema.properties.filename['x-maxUtf16CodeUnits'] || !Array.isArray(row.commands) ||
      row.commands.length > schema.properties.commands.maxItems) throw new Error('Invalid IFC draft envelope');
  const source = capture ? (row.source instanceof Blob ? row.source : undefined) : restoreSource(row.source);
  const camera = hasCamera ? captureDraftCamera(row.camera) : undefined;
    if (!source || (hasCamera && !camera)) throw new Error('Invalid IFC draft envelope');
    return { version: 1, edition: row.edition as StoredIfcDraft['edition'], source, filename: row.filename, commands: capture ? structuredClone(row.commands) : row.commands,
      ...(camera ? { camera } : {}),
    };
}

/** 🔐 Validates and captures a draft at the IndexedDB boundary. */
export function captureIfcDraft(value: unknown): StoredIfcDraft { return requireDraft(value, true); }

function openDraftDatabase(signal?: AbortSignal): Promise<IDBDatabase> {
  return new Promise((resolve, reject) => {
    if (signal?.aborted) { reject(cancelled(signal)); return; }
    if (typeof indexedDB === 'undefined') { reject(new Error('IFC local draft storage is unavailable')); return; }
    let request: IDBOpenDBRequest;
    try { request = indexedDB.open(storage.database, storage.version); }
    catch (error) { reject(new Error('IFC local draft storage is unavailable', { cause: error })); return; }
    let settled = false;
    const fail = (error: unknown) => { if (settled) return; settled = true; signal?.removeEventListener('abort', abort); reject(error); };
    const abort = () => { try { request.transaction?.abort(); } catch {} fail(cancelled(signal)); };
    signal?.addEventListener('abort', abort, { once: true });
    request.onupgradeneeded = () => {
      if (settled) { try { request.transaction?.abort(); } catch {} return; }
      try {
        if (!request.result.objectStoreNames.contains(storage.store)) request.result.createObjectStore(storage.store);
      } catch (error) {
        try { request.transaction?.abort(); } catch {}
        fail(new Error('IFC local draft storage could not initialize', { cause: error }));
      }
    };
    request.onblocked = () => fail(new Error('IFC local draft storage is blocked'));
    request.onerror = () => fail(request.error ?? new Error('IFC local draft storage could not open'));
    request.onsuccess = () => {
      const database = request.result;
      if (settled || signal?.aborted) { database.close(); fail(cancelled(signal)); return; }
      settled = true; signal?.removeEventListener('abort', abort);
      database.onversionchange = () => database.close();
      resolve(database);
    };
    if (signal?.aborted) abort();
  });
}

async function transact(mode: IDBTransactionMode, value: IndexedIfcDraft | undefined, signal?: AbortSignal): Promise<StoredIfcDraft | undefined> {
  const database = await openDraftDatabase(signal);
  try {
    return await new Promise((resolve, reject) => {
      if (signal?.aborted) { reject(cancelled(signal)); return; }
      let transaction: IDBTransaction;
      try {
        if (mode === 'readwrite') {
          try { transaction = database.transaction(storage.store, mode, { durability: 'strict' }); }
          catch (error) { if (!(error instanceof TypeError) && !(error instanceof DOMException && error.name === 'NotSupportedError')) throw error; transaction = database.transaction(storage.store, mode); }
        } else transaction = database.transaction(storage.store, mode);
      } catch (error) { reject(new Error('IFC local draft transaction is unavailable', { cause: error })); return; }
      let raw: unknown; let key: IDBValidKey | undefined; let aborted: unknown;
      const abort = () => { try { transaction.abort(); aborted = cancelled(signal); } catch {} };
      const cleanup = () => signal?.removeEventListener('abort', abort);
      transaction.onabort = () => { cleanup(); reject(aborted ?? transaction.error ?? new Error('IFC local draft transaction aborted')); };
      transaction.oncomplete = () => {
        cleanup();
        if (mode === 'readwrite' || key === undefined) { resolve(undefined); return; }
        try { resolve(requireDraft(raw)); } catch (error) { reject(error); }
      };
      signal?.addEventListener('abort', abort, { once: true });
      if (signal?.aborted) { abort(); return; }
      try {
        const store = transaction.objectStore(storage.store);
        if (mode === 'readwrite') store.put(value, storage.key);
        else {
          const found = store.getKey(storage.key); found.onsuccess = () => { key = found.result; };
          const request = store.get(storage.key); request.onsuccess = () => { raw = request.result; };
        }
      } catch (error) { cleanup(); try { transaction.abort(); } catch {} reject(error); }
    });
  } finally { database.close(); }
}

/** 🫙 Captures the transport fallback in cancellable chunks using the draft schema. */
async function encodeDraft(draft: StoredIfcDraft, signal?: AbortSignal, progress?: (completed: number, total: number) => void): Promise<IndexedIfcDraft> {
  const { encoding, chunkBytes } = storage.sourceFallback;
  const parts: ArrayBuffer[] = [];
  for (let offset = 0; offset < draft.source.size; offset += chunkBytes) {
    signal?.throwIfAborted();
    const end = Math.min(draft.source.size, offset + chunkBytes);
    parts.push(await draft.source.slice(offset, end).arrayBuffer());
    if (end === draft.source.size || parts.length % 16 === 0) progress?.(end, draft.source.size);
  }
  signal?.throwIfAborted();
  return { ...draft, source: { encoding, type: draft.source.type, parts } };
}

export const ifcDraftStorageEncoding = { encode: encodeDraft, restore: (value: unknown) => requireDraft(value) } as const;

/** 💾 Stores the explicitly chosen original IFC bytes and acknowledged commands in one local transaction. */
export async function saveIfcDraft(record: StoredIfcDraft, signal?: AbortSignal, progress?: (completed: number, total: number) => void): Promise<void> {
  if (signal?.aborted) throw cancelled(signal);
  const draft = requireDraft(record, true);
  try { await transact('readwrite', draft, signal); }
  catch (failure) {
    if (signal?.aborted || !(failure instanceof DOMException) || !['UnknownError', 'DataCloneError', 'NotSupportedError'].includes(failure.name)) throw failure;
    await transact('readwrite', await encodeDraft(draft, signal, progress), signal);
  }
}

/** 📂 Loads and validates the single explicit local IFC draft, if present. */
export async function loadIfcDraft(signal?: AbortSignal): Promise<StoredIfcDraft | undefined> {
  if (signal?.aborted) throw cancelled(signal);
  return transact('readonly', undefined, signal);
}
