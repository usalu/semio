import { beforeEach, describe, expect, it, vi } from "vitest";
import fixture from "../🔣️.json";

const harness = vi.hoisted(() => ({ state: null as any, sent: [] as any[], replies: [] as any[] }));
vi.mock("../../🧾️document-state/🟦️.ts", () => ({
  artifactState: () => harness.state, post: (value: unknown) => harness.replies.push(value),
}));
vi.mock("../../🛰️hub-relay/🟦️.ts", () => ({
  sendWireFrame: (_state: unknown, frame: unknown) => harness.sent.push(frame),
}));
import { disconnectOriginalUpload, originalUploadFrame, originalUploadRequest } from "../🟦️.ts";

describe("document original upload worker routing", () => {
  const { scope, bytes, hash } = fixture;
  beforeEach(() => {
    harness.sent = [];
    harness.replies = [];
    harness.state = {
      config: { documentId: scope.documentId }, openClientInstanceId: scope.clientInstanceId,
      frontier: { document_id: scope.documentId }, hubActorReady: true,
      status: { remote: { kind: "live" } }, socket: { readyState: WebSocket.OPEN },
    };
  });

  function open(): number {
    originalUploadRequest({ ...scope, kind: "original-upload-open", length: bytes.length, mediaType: "image/png" });
    const admission = harness.sent[0].OriginalUploadOpen;
    expect(admission.frontier).toBe(harness.state.frontier);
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
});
