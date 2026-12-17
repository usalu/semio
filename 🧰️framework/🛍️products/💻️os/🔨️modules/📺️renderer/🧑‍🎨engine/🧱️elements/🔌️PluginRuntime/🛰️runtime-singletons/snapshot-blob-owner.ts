/** 🖼️ Owns the lazy snapshot raster read scope of one enrolled browser actor. */
import { ARCHIVE_BLOB_PLAN_MAXIMUM_ROOTS, beginArchiveBlobPlan } from "../../../../../📡️spr/🧵️channel/📦️archive/📦️portable/🗺️blob-plan/🟦️.ts";
import { beginBlobPageRead, type PagedBlobReference, type PagedBlobStore } from "../../../../../🏪️store/📦️blob/📄️pages/🟦️.ts";
import { browserBlobPageStore } from "../../../../../🏪️store/📦️blob/📄️pages/http.ts";

export const SNAPSHOT_BLOB_PLAN_CAPABILITY = "snapshot-raster.blob-plan";

type Scope = {
  readonly operation: number;
  readonly abort: AbortController;
  readonly plan: ReturnType<typeof beginArchiveBlobPlan>;
  readonly current: () => boolean;
  readonly roots: Map<string, PagedBlobReference>;
  traversals: number;
  reader?: ReturnType<typeof beginBlobPageRead>;
};
type Actor = {
  readonly current: () => boolean;
  readonly store?: PagedBlobStore;
  readonly known: Map<string, PagedBlobReference>;
  highest: number;
  active?: Scope;
};
const actors = new Map<string, Actor>();

/** 🪪️ Enrolls one concrete actor lifetime before it can request lazy raster reads. */
export function registerSnapshotBlobActor(actorId: string, current: () => boolean, store?: PagedBlobStore): () => void {
  if (actors.has(actorId) || !current()) throw new Error("snapshot.blob-plan.actor");
  const actor: Actor = { current, store, known: new Map(), highest: 0 };
  actors.set(actorId, actor);
  return () => {
    if (actors.get(actorId) === actor) releaseSnapshotBlobActor(actorId);
  };
}

/** 🪦️ Retires the scope and the small catalogue when its actor is released. */
export function releaseSnapshotBlobActor(actorId: string): void {
  const actor = actors.get(actorId);
  if (!actor) return;
  actors.delete(actorId);
  actor.active?.abort.abort();
}

/** 🔐️ Keeps references only after the actor's original publication or read proved them. */
export function rememberSnapshotBlobRoots(actorId: string, roots: readonly PagedBlobReference[]): void {
  const actor = actors.get(actorId);
  if (!actor?.current()) return;
  const additional = roots.filter(root => !actor.known.has(root.root));
  if (actor.known.size + additional.length > ARCHIVE_BLOB_PLAN_MAXIMUM_ROOTS) throw new Error("snapshot.blob-plan.root-capacity");
  for (const root of roots) {
    const known = actor.known.get(root.root);
    if (known && (known.size !== root.size || known.pages !== root.pages)) throw new Error("snapshot.blob-plan.root-changed");
  }
  for (const root of roots) actor.known.set(root.root, root);
}

/** 🧾️ Accepts only a fresh operation and the precise receipts already known to its actor. */
export async function acceptSnapshotBlobPlan(actorId: string, raw: string, signal: AbortSignal): Promise<void> {
  const actor = actors.get(actorId);
  signal.throwIfAborted();
  if (!actor?.current()) throw new Error("snapshot.blob-plan.actor");
  const value: unknown = JSON.parse(raw);
  if (!value || typeof value !== "object" || Array.isArray(value) || !("operation" in value) ||
      typeof value.operation !== "number" || !Number.isSafeInteger(value.operation) || value.operation <= 0 ||
      !("kind" in value)) throw new Error("snapshot.blob-plan.operation");
  const { operation, kind } = value;
  if (kind === "close") {
    if (Object.keys(value).length !== 2 || operation < actor.highest ||
        (actor.active && actor.active.operation !== operation)) throw new Error("snapshot.blob-plan.operation");
    actor.active?.abort.abort();
    actor.active = undefined;
    actor.highest = operation;
    return;
  }
  if (kind !== "root" && kind !== "complete") throw new Error("snapshot.blob-plan.packet");
  if (!actor.active) {
    if (operation <= actor.highest) throw new Error("snapshot.blob-plan.operation");
    const abort = new AbortController();
    const current = () => actors.get(actorId) === actor && actor.current() && actor.active === scope && !abort.signal.aborted;
    const scope: Scope = { operation, abort, current, roots: new Map(), traversals: 0, plan: beginArchiveBlobPlan(() => operation, current, async roots => {
      for (const root of roots) {
        const known = actor.known.get(root.root);
        if (!known || known.size !== root.size || known.pages !== root.pages) throw new Error("snapshot.blob-plan.unknown-root");
      }
      for (const root of roots) scope.roots.set(root.root, root);
    }) };
    actor.active = scope;
    actor.highest = operation;
  }
  if (actor.active.operation !== operation) throw new Error("snapshot.blob-plan.operation");
  await actor.active.plan.accept(raw, signal);
}

export function hasSnapshotBlobScope(actorId: string): boolean {
  const actor = actors.get(actorId);
  return actor?.active !== undefined && actor.current();
}

/** 📥️ Reads one exact chain at a time from the roots admitted for this snapshot. */
export async function readSnapshotBlobPage(actorId: string, hash: string, signal: AbortSignal): Promise<Uint8Array> {
  signal.throwIfAborted();
  const actor = actors.get(actorId);
  const scope = actor?.active;
  if (!actor || !scope?.plan.complete()) throw new Error("snapshot.blob-plan.unready");
  const root = scope.roots.get(hash);
  if (root && (!scope.reader || scope.reader.complete())) {
    if (scope.traversals === ARCHIVE_BLOB_PLAN_MAXIMUM_ROOTS) throw new Error("snapshot.blob-plan.traversal-capacity");
    scope.reader = beginBlobPageRead([root], actor.store ?? browserBlobPageStore(globalThis.location.origin), scope.abort.signal, scope.current);
    scope.traversals += 1;
  }
  if (!scope.reader) throw new Error("snapshot.blob-plan.unknown-root");
  return scope.reader.read(hash, signal);
}
