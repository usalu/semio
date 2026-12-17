import { beforeEach, describe, expect, it, vi } from "vitest";
import fixture from "../🔣️.json";

const harness = vi.hoisted(() => ({ state: null as any, sent: [] as any[], replies: [] as any[] }));
vi.mock("../../🧾️document-state/🟦️.ts", () => ({
  artifactState: () => harness.state, post: (value: unknown) => harness.replies.push(value),
}));
vi.mock("../../🛰️hub-relay/🟦️.ts", () => ({
  sendWireFrame: (_state: unknown, frame: unknown) => harness.sent.push(frame),
}));
import { disconnectOriginalUpload, originalUploadFrame, originalUploadRequest, originalUploadText } from "../🟦️.ts";

describe("document original upload worker routing", () => {
  const { scope, bytes, hash } = fixture;
  beforeEach(() => {
    harness.sent = [];
    harness.replies = [];
    harness.state = {
      config: { documentId: scope.documentId }, openClientInstanceId: scope.clientInstanceId,
      frontier: { document_id: scope.documentId, head_edit_ordinal: 0, head_edit_id: "", last_commit_seq: 0, chain_hash: Array(32).fill(0) }, hubActorReady: true,
      status: { remote: { kind: "live" } }, socket: { readyState: WebSocket.OPEN, send: (text: string) => harness.sent.push(JSON.parse(text)) },
    };
  });

  function open(): number {
    originalUploadRequest({ ...scope, kind: "original-upload-open", length: bytes.length, mediaType: "image/png" });
    const admission = harness.sent[0].OriginalUploadOpen;
    expect(admission.frontier).toEqual(harness.state.frontier);
    return admission.request_id;
  }

  it("publishes only the matching committed receipt", () => {
    originalUploadRequest({ ...scope, clientInstanceId: "foreign", kind: "original-upload-open", length: bytes.length, mediaType: "image/png" });
    expect(harness.sent).toEqual([]);
    expect(harness.replies.at(-1).status).toBe("failed");
    const request_id = open();
    originalUploadFrame(harness.state, { OriginalUploadOpened: { request_id } });
    originalUploadRequest({ ...scope, kind: "original-upload-page", offset: 0, bytes });
    originalUploadFrame(harness.state, { OriginalUploadAccepted: { request_id, next_offset: bytes.length } });
    originalUploadRequest({ ...scope, kind: "original-upload-commit" });
    originalUploadFrame(harness.state, { OriginalUploadCommitted: { request_id: request_id + 1, hash, length: bytes.length } });
    expect(harness.replies.at(-1).status).toBe("accepted");
    originalUploadFrame(harness.state, { OriginalUploadCommitted: { request_id, hash, length: bytes.length } });
    expect(harness.replies.at(-1)).toMatchObject({ status: "committed", hash });
  });

  it("cancels the exact owner on an invalid offset and retires it only at close", () => {
    const request_id = open();
    originalUploadFrame(harness.state, { OriginalUploadOpened: { request_id } });
    originalUploadRequest({ ...scope, kind: "original-upload-page", offset: 1, bytes });
    expect(harness.sent.at(-1)).toEqual({ OriginalUploadCancel: { request_id } });
    expect(harness.replies.at(-1).status).toBe("opened");
    originalUploadFrame(harness.state, { OriginalUploadClosed: { request_id } });
    expect(harness.replies.at(-1).status).toBe("closed");
  });

  it("fails the pending owner when its socket disconnects", () => {
    open();
    disconnectOriginalUpload(harness.state, harness.state.socket);
    expect(harness.replies.at(-1).status).toBe("failed");
  });
  it("routes only matching text receipts from its controlled socket", () => {
    const request_id = open(), socket = harness.state.socket;
    expect(originalUploadText(harness.state, { readyState: WebSocket.OPEN } as WebSocket, JSON.stringify({OriginalUploadOpened:{request_id}}))).toBe(false);
    expect(originalUploadText(harness.state, socket, JSON.stringify({OriginalUploadOpened:{request_id:request_id+1}}))).toBe(true);
    expect(harness.replies).toEqual([]);
    expect(originalUploadText(harness.state, socket, JSON.stringify({OriginalUploadOpened:{request_id}}))).toBe(true);
    expect(harness.replies.at(-1).status).toBe("opened");
    disconnectOriginalUpload(harness.state, socket);
    expect(harness.replies.at(-1).status).toBe("failed");
  });

});
