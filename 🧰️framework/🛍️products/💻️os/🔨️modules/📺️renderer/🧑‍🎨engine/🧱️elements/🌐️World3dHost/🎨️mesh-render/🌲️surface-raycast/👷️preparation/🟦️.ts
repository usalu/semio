import { Mesh } from "@semio-tech/ui-react";
import { estimateWorldSurfaceBytesV1, prepareWorldSurfaceSnapshotV1 } from "./📏️snapshot.ts";

type SurfaceMesh = InstanceType<typeof Mesh>;
type Raycast = SurfaceMesh["raycast"];
type Prepared = Awaited<ReturnType<typeof prepareWorldSurfaceSnapshotV1>>;
type State = "pending" | "ready" | "failed" | "disposed";
type Revisions = Readonly<{ poseRevision: () => string | number; consumerRevision: () => string | number }>;
type Options = Readonly<{ maximumBytes?: number; timeoutMs?: number; chunk?: number; onWorkerStart?: () => void }>;
type Snapshot = Readonly<{ generation: number; state: State; progress: number }>;
/** 🪪️ A consumer lease for one exact surface and its revisions. */
export type WorldSurfacePreparationLeaseV1 = Readonly<{ snapshot(): Snapshot; subscribe(listener: () => void): () => void; invalidate(): void; prepare(): Promise<void>; raycast(raycaster: object, intersections: object[]): boolean; release(): void }>;
/** 🧰️ Canvas-scoped admission and retirement of exact surface indices. */
export type WorldSurfacePreparationOwnerV1 = Readonly<{ acquire(mesh: object, revisions: Revisions): WorldSurfacePreparationLeaseV1; dispose(): void }>;

type Entry = { mesh: SurfaceMesh; geometry: SurfaceMesh["geometry"]; revisions: Revisions; refs: number; generation: number; state: State; progress: number; ready: Prepared | null; abort: AbortController | null; promise: Promise<void> | null; listeners: Set<() => void>; disposed: () => void };
const MAXIMUM_BYTES = 64 * 1024 * 1024;
const CANVAS_BUDGET = 192 * 1024 * 1024;
const MAXIMUM_TRIANGLES = 262_144;
const MAXIMUM_GROUPS = 8192;
const wait = (signal: AbortSignal) => new Promise<void>((resolve, reject) => {
  if (signal.aborted) { reject(signal.reason); return; }
  const timer = setTimeout(() => { signal.removeEventListener("abort", abort); resolve(); }, 0);
  const abort = () => { clearTimeout(timer); signal.removeEventListener("abort", abort); reject(signal.reason); };
  signal.addEventListener("abort", abort, { once: true });
});

/** 🎟️ Creates a canvas owner; construction and acquisition start no worker. */
export function createWorldSurfacePreparationOwnerV1(options: Options = {}): WorldSurfacePreparationOwnerV1 {
  const maximumBytes = options.maximumBytes ?? MAXIMUM_BYTES, timeoutMs = options.timeoutMs ?? 30_000, chunk = options.chunk ?? 4096;
  if (!Number.isSafeInteger(maximumBytes) || maximumBytes < 0 || maximumBytes > MAXIMUM_BYTES || !Number.isSafeInteger(timeoutMs) || timeoutMs < 1 || timeoutMs > 120_000 || !Number.isSafeInteger(chunk) || chunk < 1 || chunk > 4096) throw new Error("surface preparation budget");
  const entries = new Map<object, Set<Entry>>();
  let closed = false, active: Entry | null = null, used = 0;
  const notify = (entry: Entry) => { for (const listener of [...entry.listeners]) { try { listener(); } catch {} } };
  const retire = (entry: Entry) => { if (!entry.ready) return; used -= entry.ready.retainedBytes; entry.ready.dispose(); entry.ready = null; };
  const disposeEntry = (entry: Entry) => {
    if (entry.state === "disposed") return;
    entry.generation++; entry.abort?.abort(); retire(entry); entry.state = "disposed"; entry.progress = 0;
    entry.geometry.removeEventListener("dispose", entry.disposed);
    const group = entries.get(entry.mesh); group?.delete(entry); if (group?.size === 0) entries.delete(entry.mesh);
    notify(entry);
  };
  const invalidate = (entry: Entry) => {
    if (entry.state === "disposed") return;
    entry.generation++; entry.abort?.abort(); retire(entry); entry.state = "pending"; entry.progress = 0; notify(entry);
  };
  const snapshot = (entry: Entry): Snapshot => {
    if (entry.state === "ready" && !entry.ready?.valid()) invalidate(entry);
    return { generation: entry.generation, state: entry.state, progress: entry.progress };
  };
  const prepare = (entry: Entry): Promise<void> => {
    if (entry.state === "disposed" || closed) return Promise.resolve();
    if (snapshot(entry).state === "ready") return Promise.resolve();
    if (entry.promise) return entry.abort?.signal.aborted ? entry.promise.then(() => prepare(entry)) : entry.promise;
    if (entry.geometry !== entry.mesh.geometry) { entry.geometry.removeEventListener("dispose", entry.disposed); entry.geometry = entry.mesh.geometry; entry.geometry.addEventListener("dispose", entry.disposed); }
    const generation = entry.generation;
    const fail = () => { if (entry.generation === generation && entry.state !== "disposed") { entry.state = "failed"; entry.progress = 0; notify(entry); } };
    if (active && active !== entry) { fail(); return Promise.resolve(); }
    let estimate: number, allowance: number;
    try {
      estimate = estimateWorldSurfaceBytesV1(entry.mesh);
      const geometry = entry.mesh.geometry, position = geometry.getAttribute("position"), corners = geometry.index?.count ?? position.count;
      if (geometry.groups.length > MAXIMUM_GROUPS || Math.floor(corners / 3) > MAXIMUM_TRIANGLES) throw new Error("surface size");
      const groupBytes = geometry.groups.length * 24, scratch = Math.ceil(corners / 3) * 256;
      allowance = CANVAS_BUDGET - used - estimate - groupBytes - scratch;
      if (estimate + groupBytes > maximumBytes || !Number.isSafeInteger(allowance) || allowance < 1) throw new Error("surface budget");
    } catch { fail(); return Promise.resolve(); }
    active = entry;
    const abort = new AbortController(); entry.abort = abort;
    const timer = setTimeout(() => abort.abort(new DOMException("Surface timeout", "TimeoutError")), timeoutMs);
    entry.state = "pending"; entry.progress = 0; notify(entry);
    const run = async () => {
      try {
        const result = await prepareWorldSurfaceSnapshotV1(entry.mesh, { signal: abort.signal, chunk, maximumBytes, maximumResultBytes: Math.min(MAXIMUM_BYTES, allowance), poseRevision: entry.revisions.poseRevision, consumerRevision: entry.revisions.consumerRevision, yieldStep: () => wait(abort.signal), onWorkerStart: options.onWorkerStart, progress: (phase, done, total) => { if (entry.generation !== generation || entry.state === "disposed") return; entry.progress = phase === "sampling" ? 0.9 * done / total : 0.9 + 0.1 * done / total; notify(entry); } });
        if (closed || entry.generation !== generation || entry.state === "disposed" || abort.signal.aborted || used + result.retainedBytes > CANVAS_BUDGET) { result.dispose(); fail(); return; }
        entry.ready = result; used += result.retainedBytes; entry.state = "ready"; entry.progress = 1; notify(entry);
      } catch { fail(); }
      finally { clearTimeout(timer); if (entry.abort === abort) entry.abort = null; if (active === entry) active = null; entry.promise = null; }
    };
    entry.promise = run();
    return entry.promise;
  };
  return {
    acquire(source, revisions) {
      if (closed) throw new Error("surface owner disposed");
      const mesh = source as SurfaceMesh;
      if (!mesh?.geometry || typeof mesh.getVertexPosition !== "function") throw new Error("surface mesh required");
      let group = entries.get(source); if (!group) entries.set(source, group = new Set());
      let entry = [...group].find(value => value.revisions.poseRevision === revisions.poseRevision && value.revisions.consumerRevision === revisions.consumerRevision && value.state !== "disposed");
      if (!entry) {
        entry = { mesh, geometry: mesh.geometry, revisions, refs: 0, generation: 0, state: "pending", progress: 0, ready: null, abort: null, promise: null, listeners: new Set(), disposed: () => {} };
        const held = entry; entry.disposed = () => disposeEntry(held); mesh.geometry.addEventListener("dispose", entry.disposed); group.add(entry);
      }
      const held = entry; held.refs++; let released = false; const listeners = new Set<() => void>();
      return {
        snapshot: () => released ? { generation: held.generation, state: "disposed", progress: 0 } : snapshot(held),
        subscribe(listener) { if (released) return () => {}; const notify = () => listener(); listeners.add(notify); held.listeners.add(notify); return () => { listeners.delete(notify); held.listeners.delete(notify); }; },
        invalidate() { if (!released) invalidate(held); },
        prepare: () => released ? Promise.resolve() : prepare(held),
        raycast(raycaster, intersections) { if (released || snapshot(held).state !== "ready" || !held.ready) return false; try { held.ready.raycast(held.mesh, raycaster as Parameters<Raycast>[0], intersections as Parameters<Raycast>[1]); return true; } catch { invalidate(held); return false; } },
        release() { if (released) return; released = true; for (const listener of listeners) held.listeners.delete(listener); listeners.clear(); if (--held.refs === 0) disposeEntry(held); },
      };
    },
    dispose() { if (closed) return; closed = true; for (const group of [...entries.values()]) for (const entry of [...group]) disposeEntry(entry); },
  };
}
