/** 📥️ The signed actor admits one bounded page or one control per mailbox request. */
import { ACTOR_BYTE_PAGE_BYTES } from "@semio-tech/framework/actor/page";

export type SignedOriginalTextDraft = Readonly<{ kind: "text-draft"; publicationRevision: string; destinationDigest: string }>;
export type SignedOriginalMediaLoan = Readonly<{ kind: number; maximumFileBytes: number; loan: Readonly<{ operationId: string; generation: string; instanceId: 0; documentId: string; baseRevision: string }>; source?: SignedOriginalTextDraft }>;
const record = (value: unknown): Record<string, unknown> | null => value !== null && typeof value === "object" && !Array.isArray(value) ? value as Record<string, unknown> : null;
const exact = (value: Record<string, unknown>, keys: readonly string[]) => Object.keys(value).length === keys.length && keys.every(key => Object.hasOwn(value, key));
const hex = (value: unknown, length: number): value is string => typeof value === "string" && value.length === length && /^[0-9a-f]+$/u.test(value);
/** 🪪️ Validates the actual guest-issued transport without substituting a Shell instance or document. */
export function parseSignedOriginalMediaLoan(value: unknown, documentId: string): SignedOriginalMediaLoan {
  const request = record(value); const loan = record(request?.loan);
  if (!request || !loan || !exact(request, Object.hasOwn(request, "source") ? ["kind", "maximumFileBytes", "loan", "source"] : ["kind", "maximumFileBytes", "loan"]) || !exact(loan, ["operationId", "generation", "instanceId", "documentId", "baseRevision"]) || !Number.isInteger(request.kind) || Number(request.kind) < 1 || Number(request.kind) > 255 || !Number.isInteger(request.maximumFileBytes) || Number(request.maximumFileBytes) < 1 || Number(request.maximumFileBytes) > 536870912 || !hex(loan.operationId, 16) || !hex(loan.generation, 16) || loan.instanceId !== 0 || loan.documentId !== documentId || !documentId || [...documentId].length > 256 || !hex(loan.baseRevision, 64)) throw new Error("signed-original-media.invalid-loan");
  const source = Object.hasOwn(request, "source") ? parseOriginalTextDraftV1(request.source, loan.baseRevision) : undefined;
  return Object.freeze({ kind: Number(request.kind), maximumFileBytes: Number(request.maximumFileBytes), loan: Object.freeze({ operationId: loan.operationId, generation: loan.generation, instanceId: 0, documentId, baseRevision: loan.baseRevision }), ...(source ? { source } : {}) });
}

export function parseOriginalTextDraftV1(value: unknown, baseRevision: string): SignedOriginalTextDraft {
  const source = record(value);
  if (!source || !exact(source, ["kind", "publicationRevision", "destinationDigest"]) || source.kind !== "text-draft" || typeof source.publicationRevision !== "string" || !/^(0|[1-9][0-9]{0,19})$/u.test(source.publicationRevision) || !hex(source.destinationDigest, 64) || BigInt(source.publicationRevision) !== BigInt(`0x${baseRevision.slice(0, 16)}`)) {
    throw new Error("signed-original-media.invalid-source");
  }
  return Object.freeze({ kind: source.kind, publicationRevision: source.publicationRevision, destinationDigest: source.destinationDigest });
}

export type SignedOriginalMediaFrame =
  | { readonly phase: "begin"; readonly extent: number; readonly name: string; readonly mediaType: string }
  | { readonly phase: "page"; readonly index: number; readonly bytes: readonly number[] }
  | { readonly phase: "complete"; readonly preview?: true }
  | { readonly phase: "cancel" };

export type SignedOriginalMediaInput = Readonly<{
  kind: "original-media";
  issued: SignedOriginalMediaLoan;
  frame: SignedOriginalMediaFrame;
}>;

export type SignedOriginalMediaResult = "retry" | "pending" | "accepted" | "stale" | "refused";
export const ORIGINAL_MEDIA_PREVIEW_MAXIMUM_BYTES = 4 * 1024 * 1024;
export type SignedOriginalMediaPreview = Readonly<{ extent: number; offset: number; bytes: readonly number[] }>;
export type SignedOriginalMediaReceipt = Readonly<{
  operationId: string;
  phase: SignedOriginalMediaFrame["phase"];
  pageIndex?: number;
  result: SignedOriginalMediaResult;
  preview?: SignedOriginalMediaPreview;
}>;

function boundedText(value: unknown, maximum: number): value is string {
  return typeof value === "string" && value.length > 0 && value.length <= maximum &&
    !/[\u0000-\u001f\u007f]/u.test(value) && new TextEncoder().encode(value).length <= maximum;
}

export function parseSignedOriginalMediaInput(value: unknown, documentId: string): SignedOriginalMediaInput {
  const request = record(value);
  if (!request || !exact(request, ["kind", "issued", "frame"]) || request.kind !== "original-media") throw new Error("signed-original-media.invalid-input");
  const issued = parseSignedOriginalMediaLoan(request.issued, documentId);
  const frame = record(request.frame);
  if (frame?.phase === "begin" && exact(frame, ["phase", "extent", "name", "mediaType"])) {
    const { extent, name, mediaType } = frame;
    if (typeof extent === "number" && Number.isSafeInteger(extent) && extent > 0 && extent <= issued.maximumFileBytes && boundedText(name, 1024) && boundedText(mediaType, 256)) {
      return { kind: "original-media", issued, frame: { phase: "begin", extent, name, mediaType } };
    }
  }
  if (frame?.phase === "page" && exact(frame, ["phase", "index", "bytes"])) {
    const { index, bytes } = frame;
    if (typeof index === "number" && Number.isSafeInteger(index) && index >= 0 && index < Math.ceil(issued.maximumFileBytes / ACTOR_BYTE_PAGE_BYTES) &&
        Array.isArray(bytes) && bytes.length > 0 && bytes.length <= ACTOR_BYTE_PAGE_BYTES) {
      const owned: unknown[] = Array.from(bytes);
      if (owned.every((byte): byte is number => typeof byte === "number" && Number.isInteger(byte) && byte >= 0 && byte <= 255)) {
        return { kind: "original-media", issued, frame: { phase: "page", index, bytes: owned } };
      }
    }
  }
  if (frame?.phase === "complete" && frame.preview === true && exact(frame, ["phase", "preview"])) {
    return { kind: "original-media", issued, frame: { phase: "complete", preview: true } };
  }
  if ((frame?.phase === "complete" || frame?.phase === "cancel") && exact(frame, ["phase"])) {
    return { kind: "original-media", issued, frame: { phase: frame.phase } };
  }
  throw new Error("signed-original-media.invalid-frame");
}

/** 📄️ Owns one validated, page-aligned span of a provisional GLB from the exact picked source. */
export function parseSignedOriginalMediaPreview(value: unknown): SignedOriginalMediaPreview {
  const page = record(value);
  if (!page || !exact(page, ["extent", "offset", "bytes"])) throw new Error("signed-original-media.invalid-preview");
  const { extent, offset, bytes } = page;
  if (typeof extent !== "number" || !Number.isInteger(extent) || extent < 1 || extent > ORIGINAL_MEDIA_PREVIEW_MAXIMUM_BYTES ||
      typeof offset !== "number" || !Number.isInteger(offset) || offset < 0 || offset >= extent || offset % ACTOR_BYTE_PAGE_BYTES !== 0 ||
      !Array.isArray(bytes) || bytes.length !== Math.min(ACTOR_BYTE_PAGE_BYTES, extent - offset)) throw new Error("signed-original-media.invalid-preview");
  const owned: unknown[] = Array.from(bytes);
  if (!owned.every((byte): byte is number => typeof byte === "number" && Number.isInteger(byte) && byte >= 0 && byte <= 255)) {
    throw new Error("signed-original-media.invalid-preview");
  }
  return { extent, offset, bytes: owned };
}

export function parseSignedOriginalMediaReceipt(value: unknown): SignedOriginalMediaReceipt {
  const ack = record(value);
  if (!ack || !hex(ack.operationId, 16)) throw new Error("signed-original-media.invalid-receipt");
  const { phase, operationId, result, pageIndex } = ack;
  if (result !== "retry" && result !== "pending" && result !== "accepted" && result !== "stale" && result !== "refused") throw new Error("signed-original-media.invalid-receipt");
  if (phase === "complete" && result === "pending" && exact(ack, ["operationId", "phase", "result", "preview"])) {
    return { operationId, phase, result, preview: parseSignedOriginalMediaPreview(ack.preview) };
  }
  if (phase === "page" && exact(ack, ["operationId", "phase", "result", "pageIndex"]) && typeof pageIndex === "number" && Number.isInteger(pageIndex) && pageIndex >= 0 && pageIndex <= 0xffffffff) {
    return { operationId, phase, result, pageIndex };
  }
  if ((phase === "begin" || phase === "complete" || phase === "cancel") && exact(ack, ["operationId", "phase", "result"])) {
    return { operationId, phase, result };
  }
  throw new Error("signed-original-media.invalid-receipt");
}
