/** 🗺️ Receives the typed root plan for one original document archive load. */
import { validPagedBlobReference, type PagedBlobReference } from "../../../../../🏪️store/📦️blob/📄️pages/🟦️.ts";

export const ARCHIVE_BLOB_PLAN_EXTENSION = "semio.framework";
export const ARCHIVE_BLOB_PLAN_CAPABILITY = "document-archive.blob-plan";
export const ARCHIVE_BLOB_PLAN_MAXIMUM_ROOTS = 1024;
const MAXIMUM_PACKET_LENGTH = 256;

type PlanPacket =
  | { kind: "root"; operation: number; ordinal: number; reference: PagedBlobReference }
  | { kind: "complete"; operation: number; roots: number };

const integer = (value: unknown, min: number, max: number): value is number =>
  typeof value === "number" && Number.isSafeInteger(value) && value >= min && value <= max;

function decodePlanPacket(raw: string): PlanPacket {
  if (typeof raw !== "string" || raw.length > MAXIMUM_PACKET_LENGTH) throw new Error("archive.blob-plan.packet");
  const parsed: unknown = JSON.parse(raw);
  if (!parsed || typeof parsed !== "object" || Array.isArray(parsed)) throw new Error("archive.blob-plan.packet");
  const value = parsed as Record<string, unknown>;
  if (!integer(value.operation, 1, Number.MAX_SAFE_INTEGER)) throw new Error("archive.blob-plan.operation");
  if (value.kind === "root" && Object.keys(value).length === 6 && integer(value.ordinal, 0, ARCHIVE_BLOB_PLAN_MAXIMUM_ROOTS - 1) &&
      typeof value.root === "string" && typeof value.size === "number" && typeof value.pages === "number") {
    const reference = Object.freeze({ version: 1 as const, size: value.size, pages: value.pages, root: value.root });
    if (!validPagedBlobReference(reference)) throw new Error("archive.blob-plan.reference");
    return { kind: "root", operation: value.operation, ordinal: value.ordinal, reference };
  }
  if (value.kind === "complete" && Object.keys(value).length === 3 && integer(value.roots, 0, ARCHIVE_BLOB_PLAN_MAXIMUM_ROOTS)) {
    return { kind: "complete", operation: value.operation, roots: value.roots };
  }
  throw new Error("archive.blob-plan.packet");
}

/** 🪪️ Retains ordered roots until the exact candidate has verified and staged its portable closure. */
export function beginArchiveBlobPlan(operation: () => number | undefined, current: () => boolean,
  verify: (roots: readonly PagedBlobReference[], signal: AbortSignal) => Promise<void>) {
  const roots: PagedBlobReference[] = [];
  const rootsByDigest = new Map<string, number>();
  let verifying = false;
  let admitted = false;
  const assertCurrent = (signal: AbortSignal) => {
    signal.throwIfAborted();
    if (!current()) throw new Error("archive.blob-plan.retired");
  };
  return {
    complete: () => admitted && current(),
    async accept(raw: string, signal: AbortSignal): Promise<void> {
      assertCurrent(signal);
      const packet = decodePlanPacket(raw);
      if (packet.operation !== operation()) throw new Error("archive.blob-plan.operation");
      if (verifying) throw new Error("archive.blob-plan.busy");
      if (packet.kind === "root") {
        if (admitted || packet.ordinal > roots.length) throw new Error("archive.blob-plan.order");
        const known = rootsByDigest.get(packet.reference.root);
        if (known !== undefined) {
          const earlier = roots[known];
          if (known === packet.ordinal && earlier?.size === packet.reference.size && earlier.pages === packet.reference.pages) return;
          throw new Error("archive.blob-plan.duplicate");
        }
        if (packet.ordinal !== roots.length) throw new Error("archive.blob-plan.order");
        rootsByDigest.set(packet.reference.root, packet.ordinal);
        roots.push(packet.reference);
        return;
      }
      if (packet.roots !== roots.length) throw new Error("archive.blob-plan.count");
      if (admitted) return;
      verifying = true;
      try {
        await verify(Object.freeze([...roots]), signal);
        assertCurrent(signal);
        if (packet.operation !== operation()) throw new Error("archive.blob-plan.operation");
        admitted = true;
      } finally {
        verifying = false;
      }
    },
  };
}
