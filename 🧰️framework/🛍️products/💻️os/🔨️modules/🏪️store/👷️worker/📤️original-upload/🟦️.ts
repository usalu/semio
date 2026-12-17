import { decodeUploadServer, encodeUploadClient, type UploadClient, type UploadServer } from "@semio-tech/framework-replication";
import type { BackboneWorkerRequest, BackboneWorkerResponse } from "../../../../🟦️";
import { artifactState, post, type ArtifactState } from "../🧾️document-state/🟦️.ts";


type Request = Extract<BackboneWorkerRequest, { kind: "original-upload-open" | "original-upload-page" | "original-upload-commit" | "original-upload-cancel" }>;
type Reply = Extract<BackboneWorkerResponse, { kind: "original-upload-reply" }>;
type Receipt = { status: "opened" | "closed" | "failed" } | { status: "accepted"; nextOffset: number }
  | { status: "committed"; length: number; hash: readonly number[] };
type Owner = {
  clientInstanceId: string; operationId: string; requestId: number; socket: WebSocket; length: number; offset: number;
  sink?: OriginalUploadReplySink;
  phase: "opening" | "ready" | "page" | "committing" | "cancelling"; expectedOffset: number;
};

export type OriginalUploadReplySink = (reply: Reply) => void;

const owners = new WeakMap<ArtifactState, Owner>();
let sequence = 1;

function reply(scope: Pick<Request, "documentId" | "clientInstanceId" | "operationId">, receipt: Receipt, sink?: OriginalUploadReplySink): void {
  const { documentId, clientInstanceId, operationId } = scope;
  const result = { kind: "original-upload-reply", documentId, clientInstanceId, operationId, ...receipt } satisfies Reply;
  if (sink) sink(result); else post(result);
}

function send(state: ArtifactState, frame: UploadClient): boolean {
  try { const text = encodeUploadClient(frame); if (!text || state.socket?.readyState !== WebSocket.OPEN) return false; state.socket.send(text); return true; } catch { return false; }
}

function cancel(state: ArtifactState, owner: Owner): void {
  owner.phase = "cancelling";
  if (send(state, { OriginalUploadCancel: { request_id: owner.requestId } })) return;
  owners.delete(state);
  reply({ ...owner, documentId: state.config.documentId }, { status: "failed" }, owner.sink);
}

/** 📤️ Advances one original upload over the already admitted document socket. */
export function originalUploadRequest(message: Request, sink?: OriginalUploadReplySink): void {
  const state = artifactState(message.documentId, message.spaceId);
  if (!state || state.openClientInstanceId !== message.clientInstanceId || !state.socket
    || state.socket.readyState !== WebSocket.OPEN || !state.hubActorReady || state.status.remote.kind !== "live") {
    reply(message, { status: "failed" }, sink);
    return;
  }
  const owner = owners.get(state);
  if (message.kind === "original-upload-open") {
    if (owner || !state.frontier || sequence > Number.MAX_SAFE_INTEGER
      || !Number.isSafeInteger(message.length) || message.length < 1 || message.length > 1024 * 1024
      || typeof message.mediaType !== "string" || !/^[a-z0-9!#$&^_.+-]+\/[a-z0-9!#$&^_.+-]+$/i.test(message.mediaType) || message.mediaType.length > 127) {
      reply(message, { status: "failed" }, sink);
      return;
    }
    const requestId = sequence++;
    owners.set(state, { clientInstanceId: message.clientInstanceId, operationId: message.operationId, requestId, socket: state.socket,
      length: message.length, offset: 0, expectedOffset: 0, phase: "opening", sink });
    if (!send(state, { OriginalUploadOpen: { request_id: requestId, frontier: state.frontier, length: message.length, media_type: message.mediaType } })) {
      owners.delete(state);
      reply(message, { status: "failed" }, sink);
    }
    return;
  }
  if (!owner || owner.clientInstanceId !== message.clientInstanceId || owner.operationId !== message.operationId || owner.socket !== state.socket) {
    reply(message, { status: "failed" }, sink);
    return;
  }
  if (owner.phase === "cancelling") return;
  if (message.kind === "original-upload-cancel") { cancel(state, owner); return; }
  if (owner.phase !== "ready") { cancel(state, owner); return; }
  if (message.kind === "original-upload-page") {
    const end = message.offset + message.bytes.length;
    if (message.offset !== owner.offset || end > owner.length || !message.bytes.length || message.bytes.length > 16 * 1024
      || !message.bytes.every(byte => Number.isInteger(byte) && byte >= 0 && byte <= 255)) {
      cancel(state, owner);
      return;
    }
    owner.phase = "page";
    owner.expectedOffset = end;
    if (!send(state, { OriginalUploadPage: { request_id: owner.requestId, offset: message.offset, bytes: Array.from(message.bytes) } })) cancel(state, owner);
    return;
  }
  if (owner.offset !== owner.length) { cancel(state, owner); return; }
  owner.phase = "committing";
  if (!send(state, { OriginalUploadCommit: { request_id: owner.requestId } })) cancel(state, owner);
}

/** 🔐️ Delivers only phase-correct receipts from the matching Hub request. */
export function originalUploadFrame(state: ArtifactState, frame: UploadServer): boolean {
  const receipt = "OriginalUploadOpened" in frame ? frame.OriginalUploadOpened
    : "OriginalUploadAccepted" in frame ? frame.OriginalUploadAccepted
    : "OriginalUploadCommitted" in frame ? frame.OriginalUploadCommitted
    : "OriginalUploadClosed" in frame ? frame.OriginalUploadClosed
    : "OriginalUploadError" in frame ? frame.OriginalUploadError : null;
  if (!receipt) return false;
  const owner = owners.get(state);
  if (!owner || owner.requestId !== receipt.request_id || owner.socket !== state.socket) return true;
  if (owner.clientInstanceId !== state.openClientInstanceId && owner.phase !== "cancelling") cancel(state, owner);
  const scope = { ...owner, documentId: state.config.documentId };
  if ("OriginalUploadError" in frame || "OriginalUploadClosed" in frame || "OriginalUploadCommitted" in frame) {
    owners.delete(state);
    if ("OriginalUploadClosed" in frame) reply(scope, { status: "closed" }, owner.sink);
    else if ("OriginalUploadCommitted" in frame && owner.phase === "committing" && frame.OriginalUploadCommitted.length === owner.length) {
      reply(scope, { status: "committed", length: owner.length, hash: frame.OriginalUploadCommitted.hash }, owner.sink);
    } else reply(scope, { status: "failed" }, owner.sink);
    return true;
  }
  if (owner.phase === "cancelling") return true;
  if ("OriginalUploadOpened" in frame && owner.phase === "opening") {
    owner.phase = "ready";
    reply(scope, { status: "opened" }, owner.sink);
  } else if ("OriginalUploadAccepted" in frame && owner.phase === "page" && frame.OriginalUploadAccepted.next_offset === owner.expectedOffset) {
    owner.phase = "ready";
    owner.offset = owner.expectedOffset;
    reply(scope, { status: "accepted", nextOffset: owner.offset }, owner.sink);
  } else cancel(state, owner);
  return true;
}

/** 🔌️ Wakes the uploader when its exact socket disconnects. */
export function disconnectOriginalUpload(state: ArtifactState, socket: WebSocket): void {
  const owner = owners.get(state);
  if (owner?.socket !== socket) return;
  owners.delete(state);
  reply({ ...owner, documentId: state.config.documentId }, { status: "failed" }, owner.sink);
}

/** 📩️ Delivers text only from the currently owned socket through the bounded codec. */
export function originalUploadText(state: ArtifactState, socket: WebSocket, text: string): boolean {
  if (state.socket !== socket) return false;
  const frame = decodeUploadServer(text);
  return frame ? originalUploadFrame(state, frame) : false;
}
