import { expect, it, vi } from "vitest";
const h = vi.hoisted(() => ({ state: null as any, sent: [] as any[], deliver: (_value: unknown) => {} }));
vi.mock("@semio-tech/framework/backbone", () => ({ encodeBackboneWorkerRequest: (value: unknown) => value, decodeBackboneWorkerResponse: (value: unknown) => value }));
vi.mock("../../../../../../../🏪️store/👷️worker/🧾️document-state/🟦️.ts", () => ({ artifactState: () => h.state, post: (value: unknown) => h.deliver(value) }));
import { canvasOriginalFrame, canvasOriginalRequest } from "../../../../../../../🏪️store/👷️worker/🖼️canvas-original/🟦️.ts";
import { workerCanvasOriginalPort } from "../🟦️.ts";

it("keeps the actual Store owner and React port serialized through failed-read retirement", async () => {
  h.sent = [];
  h.state = { config: { documentId: "doc" }, openClientInstanceId: "client", frontier: { document_id: "doc", head_edit_ordinal: 0, head_edit_id: "", last_commit_seq: 0, chain_hash: Array(32).fill(0) }, hubActorReady: true, status: { remote: { kind: "live" } }, socket: { readyState: WebSocket.OPEN, send: (text: string) => h.sent.push(JSON.parse(text)), close: () => {} } };
  class WorkerFixture extends EventTarget { postMessage(value: any) { canvasOriginalRequest(value.wire); } }
  const worker = new WorkerFixture(); h.deliver = value => worker.dispatchEvent(new MessageEvent("message", { data: value }));
  const port = workerCanvasOriginalPort(worker as never, { documentId: "doc", spaceId: "space", clientInstanceId: "client" }, () => true), signal = new AbortController().signal;
  const first = port.open({ linkId: "image", hash: "blake3:" + "a".repeat(64) }, signal); await Promise.resolve();
  const request_id = h.sent[0].OriginalOpen.request_id;
  canvasOriginalFrame(h.state, { OriginalOpened: { request_id, length: 3, hash: Array(32).fill(170) } });
  const source = await first;
  const page = source.read(-1, 1, signal), failed = expect(page).rejects.toThrow("unavailable");
  const next = port.open({ linkId: "image-2", hash: "blake3:" + "a".repeat(64) }, signal);
  await Promise.resolve(); await Promise.resolve();
  expect(h.sent.map(row => Object.keys(row)[0])).toEqual(["OriginalOpen", "OriginalCancel"]);
  canvasOriginalFrame(h.state, { OriginalClosed: { request_id } }); await failed;
  await vi.waitFor(() => expect(h.sent.filter(row => row.OriginalOpen)).toHaveLength(2));
  const secondId = h.sent.at(-1).OriginalOpen.request_id;
  canvasOriginalFrame(h.state, { OriginalOpened: { request_id: secondId, length: 3, hash: Array(32).fill(170) } });
  const second = await next; second.cancel(); canvasOriginalFrame(h.state, { OriginalClosed: { request_id: secondId } });
});
