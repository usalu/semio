/** 🪪️ A document query is scoped to one witnessed browser actor and painted surface. */
export type BrowserDocumentQueryOwner = Readonly<{ spaceId: string; documentId: string; clientInstanceId: string; verifiedSurfaceId: string; activationGeneration: string; surfaceKey: string; surfaceRevision: number }>;
export type BrowserDocumentQueryRequest = Readonly<{ kind: "browser-actor-document-query"; owner: BrowserDocumentQueryOwner; sequence: number; capability: string; payload: string }>;
export type BrowserDocumentQueryCancel = Readonly<{ kind: "browser-actor-document-query-cancel"; owner: BrowserDocumentQueryOwner; sequence: number }>;
export type BrowserDocumentQueryResult = Readonly<{ kind: "browser-actor-document-query-result"; owner: BrowserDocumentQueryOwner; sequence: number; outcome: "answered" | "refused" | "cancelled"; answer?: string }>;

function exact(value: unknown, keys: readonly string[]): Record<string, unknown> {
  if (value === null || typeof value !== "object" || Array.isArray(value) || Object.getPrototypeOf(value) !== Object.prototype) throw new Error("document query: invalid object");
  const object = value as Record<string, unknown>;
  if (Object.keys(object).length !== keys.length || keys.some(key => !Object.hasOwn(object, key))) throw new Error("document query: invalid fields");
  return object;
}
function bounded(value: unknown, maximum: number): string {
  if (typeof value !== "string" || value.length === 0 || value.length > maximum || new TextEncoder().encode(value).length > maximum) throw new Error("document query: invalid text");
  return value;
}
function natural(value: unknown): number {
  if (typeof value !== "number" || !Number.isSafeInteger(value) || value < 1) throw new Error("document query: invalid sequence");
  return value;
}
/** 🔒️ Parses the exact authority carried by a query or reply. */
export function parseBrowserDocumentQueryOwner(value: unknown): BrowserDocumentQueryOwner {
  const x = exact(value, ["spaceId", "documentId", "clientInstanceId", "verifiedSurfaceId", "activationGeneration", "surfaceKey", "surfaceRevision"]);
  const generation = bounded(x.activationGeneration, 20);
  if (!/^(0|[1-9][0-9]*)$/u.test(generation) || BigInt(generation) > 18446744073709551615n) throw new Error("document query: invalid generation");
  return { spaceId: bounded(x.spaceId, 256), documentId: bounded(x.documentId, 256), clientInstanceId: bounded(x.clientInstanceId, 256), verifiedSurfaceId: bounded(x.verifiedSurfaceId, 256), activationGeneration: generation, surfaceKey: bounded(x.surfaceKey, 256), surfaceRevision: natural(x.surfaceRevision) };
}
/** 📥️ Parses closed request, cancellation and result records. */
export function parseBrowserDocumentQuery(value: unknown): BrowserDocumentQueryRequest | BrowserDocumentQueryCancel | BrowserDocumentQueryResult {
  if (value === null || typeof value !== "object") throw new Error("document query: invalid envelope");
  const kind = (value as Record<string, unknown>).kind;
  if (kind === "browser-actor-document-query") {
    const x = exact(value, ["kind", "owner", "sequence", "capability", "payload"]);
    return { kind, owner: parseBrowserDocumentQueryOwner(x.owner), sequence: natural(x.sequence), capability: bounded(x.capability, 256), payload: bounded(x.payload, 4096) };
  }
  if (kind === "browser-actor-document-query-cancel") {
    const x = exact(value, ["kind", "owner", "sequence"]);
    return { kind, owner: parseBrowserDocumentQueryOwner(x.owner), sequence: natural(x.sequence) };
  }
  if (kind === "browser-actor-document-query-result") {
    const outcome = (value as Record<string, unknown>).outcome;
    if (outcome !== "answered" && outcome !== "refused" && outcome !== "cancelled") throw new Error("document query: invalid outcome");
    const x = exact(value, outcome === "answered" ? ["kind", "owner", "sequence", "outcome", "answer"] : ["kind", "owner", "sequence", "outcome"]);
    return { kind, owner: parseBrowserDocumentQueryOwner(x.owner), sequence: natural(x.sequence), outcome, ...(outcome === "answered" ? { answer: bounded(x.answer, 2048) } : {}) };
  }
  throw new Error("document query: unknown kind");
}
/** ⚖️ Correlates all identity axes and the request sequence. */
export function sameBrowserDocumentQuery(left: BrowserDocumentQueryOwner, right: BrowserDocumentQueryOwner): boolean {
  return left.spaceId === right.spaceId && left.documentId === right.documentId && left.clientInstanceId === right.clientInstanceId && left.verifiedSurfaceId === right.verifiedSurfaceId && left.activationGeneration === right.activationGeneration && left.surfaceKey === right.surfaceKey && left.surfaceRevision === right.surfaceRevision;
}

export { beginCurrentByteFileReadV1, CURRENT_BYTE_REFERENCE_CAPABILITY, decodeCurrentByteReferencesV1, type CurrentByteReferenceQuery } from "./current-byte-files.ts";
export { CURRENT_BYTE_RANGE_MAXIMUM_BYTES, decodeCurrentByteRange, type CurrentByteRange } from "./current-byte-range-effect.ts";
export { decodeRetainedByteRangePlan, RETAINED_BYTE_RANGE_ENCODING } from "./retained-byte-range-plan.ts";
