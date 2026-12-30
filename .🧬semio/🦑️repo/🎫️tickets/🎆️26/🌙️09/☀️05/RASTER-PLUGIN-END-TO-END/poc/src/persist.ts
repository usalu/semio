/** 💾️ Per-document autosave with persisted history, tab locks and revision checks in IndexedDB. */
import { Layer, PROPS, versionOf, type Document, type Entry, type LayerProps, type Mask, type Rect, type Snapshot } from "./doc.ts";

export const HISTORY_BYTES = 384 * 1024 * 1024;
export const HISTORY_ENTRIES = 60;
type Buffer = Uint8Array<ArrayBuffer> | Uint8ClampedArray<ArrayBuffer>;
type StoredLayer = LayerProps & { id: number; data: string; mask: string | null; width: number; height: number };
type StoredSnapshot = { width: number; height: number; active: number; selection: { data: string; bounds: Rect } | null; layers: StoredLayer[] };
type StoredEntry = { label: Entry["label"]; before: StoredSnapshot; after: StoredSnapshot; patches: { layer: number; rect: Rect; before: string; after: string }[] };
export type Summary = { id: string; name: string; updated: number; revision: number; width: number; height: number; layers: number; bytes: number };
type Stored = Summary & { current: StoredSnapshot; entries: StoredEntry[]; cursor: number; origin: Entry["label"]; dropped: number };
export type Loaded = { width: number; height: number; active: number; selection: Mask | null; layers: Layer[]; entries: Entry[]; cursor: number; name: string };

const request = <T>(r: IDBRequest<T>) => new Promise<T>((resolve, reject) => ((r.onsuccess = () => resolve(r.result)), (r.onerror = () => reject(r.error))));
const done = (t: IDBTransaction) => new Promise<void>((resolve, reject) => ((t.oncomplete = () => resolve()), (t.onerror = t.onabort = () => reject(t.error))));
let database: Promise<IDBDatabase> | null = null;
function open(): Promise<IDBDatabase> {
  return (database ??= new Promise((resolve, reject) => {
    const r = indexedDB.open("semio-raster-documents", 1);
    r.onupgradeneeded = () => (r.result.createObjectStore("documents", { keyPath: "id" }), r.result.createObjectStore("blobs"));
    r.onsuccess = () => resolve(r.result);
    r.onerror = () => reject(r.error);
  }));
}
const range = (id: string) => IDBKeyRange.bound(`${id}/`, `${id}/\uffff`);

const names = new WeakMap<ArrayBufferView, string>();
let counter = 0;
const session = Math.random().toString(36).slice(2, 8);
const nameOf = (buffer: ArrayBufferView) => names.get(buffer) ?? (names.set(buffer, `${session}${++counter}`), names.get(buffer)!);
export const newId = () => `${Date.now().toString(36)}-${Math.random().toString(36).slice(2, 8)}`;

const written = new Map<string, number>();
const revisions = new Map<string, number>();

const releases = new Map<string, () => void>();
export function claim(id: string): Promise<boolean> {
  if (releases.has(id)) return Promise.resolve(true);
  return new Promise(resolve => {
    void navigator.locks.request(`semio-raster:${id}`, { ifAvailable: true }, lock => {
      if (!lock) return void resolve(false);
      return new Promise<void>(release => (releases.set(id, release), resolve(true)));
    });
  });
}
export function release(id: string): void {
  releases.get(id)?.();
  releases.delete(id);
}
export async function lockedElsewhere(): Promise<Set<string>> {
  const held = (await navigator.locks.query()).held ?? [];
  return new Set(held.map(l => l.name!.replace("semio-raster:", "")).filter(id => !releases.has(id)));
}

function history(doc: Document, budget: number): { start: number; end: number } {
  const seen = new Set<ArrayBufferView>(doc.layers.flatMap(l => [l.data, ...(l.mask ? [l.mask] : [])]));
  let total = 0, start = doc.cursor, end = doc.cursor;
  const cost = (entry: Entry) => {
    let sum = 0;
    const add = (buffer: ArrayBufferView | null | undefined) => buffer && !seen.has(buffer) && (seen.add(buffer), (sum += buffer.byteLength));
    for (const state of [entry.before, entry.after]) {
      for (const l of state.layers) (add(l.data), add(l.mask));
      add(state.selection?.data);
    }
    for (const p of entry.patches) (add(p.before), add(p.after));
    return sum;
  };
  while (start > 0 && doc.cursor - start < HISTORY_ENTRIES) {
    total += cost(doc.entries[start - 1]!);
    if (total > budget) return { start, end };
    start--;
  }
  while (end < doc.entries.length && end - start < HISTORY_ENTRIES) {
    total += cost(doc.entries[end]!);
    if (total > budget) break;
    end++;
  }
  return { start, end };
}

export type Saved = { bytes: number; steps: number; dropped: number };
export async function save(doc: Document, id: string, name: string, budget = HISTORY_BYTES): Promise<Saved | "conflict"> {
  const db = await open();
  const live = doc.snapshot();
  const buffers = new Map<string, { buffer: Buffer; mark: number }>();
  const ref = (buffer: Buffer) => {
    const key = nameOf(buffer);
    buffers.set(key, { buffer, mark: versionOf(buffer) });
    return key;
  };
  const store = (state: Snapshot): StoredSnapshot => ({ width: state.width, height: state.height, active: state.active, selection: state.selection && { data: ref(state.selection.data), bounds: state.selection.bounds }, layers: state.layers.map(({ layer, data, mask, ...rest }) => ({ ...rest, id: layer.id, data: ref(data), mask: mask && ref(mask) })) });
  const { start, end } = history(doc, budget);
  const current = store(live);
  const entries = doc.entries.slice(start, end).map(e => ({ label: e.label, before: store(e.before), after: store(e.after), patches: e.patches.map(p => ({ layer: p.layer.id, rect: p.rect, before: ref(p.before), after: ref(p.after) })) }));
  const bytes = [...buffers.values()].reduce((sum, b) => sum + b.buffer.byteLength, 0);
  const transaction = db.transaction(["documents", "blobs"], "readwrite");
  const finished = done(transaction);
  const documents = transaction.objectStore("documents"), blobs = transaction.objectStore("blobs");
  const existing = await request(documents.get(id) as IDBRequest<Stored | undefined>);
  if ((existing?.revision ?? 0) !== (revisions.get(id) ?? 0)) {
    transaction.abort();
    await finished.catch(() => {});
    return "conflict";
  }
  const keep = new Set<string>();
  const marks = new Map<string, number>();
  for (const [key, { buffer, mark }] of buffers) {
    const full = `${id}/${key}`;
    keep.add(full);
    marks.set(full, mark);
    if (written.get(full) !== mark) blobs.put(buffer, full);
  }
  const revision = (existing?.revision ?? 0) + 1;
  documents.put({ id, name, updated: Date.now(), revision, width: doc.width, height: doc.height, layers: doc.layers.length, bytes, current, entries, cursor: doc.cursor - start, origin: doc.origin, dropped: start + (doc.entries.length - end) } satisfies Stored);
  const stored = blobs.getAllKeys(range(id));
  stored.onsuccess = () => stored.result.forEach(key => !keep.has(key as string) && blobs.delete(key));
  await finished;
  revisions.set(id, revision);
  for (const key of written.keys()) if (key.startsWith(`${id}/`) && !keep.has(key)) written.delete(key);
  marks.forEach((mark, key) => written.set(key, mark));
  return { bytes, steps: entries.length, dropped: start + (doc.entries.length - end) };
}

export async function load(id: string): Promise<(Loaded & { origin: Entry["label"] }) | null> {
  const db = await open();
  const transaction = db.transaction(["documents", "blobs"]);
  const record = await request(transaction.objectStore("documents").get(id) as IDBRequest<Stored | undefined>);
  if (!record) return null;
  const blobs = transaction.objectStore("blobs");
  const [keys, values] = await Promise.all([request(blobs.getAllKeys(range(id))), request(blobs.getAll(range(id)) as IDBRequest<Buffer[]>)]);
  const buffers = new Map<string, Buffer>();
  keys.forEach((key, i) => {
    const full = key as string, name = full.slice(id.length + 1), buffer = values[i]!;
    names.set(buffer, name);
    buffers.set(name, buffer);
    written.set(full, 0);
  });
  revisions.set(id, record.revision);
  const need = (name: string) => {
    const buffer = buffers.get(name);
    if (!buffer) throw new Error("incomplete document");
    return buffer;
  };
  const layers = new Map<number, Layer>();
  const layerFor = (l: StoredLayer) => layers.get(l.id) ?? (layers.set(l.id, new Layer(l.name, 0, 0, undefined, l.id)), layers.get(l.id)!);
  const revive = (state: StoredSnapshot): Snapshot => ({
    width: state.width,
    height: state.height,
    active: state.active,
    selection: state.selection && { data: need(state.selection.data) as Uint8Array<ArrayBuffer>, bounds: state.selection.bounds },
    layers: state.layers.map(l => ({ ...(Object.fromEntries(PROPS.map(key => [key, l[key]])) as LayerProps), layer: layerFor(l), data: need(l.data) as Uint8ClampedArray<ArrayBuffer>, mask: l.mask ? (need(l.mask) as Uint8Array<ArrayBuffer>) : null, width: l.width, height: l.height })),
  });
  const current = revive(record.current);
  const entries = record.entries.map(e => ({ label: e.label, before: revive(e.before), after: revive(e.after), patches: e.patches.map(p => ({ layer: layers.get(p.layer)!, rect: p.rect, before: need(p.before) as Uint8ClampedArray<ArrayBuffer>, after: need(p.after) as Uint8ClampedArray<ArrayBuffer> })) }));
  const restored = current.layers.map(s => {
    for (const key of PROPS) (s.layer as unknown as Record<string, unknown>)[key] = s[key];
    s.layer.replace(s.data, s.width, s.height, s.mask);
    return s.layer;
  });
  return { width: current.width, height: current.height, active: current.active, selection: current.selection, layers: restored, entries, cursor: record.cursor, origin: record.origin, name: record.name };
}

export async function list(): Promise<Summary[]> {
  const db = await open();
  const all = await request(db.transaction("documents").objectStore("documents").getAll() as IDBRequest<Stored[]>);
  return all.map(({ id, name, updated, revision, width, height, layers, bytes }) => ({ id, name, updated, revision, width, height, layers, bytes })).sort((a, b) => b.updated - a.updated);
}

export async function remove(id: string): Promise<void> {
  const db = await open();
  const transaction = db.transaction(["documents", "blobs"], "readwrite");
  transaction.objectStore("documents").delete(id);
  transaction.objectStore("blobs").delete(range(id));
  await done(transaction);
  revisions.delete(id);
  for (const key of written.keys()) if (key.startsWith(`${id}/`)) written.delete(key);
}

export async function clearAll(): Promise<void> {
  const db = await open();
  const transaction = db.transaction(["documents", "blobs"], "readwrite");
  transaction.objectStore("documents").clear();
  transaction.objectStore("blobs").clear();
  await done(transaction);
  written.clear();
  revisions.clear();
}
