import { encodeBackboneWorkerRequest, decodeBackboneWorkerRequest, encodeBackboneWorkerResponse, decodeBackboneWorkerResponse } from "../../../../../../../🧰️framework/🔨️modules/🛰️backbone/🧱️worker-wire/🟦️.ts";
import { encodePackValue, decodePackValue } from "../../../../../../../🧰️framework/🔨️modules/🎁️packs/🟦️.ts";
import type { BackboneWorkerRequest, BackboneWorkerResponse } from "../../../../../../../🧰️framework/🔨️modules/🛰️backbone/📨️worker-messages/🟦️.ts";

type Send = Extract<BackboneWorkerRequest, { kind: "send" }>;
type Event = Extract<BackboneWorkerResponse, { kind: "event" }>;
export type CorrelatedSend = Send & { readonly requestId: string; readonly clientInstanceId: string };
export type CorrelatedRefusal = Event & { readonly requestId: string };
const id = (value: unknown): value is string => typeof value === "string" && /^[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/.test(value);
const packed = (wire: Uint8Array): Record<string, unknown> => {
  if (!(wire instanceof Uint8Array) || wire.length < 2) throw new Error("correlated wire: invalid");
  const value = decodePackValue(wire.subarray(1));
  if (typeof value !== "object" || value === null || Array.isArray(value)) throw new Error("correlated wire: invalid object");
  return value as Record<string, unknown>;
};
const frame = (magic: number, value: Record<string, unknown>): Uint8Array => {
  const body = encodePackValue(value), wire = new Uint8Array(body.length + 1); wire[0] = magic; wire.set(body, 1); return wire;
};
const take = (wire: Uint8Array) => {
  const value = packed(wire), requestId = value.requestId;
  if (!id(requestId)) throw new Error("correlated wire: invalid request id");
  delete value.requestId;
  return { requestId, wire: frame(wire[0]!, value) };
};
export function makeCorrelatedSend(request: Send & { readonly clientInstanceId: string }, mint: () => string = () => crypto.randomUUID()): CorrelatedSend {
  const requestId = mint();
  if (!id(requestId) || request.message.kind !== "documentBackbone") throw new Error("correlated wire: invalid sender request");
  return { ...request, requestId };
}
export function encodeCorrelatedSend(request: CorrelatedSend): Uint8Array {
  if (!id(request.requestId) || request.message.kind !== "documentBackbone") throw new Error("correlated wire: invalid send");
  const { requestId, ...base } = request;
  const wire = encodeBackboneWorkerRequest(base);
  return frame(wire[0]!, { ...packed(wire), requestId });
}
export function decodeCorrelatedSend(wire: Uint8Array): CorrelatedSend {
  const { requestId, wire: base } = take(wire), request = decodeBackboneWorkerRequest(base);
  if (request.kind !== "send" || request.clientInstanceId === undefined || request.message.kind !== "documentBackbone") throw new Error("correlated wire: invalid send");
  return { ...request, clientInstanceId: request.clientInstanceId, requestId };
}
export function encodeCorrelatedRefusal(requestId: string, response: Event): Uint8Array {
  if (!id(requestId) || response.event.kind !== "commandOutcome" || (!Number.isSafeInteger(response.event.batchId) || response.event.batchId >= 0) || response.event.outcome.kind !== "rejected") throw new Error("correlated wire: invalid refusal");
  const wire = encodeBackboneWorkerResponse(response);
  return frame(wire[0]!, { ...packed(wire), requestId });
}
export function decodeCorrelatedRefusal(wire: Uint8Array): CorrelatedRefusal {
  const { requestId, wire: base } = take(wire), raw = packed(base);
  const keys = ["kind", "documentId", "clientInstanceId", "event", ...(raw.scope === undefined ? [] : ["scope"])];
  if (Object.keys(raw).sort().join(",") !== keys.sort().join(",")) throw new Error("correlated wire: invalid response fields");
  const response = decodeBackboneWorkerResponse(base);
  if (response.kind !== "event" || response.event.kind !== "commandOutcome" || (!Number.isSafeInteger(response.event.batchId) || response.event.batchId >= 0) || response.event.outcome.kind !== "rejected") throw new Error("correlated wire: invalid refusal");
  return { ...response, requestId };
}
export function matchesRefusal(request: CorrelatedSend, response: CorrelatedRefusal): boolean {
  return request.documentId === response.documentId && request.clientInstanceId === response.clientInstanceId && request.requestId === response.requestId && (request.spaceId ?? null) === (response.scope?.spaceId ?? null);
}
