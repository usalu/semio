/** 💾️ Binds retained blob page effects to the original browser actor operation. */
import { blake3Hex } from "@semio-tech/framework-hash";
import { decodePackValue, encodeFaultPack } from "@semio-tech/framework/packs";
import { beginBlobPagePublication, beginBlobPageRead, isBlobPageExtent, PAGED_BLOB_BYTES, PAGED_BLOB_MAXIMUM, type PagedBlobReference, type PagedBlobStore } from "../../../../../🏪️store/📦️blob/📄️pages/🟦️.ts";
import { browserBlobPageStore } from "../../../../../🏪️store/📦️blob/📄️pages/http.ts";
import { ARCHIVE_BLOB_PLAN_CAPABILITY, ARCHIVE_BLOB_PLAN_EXTENSION, beginArchiveBlobPlan } from "../../../../../📡️spr/🧵️channel/📦️archive/📦️portable/🗺️blob-plan/🟦️.ts";

import { SNAPSHOT_BLOB_PLAN_CAPABILITY, acceptSnapshotBlobPlan, hasSnapshotBlobScope, readSnapshotBlobPage, rememberSnapshotBlobRoots } from "./snapshot-blob-owner.ts";

type EffectOwner = {
  readonly controller: AbortController;
  readonly signal: AbortSignal;
  readonly current: () => boolean;
  readonly store?: PagedBlobStore;
  publication?: ReturnType<typeof beginBlobPagePublication>;
  reader?: ReturnType<typeof beginBlobPageRead>;
  roots?: readonly PagedBlobReference[];
  plan?: ReturnType<typeof beginArchiveBlobPlan>;
};
const effectOwners = new Map<string, EffectOwner>();
const encoder = new TextEncoder();
type VerifyBlobPlan = (roots: readonly PagedBlobReference[], signal: AbortSignal) => Promise<void>;
type BlobEffectParams = { readonly bytes?: unknown; readonly mediaType?: unknown; readonly hash?: unknown; readonly extensionId?: unknown; readonly capability?: unknown; readonly payload?: unknown };
type BlobEffect = { readonly tag?: string; readonly val?: unknown };
const decoder = new TextDecoder("utf-8", { fatal: true });

function openBlobPageOwner(actorId: string, current: () => boolean, store?: PagedBlobStore, parent?: AbortSignal,
  roots?: readonly PagedBlobReference[], verifyPlan?: VerifyBlobPlan) {
  const prior = effectOwners.get(actorId);
  if (prior?.current() && !prior.controller.signal.aborted) throw new Error("Blob page effect already has an owner");
  prior?.controller.abort();
  const controller = new AbortController();
  const signal = parent ? AbortSignal.any([controller.signal, parent]) : controller.signal;
  const owner: EffectOwner = { controller, signal, current: () => !signal.aborted && current(), store };
  const exact = () => effectOwners.get(actorId) === owner && owner.current();
  const openReader = (roots: readonly PagedBlobReference[]) => beginBlobPageRead(roots,
    store ?? browserBlobPageStore(globalThis.location.origin), signal, exact);
  if (roots) { owner.reader = openReader(roots); owner.roots = roots; }
  let operation: number | undefined;
  if (verifyPlan) owner.plan = beginArchiveBlobPlan(() => operation, exact, async (roots, signal) => {
    await verifyPlan(roots, signal);
    signal.throwIfAborted();
    if (!exact()) throw new Error("archive.blob-plan.retired");
    owner.reader = openReader(roots);
    owner.roots = roots;
  });
  effectOwners.set(actorId, owner);
  return {
    signal,
    reference: () => owner.publication?.reference(),
    complete: () => (owner.plan?.complete() ?? true) && (owner.reader?.complete() ?? false),
    bindOperation(value: number): void {
      if (!owner.plan || operation !== undefined || !Number.isSafeInteger(value) || value <= 0 || !exact()) {
        throw new Error("archive.blob-plan.operation");
      }
      operation = value;
    },
    release(): void {
      if (effectOwners.get(actorId) === owner) effectOwners.delete(actorId);
      controller.abort();
    },
  };
}

/** 🪪️ Acquires one browser host publication scope for the exact active actor. */
export function openBlobPageEffectOwner(actorId: string, current: () => boolean, store?: PagedBlobStore, parent?: AbortSignal) {
  return openBlobPageOwner(actorId, current, store, parent);
}

/** 📥️ Acquires the archive actor scope after its roots have been authorized by the document. */
export function openBlobPageReadOwner(actorId: string, roots: readonly PagedBlobReference[], current: () => boolean,
  store?: PagedBlobStore, parent?: AbortSignal) {
  return openBlobPageOwner(actorId, current, store, parent, roots);
}

/** 🗺️ Opens a load scope that cannot read pages until the exact operation verifies its root plan. */
export function openBlobPagePlanOwner(actorId: string, current: () => boolean, verify: VerifyBlobPlan,
  store?: PagedBlobStore, parent?: AbortSignal) {
  return openBlobPageOwner(actorId, current, store, parent, undefined, verify);
}

/** 📬️ Settles one authenticated read or durable write for the exact actor owner. */
export async function routeBlobPageHostEffect(actorId: string, effect: string, input: unknown, signal: AbortSignal) {
  if (effect !== "blob-write" && effect !== "blob-load") throw new Error("no host effect handler installed");
  signal.throwIfAborted();
  const owner = effectOwners.get(actorId);
  if (effect === "blob-load") {
    const { hash } = (input ?? {}) as { hash?: unknown };
    if (typeof hash !== "string") throw new Error("Invalid original blob page read");
    if (owner?.current() && (owner.reader || owner.plan) && (!owner.reader?.complete() || !hasSnapshotBlobScope(actorId))) {
      if (!owner.reader) throw new Error("Invalid original blob page read");
      const val = await owner.reader.read(hash, signal);
      if (owner.reader.complete() && owner.roots) rememberSnapshotBlobRoots(actorId, owner.roots);
      return { tag: "ok" as const, val };
    }
    if (!hasSnapshotBlobScope(actorId)) throw new Error("Blob page effect has no owner");
    return { tag: "ok" as const, val: await readSnapshotBlobPage(actorId, hash, signal) };
  }
  if (!owner || !owner.current() || owner.controller.signal.aborted) throw new Error("Blob page effect has no owner");
  if (owner.reader || owner.plan) throw new Error("Invalid original blob page write owner");
  const { bytes, mediaType } = (input ?? {}) as { bytes?: unknown; mediaType?: unknown };
  if (!(bytes instanceof Uint8Array) || !isBlobPageExtent(bytes.length) || !(mediaType instanceof Uint8Array) || mediaType.length > 128) {
    throw new Error("Invalid original blob page request");
  }
  const media: unknown = decodePackValue(mediaType);
  if (media === null || typeof media !== "object" || !("class" in media) || media.class !== "data" ||
      !("form" in media) || media.form !== "value" || Object.keys(media).length !== 2) {
    throw new Error("Invalid original blob page media type");
  }
  const size = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength).getBigUint64(12);
  if (size > BigInt(PAGED_BLOB_MAXIMUM)) throw new Error("Invalid original blob page source extent");
  owner.publication ??= beginBlobPagePublication(Number(size), owner.store ?? browserBlobPageStore(globalThis.location.origin), owner.controller.signal,
    () => effectOwners.get(actorId) === owner && owner.current());
  const receipt = await owner.publication.accept(blake3Hex(bytes), bytes, signal);
  const reference = owner.publication.reference();
  if (reference) rememberSnapshotBlobRoots(actorId, [reference]);
  return { tag: "ok" as const, val: encoder.encode(JSON.stringify(receipt)) };
}

function boundedPack(value: unknown, maximum: number): Uint8Array {
  if (value instanceof Uint8Array && value.length <= maximum) return value;
  if (Array.isArray(value) && value.length <= maximum &&
      value.every(byte => Number.isInteger(byte) && byte >= 0 && byte <= 255)) {
    return Uint8Array.from(value);
  }
  throw new Error("Invalid original blob page pack");
}

function blobEffectValue(effect: BlobEffect): { readonly req?: unknown; readonly params?: BlobEffectParams } {
  return (effect.val ?? {}) as { req?: unknown; params?: BlobEffectParams };
}

function blobPlanCapability(effect: BlobEffect): string | undefined {
  if (effect.tag !== "invoke-extension") return undefined;
  const { params } = blobEffectValue(effect);
  if (params?.extensionId !== ARCHIVE_BLOB_PLAN_EXTENSION) return undefined;
  const capability = params.capability;
  return capability === ARCHIVE_BLOB_PLAN_CAPABILITY || capability === SNAPSHOT_BLOB_PLAN_CAPABILITY ? capability : undefined;
}

/** 📬️ Returns a correlated completion to the poll-backed registry that issued the effect. */
export async function completeBlobPagePollEffect(actorId: string, effect: BlobEffect, signal: AbortSignal) {
  const { req, params } = blobEffectValue(effect);
  const plan = blobPlanCapability(effect);
  if ((!plan && effect.tag !== "blob-write" && effect.tag !== "blob-load") || typeof req !== "bigint" || req <= 0n || req > 0xffffffffffffffffn) {
    throw new Error("Invalid original blob page request identity");
  }
  try {
    let val: Uint8Array;
    if (plan) {
      const raw = decoder.decode(boundedPack(params?.payload, 256));
      if (plan === SNAPSHOT_BLOB_PLAN_CAPABILITY) await acceptSnapshotBlobPlan(actorId, raw, signal);
      else {
        const owner = effectOwners.get(actorId);
        if (!owner?.plan) throw new Error("archive.blob-plan.owner");
        await owner.plan.accept(raw, signal);
      }
      val = new Uint8Array();
    } else {
      const input = effect.tag === "blob-load" ? { hash: params?.hash } :
        { bytes: boundedPack(params?.bytes, PAGED_BLOB_BYTES), mediaType: boundedPack(params?.mediaType, 128) };
      val = (await routeBlobPageHostEffect(actorId, effect.tag!, input, signal)).val;
    }
    return { kind: "completed" as const, payload: { req, outcome: { tag: "ok" as const, val: effect.tag === "blob-load" ? val : Array.from(val) } } };
  } catch (error) {
    if (effect.tag === "blob-write") signal.throwIfAborted();
    const message = (error instanceof Error ? error.message : String(error)).slice(0, 256);
    const code = plan ?? ( effect.tag === "blob-load" ? "raster.blob-page-read" : "raster.blob-page-write");
    const fault = { origin: "os", severity: "error", code, message, retryable: false };
    return { kind: "completed" as const, payload: { req, outcome: { tag: "fault" as const, val: Array.from(encodeFaultPack(fault)) } } };
  }
}

/** 🔄️ Settles archive planning and reads in emission order, retaining every unrelated turn effect. */
export async function settleScopedBlobPageReads<E extends BlobEffect>(
  actorId: string, effects: readonly E[],
): Promise<{ readonly effects: readonly E[]; readonly completions: readonly Awaited<ReturnType<typeof completeBlobPagePollEffect>>[] }> {
  const owner = effectOwners.get(actorId);
  const handled = (effect: E) => (effect.tag === "blob-load" && (owner?.reader || owner?.plan || hasSnapshotBlobScope(actorId))) || blobPlanCapability(effect) !== undefined;
  if (!effects.some(handled)) return { effects, completions: [] };
  const signal = owner?.signal ?? new AbortController().signal;
  const remaining: E[] = [];
  const completions: Awaited<ReturnType<typeof completeBlobPagePollEffect>>[] = [];
  for (const effect of effects) {
    if (handled(effect)) completions.push(await completeBlobPagePollEffect(actorId, effect, signal));
    else remaining.push(effect);
  }
  return { effects: remaining, completions };
}
