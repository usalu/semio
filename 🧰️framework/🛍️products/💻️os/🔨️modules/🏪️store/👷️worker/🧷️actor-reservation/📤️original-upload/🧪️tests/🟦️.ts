import { beforeEach, describe, expect, it, vi } from "vitest";
import fixture from "../../../📤️original-upload/🔣️.json";
import retryCases from "./retry-cases.json";

const h = vi.hoisted(() => ({ state: null as any, sent: [] as any[], posted: [] as any[] }));
vi.mock("../../../🧾️document-state/🟦️.ts", () => ({ artifactState: () => h.state, post: (value: unknown) => h.posted.push(value) }));
vi.mock("../../../🛰️hub-relay/🟦️.ts", () => ({ sendWireFrame: (_state: unknown, frame: unknown) => h.sent.push(frame) }));
import { disconnectOriginalUpload, originalUploadFrame } from "../../../📤️original-upload/🟦️.ts";
import { ReservationOriginalUploads } from "../🟦️.ts";
import { ReservationTurnEffects } from "../../📤️turn-effects/🟦️.ts";

describe("signed actor original upload", () => {
  let uploader: ReservationOriginalUploads;
  const effect = async (tag: string, val: Record<string, unknown> = {}) => {
    const result = await uploader.handle({ tag, val: { req: 1n, ...val } } as never) as any;
    expect(result).toMatchObject({ tag: "document-original-completed", val: { req: 1n, outcome: { tag: "ok" } } });
    return result.val.outcome.val as Uint8Array;
  };
  beforeEach(() => {
    h.sent = []; h.posted = [];
    h.state = { config: { documentId: fixture.scope.documentId }, openClientInstanceId: fixture.scope.clientInstanceId, frontier: { document_id: fixture.scope.documentId, head_edit_ordinal: 0, head_edit_id: "", last_commit_seq: 0, chain_hash: Array(32).fill(0) }, hubActorReady: true, status: { remote: { kind: "live" } }, socket: { readyState: WebSocket.OPEN, send: (text: string) => h.sent.push(JSON.parse(text)) } };
    const session = { artifact: h.state, abort: new AbortController(), closed: false, child: {}, documentBindingGeneration: 1n, documentBinding: {}, documentBackboneReady: true, scope: { spaceId: fixture.scope.spaceId, documentId: fixture.scope.documentId } };
    uploader = new ReservationOriginalUploads({ session, backbone: { assertDocumentOwnerCurrent() {} } } as never);
  });
  it("allows retirement to poll and cancel only the matching upload owner", async () => {
    const pending = await effect("document-original-upload-open", { documentId: fixture.scope.documentId, length: fixture.bytes.length, mediaType: "image/png" });
    const owner = new DataView(pending.buffer, pending.byteOffset).getBigUint64(1, true);
    const wrong = await uploader.handle({ tag: "document-original-upload-cancel", val: { req: 2n, owner: owner + 1n } } as never, true) as any;
    expect([...wrong.val.outcome.val]).toEqual([5, 5]);
    await expect(uploader.handle({ tag: "document-original-upload-page", val: { req: 3n, owner, offset: 0, bytes: Uint8Array.of(1) } } as never, true)).rejects.toThrow("signed-original-upload.retirement-refused");
    const cancel = await uploader.handle({ tag: "document-original-upload-cancel", val: { req: 4n, owner } } as never, true) as any;
    expect(cancel).toMatchObject({ tag: "document-original-completed", val: { req: 4n } });
    expect(h.sent.at(-1).OriginalUploadCancel).toBeDefined();
  });
  it("routes retirement polling to the original completion lane", async () => {
    const pending = await effect("document-original-upload-open", { documentId: fixture.scope.documentId, length: fixture.bytes.length, mediaType: "image/png" });
    const owner = new DataView(pending.buffer, pending.byteOffset).getBigUint64(1, true);
    const router = new ReservationTurnEffects({ session: { localEffectTail: Promise.resolve(), localEffectFailure: null }, uploads: uploader } as never);
    const routed = await router.routeTurnEffects({ status: { tag: "idle" }, effects: [{ tag: "document-original-upload-poll", val: { req: 9n, owner } }] } as never, "ordinary", undefined, true);
    expect(routed.acknowledgements).toMatchObject([{ tag: "document-original-completed", val: { req: 9n, outcome: { tag: "ok" } } }]);
  });
  it("wakes an awaiting signed guest with failure on the matching socket loss", async () => {
    const pending = await effect("document-original-upload-open", { documentId: fixture.scope.documentId, length: fixture.bytes.length, mediaType: "image/png" });
    expect(pending[0]).toBe(0);
    const owner = new DataView(pending.buffer, pending.byteOffset).getBigUint64(1, true);
    const waiting = effect("document-original-upload-poll", { owner });
    await Promise.resolve();
    disconnectOriginalUpload(h.state, h.state.socket);
    expect([...await waiting]).toEqual([5, 2]);
    expect(h.posted).toEqual([]);
  });
  it("retries from zero after disconnect without reusing stale upload progress", async () => {
    const first = await effect("document-original-upload-open", { documentId: fixture.scope.documentId, length: fixture.bytes.length, mediaType: "image/png" });
    const owner = new DataView(first.buffer, first.byteOffset).getBigUint64(1, true), request_id = h.sent.at(-1).OriginalUploadOpen.request_id;
    originalUploadFrame(h.state, { OriginalUploadOpened: { request_id } });
    expect((await effect("document-original-upload-poll", { owner }))[0]).toBe(retryCases.opened);
    const bytes = Uint8Array.from(fixture.bytes);
    await effect("document-original-upload-page", { owner, offset: 0, bytes: bytes.subarray(0, 1) });
    originalUploadFrame(h.state, { OriginalUploadAccepted: { request_id, next_offset: 1 } });
    expect((await effect("document-original-upload-poll", { owner }))[0]).toBe(retryCases.accepted);
    disconnectOriginalUpload(h.state, h.state.socket);
    expect([...await effect("document-original-upload-poll", { owner })]).toEqual(retryCases.failed);
    h.state.socket = { readyState: WebSocket.OPEN, send: (text: string) => h.sent.push(JSON.parse(text)) };
    const second = await effect("document-original-upload-open", { documentId: fixture.scope.documentId, length: bytes.length, mediaType: "image/png" });
    const next = new DataView(second.buffer, second.byteOffset).getBigUint64(1, true), next_id = h.sent.at(-1).OriginalUploadOpen.request_id;
    expect(next).not.toBe(owner); expect(next_id).not.toBe(request_id);
    originalUploadFrame(h.state, { OriginalUploadAccepted: { request_id, next_offset: 1 } });
    originalUploadFrame(h.state, { OriginalUploadOpened: { request_id: next_id } });
    expect((await effect("document-original-upload-poll", { owner: next }))[0]).toBe(retryCases.opened);
    await effect("document-original-upload-page", { owner: next, offset: 0, bytes });
    expect(h.sent.at(-1).OriginalUploadPage.offset).toBe(retryCases.retryOffset);
    originalUploadFrame(h.state, { OriginalUploadAccepted: { request_id: next_id, next_offset: bytes.length } });
    expect((await effect("document-original-upload-poll", { owner: next }))[0]).toBe(retryCases.accepted);
    await effect("document-original-upload-commit", { owner: next });
    const hash = Array(32).fill(7);
    originalUploadFrame(h.state, { OriginalUploadCommitted: { request_id: next_id, length: bytes.length, hash } });
    expect((await effect("document-original-upload-poll", { owner: next }))[0]).toBe(retryCases.committed);
  });
});
