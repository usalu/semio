//! 🛑 Close preparation and receipt wire values.
type CloseIdentityV1 = { readonly documentId: string; readonly clientInstanceId: string; readonly requestId: string; readonly spaceId?: string };
export type ClosePreparationV1 = CloseIdentityV1 & { readonly kind: "prepareClose" | "cancelClose" | "commitClose" };
export type CloseReceiptV1 = CloseIdentityV1 & { readonly kind: "closeReceipt"; readonly status: "ready" | "unsaved" | "stale" | "cancelled" | "closed" };

/** 🛂 Validates the close wire schema. */
export function parseCloseWireV1(value: Readonly<Record<string, unknown>>): ClosePreparationV1 | CloseReceiptV1 {
  const { kind, documentId, clientInstanceId, requestId, spaceId, status } = value;
  const valid = (id: unknown): id is string => typeof id === "string" && id.length > 0;
  if (!valid(documentId) || !valid(clientInstanceId) || !valid(requestId) || (spaceId !== undefined && !valid(spaceId))) throw new Error("backbone worker: invalid close identity");
  const identity = { documentId, clientInstanceId, requestId, ...(spaceId === undefined ? {} : { spaceId }) };
  const keys = Object.keys(value).sort().join(",");
  const fields = "clientInstanceId,documentId,kind,requestId" + (spaceId === undefined ? "" : ",spaceId");
  if ((kind === "prepareClose" || kind === "cancelClose" || kind === "commitClose") && keys === fields) return { kind, ...identity };
  if (kind === "closeReceipt" && keys === fields + ",status" && (status === "ready" || status === "unsaved" || status === "stale" || status === "cancelled" || status === "closed")) return { kind, ...identity, status };
  throw new Error("backbone worker: invalid close wire value");
}
