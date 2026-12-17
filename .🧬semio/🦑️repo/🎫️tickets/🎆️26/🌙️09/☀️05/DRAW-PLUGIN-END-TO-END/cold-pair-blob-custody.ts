/** 🧊️ Owns one signed cold-pair's ordered blob plan and bounded authenticated page reads. */
import { beginBlobPageRead, validPagedBlobReference, type PagedBlobReference, type PagedBlobStore } from "../../../📦️blob/📄️pages/🟦️.ts";
import type { VerifiedColdDocumentPair } from "../🟦️.ts";

export const COLD_PAIR_BLOB_PLAN_EXTENSION = "semio.framework";
export const COLD_PAIR_BLOB_PLAN_CAPABILITY = "document-archive.cold-pair-blob-plan";
const MAX_ROOTS = 1024;
const HIGH_BIT = 1n << 63n;
const integer = (value: unknown, min: number, max: number): value is number => typeof value === "number" && Number.isSafeInteger(value) && value >= min && value <= max;

/** 🪪️ Creates custody only for the already verified live pair and its captured worker lifetime. */
export function beginColdPairBlobCustody(pair: VerifiedColdDocumentPair, store: PagedBlobStore, signal: AbortSignal, currentLifetime: () => boolean) {
  pair.assertCurrent();
  const generation = pair.transferGeneration;
  if (generation <= 0n || generation >= HIGH_BIT) throw new Error("cold-pair.blob-plan.generation");
  const operation = (HIGH_BIT | generation).toString(10);
  const roots: PagedBlobReference[] = [];
  const positions = new Map<string, number>();
  let reader: ReturnType<typeof beginBlobPageRead> | undefined;
  let complete = false;
  const current = () => {
    if (signal.aborted || !currentLifetime()) return false;
    try { pair.assertCurrent(); return pair.transferGeneration === generation; } catch { return false; }
  };
  const requireCurrent = () => { signal.throwIfAborted(); if (!current()) throw new Error("cold-pair.blob-plan.retired"); };
  return {
    operation,
    complete: () => complete && reader?.complete() === true && current(),
    accept(raw: string): void {
      requireCurrent();
      if (typeof raw !== "string" || raw.length > 256) throw new Error("cold-pair.blob-plan.packet");
      const parsed: unknown = JSON.parse(raw);
      if (!parsed || typeof parsed !== "object" || Array.isArray(parsed)) throw new Error("cold-pair.blob-plan.packet");
      const value = parsed as Record<string, unknown>;
      if (value.operation !== operation) throw new Error("cold-pair.blob-plan.operation");
      if (value.kind === "root" && Object.keys(value).length === 6 && integer(value.ordinal, 0, MAX_ROOTS - 1) &&
          typeof value.root === "string" && typeof value.size === "number" && typeof value.pages === "number") {
        const reference = Object.freeze({ version: 1 as const, size: value.size, pages: value.pages, root: value.root });
        if (!validPagedBlobReference(reference)) throw new Error("cold-pair.blob-plan.reference");
        const previous = positions.get(reference.root);
        if (previous !== undefined) {
          const known = roots[previous];
          if (previous === value.ordinal && known?.size === reference.size && known.pages === reference.pages) return;
          throw new Error("cold-pair.blob-plan.duplicate");
        }
        if (complete || value.ordinal !== roots.length) throw new Error("cold-pair.blob-plan.order");
        positions.set(reference.root, value.ordinal); roots.push(reference); return;
      }
      if (value.kind !== "complete" || Object.keys(value).length !== 3 || !integer(value.roots, 0, MAX_ROOTS) || value.roots !== roots.length) throw new Error("cold-pair.blob-plan.count");
      if (!complete) { reader = beginBlobPageRead(roots, store, signal, current); complete = true; }
    },
    async read(hash: string, requestSignal: AbortSignal): Promise<Uint8Array> {
      requireCurrent();
      if (!complete || !reader) throw new Error("cold-pair.blob-plan.unsealed");
      return reader.read(hash, requestSignal);
    },
  };
}
