import { expect, it, vi } from "vitest";
import { decodeBackboneWorkerRequest, encodeBackboneWorkerResponse } from "@semio-tech/framework/backbone";
const h = vi.hoisted(() => ({ state: null as any, sent: [] as any[], deliver: (_value: unknown) => {} }));
vi.mock("../../../../../../../🏪️store/👷️worker/🧾️document-state/🟦️.ts", () => ({ artifactState: () => h.state, post: (value: unknown) => h.deliver(value) }));
import { canvasOriginalFrame, canvasOriginalRequest } from "../../../../../../../🏪️store/👷️worker/🖼️canvas-original/🟦️.ts";
import { workerCanvasOriginalPort } from "../🟦️.ts";

it("keeps an actual Store-to-React Pack-wire open alive only on Hub progress", async () => {
  vi.useFakeTimers();
  try {
    h.sent = [];
    h.state = { config: { documentId: "doc" }, openClientInstanceId: "client", frontier: { document_id: "doc", head_edit_ordinal: 0, head_edit_id: "", last_commit_seq: 0, chain_hash: Array(32).fill(0) }, hubActorReady: true, status: { remote: { kind: "live" } }, socket: { readyState: WebSocket.OPEN, send: (text: string) => h.sent.push(JSON.parse(text)), close: () => {} } };
    class WorkerFixture extends EventTarget { postMessage(value: any) { canvasOriginalRequest(decodeBackboneWorkerRequest(value.wire) as never); } }
    const worker = new WorkerFixture(); h.deliver = value => worker.dispatchEvent(new MessageEvent("message", { data: { wire: encodeBackboneWorkerResponse(value as never) } }));
    const port = workerCanvasOriginalPort(worker as never, { documentId: "doc", spaceId: "space", clientInstanceId: "client" }, () => true), signal = new AbortController().signal;
    const opening = port.open({ linkId: "image", hash: "blake3:" + "a".repeat(64) }, signal); await Promise.resolve();
    const request_id = h.sent[0].OriginalOpen.request_id;
    await vi.advanceTimersByTimeAsync(20000); canvasOriginalFrame(h.state, { OriginalProgress: { request_id, verified_bytes: 1, total_bytes: 3 } });
    await vi.advanceTimersByTimeAsync(20000); canvasOriginalFrame(h.state, { OriginalProgress: { request_id, verified_bytes: 2, total_bytes: 3 } });
    await vi.advanceTimersByTimeAsync(20000); canvasOriginalFrame(h.state, { OriginalOpened: { request_id, length: 3, hash: Array(32).fill(170) } });
    const source = await opening;
    expect(h.sent.map(row => Object.keys(row)[0])).toEqual(["OriginalOpen"]);
    source.cancel(); canvasOriginalFrame(h.state, { OriginalClosed: { request_id } });
  } finally { vi.useRealTimers(); }
});
