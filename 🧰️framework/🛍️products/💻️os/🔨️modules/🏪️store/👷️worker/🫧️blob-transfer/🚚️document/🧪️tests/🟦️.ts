/** 🧪️ The worker's own outbox, hub frames and ack code with an edit that names an image, against a hub modelled over the
 * socket: blobs first, then the edit, again after `sync.blob-missing`, never withdrawn. `@noble/hashes` checks every blob. */
import { expect, test } from "bun:test";
import { blake3 } from "@noble/hashes/blake3.js";
import { IndexedDbDouble } from "../../../🧱️blob-cache/🧪️tests/🗄️indexeddb-double/🟦️.ts";
import fixture from "../../../../🔄️sync/🫧️blob-transfer/🧪️tests/🧫️fixtures/🔣️.json";

Object.assign(globalThis, { indexedDB: new IndexedDbDouble().factory });

const { decodeClientFrame } = await import("../../../../../../../../🔨️modules/📡️replication/🚪️io/💾️binary/📡️wire/🟦️.ts");
const { EncodeJob, unwrapBlob } = await import("../../../../../../../../🔨️modules/🔲️pixels/🧱️tiles/🟦️.ts");
const { browserBlobStore } = await import("../../../🧱️blob-cache/🗄️store/🟦️.ts");
const { newArtifactState } = await import("../../../♻️artifact-lifecycle/🟦️.ts");
const { setWorkerPostTestSink } = await import("../../../🧾️document-state/🟦️.ts");
const { handleHubFrame } = await import("../../../📡️hub-frames/🟦️.ts");
const { relayMutationsToHub } = await import("../../../🛰️hub-relay/🟦️.ts");
const { exactWireEnvelope, opaqueEnvelopeFromWire, toWireEnvelope } = await import("../../../🌉️wire-bridge/🟦️.ts");

const hex = (bytes: Uint8Array): string => Buffer.from(bytes).toString("hex");

test("an edit reaches the hub only after its image, also when the hub lost it once", async () => {
  const { width, height } = fixture.image;
  const pixels = new Uint8Array(width * height * 4);
  for (let y = 0; y < height; y++) for (let x = 0; x < width; x++) pixels.set([x & 255, y & 255, Math.floor(x / 128) + 5 * Math.floor(y / 128), 255], (y * width + x) * 4);
  const blobs = new Map<string, Uint8Array>(), job = new EncodeJob(width, height);
  job.step(pixels, blobs, Number.MAX_SAFE_INTEGER);
  await browserBlobStore({ factory: globalThis.indexedDB }).pin("guest:test", [...blobs].map(([hash, bytes]) => ({ hash, mediaType: "application/octet-stream", bytes })));
  const rejections: string[] = [];
  setWorkerPostTestSink((message) => {
    if (message.kind === "event" && message.event.kind === "commandOutcome") rejections.push(message.event.outcome.kind);
  });

  const config = { documentId: "document", actor: "person", schema: "fixture.schema", bindings: [{ kind: "hub", dataClass: "persistedShared", spaceId: "space", baseUrl: "http://hub.test" }] } as never;
  const state = newArtifactState(config, "hub/space/document", { postMessage: () => undefined, close: () => undefined } as never, "client");
  const held = new Map<string, Uint8Array>(), batches: number[] = [];
  let lose = true;
  const socket = { readyState: WebSocket.OPEN, close: () => undefined, send: (bytes: Uint8Array) => queueMicrotask(() => void answer(decodeClientFrame(bytes).frame)) } as unknown as WebSocket;
  const reply = (frame: unknown) => handleHubFrame(state, frame as never, null, socket);
  async function answer(frame: ReturnType<typeof decodeClientFrame>["frame"]): Promise<void> {
    if (frame === "Bye") return;
    if ("Blob" in frame) {
      const request = frame.Blob;
      if ("Query" in request) return reply({ Blob: { Missing: { request: request.Query.request, hashes: request.Query.hashes.filter((hash) => !held.has(hash)) } } });
      if ("Put" in request) {
        const raw = unwrapBlob(request.Put.encoding, request.Put.bytes, request.Put.hash);
        expect(hex(blake3(raw))).toBe(request.Put.hash);
        held.set(request.Put.hash, raw);
        return reply({ Blob: { Ack: { hash: request.Put.hash } } });
      }
      return;
    }
    if (!("Commands" in frame)) return;
    expect(held.size).toBe(blobs.size);
    batches.push(frame.Commands.batch_id);
    const refusal = { Rejected: { reason: "not uploaded", messages: Array.from(new TextEncoder().encode(JSON.stringify([{ level: "warning", code: "sync.blob-missing", message: "not uploaded", target: [] }]))) } };
    const outcome = lose ? refusal : "Accepted";
    if (lose) held.clear();
    lose = false;
    return reply({ Ack: { batch_id: frame.Commands.batch_id, stages: ["Persisted", { Applied: { outcome } }], frontier: {} } });
  }
  Object.assign(state, { executionTargetLease: { live: true, fields: () => ({ grant: { write: true }, browserActor: { kind: "none" } }), drop: () => undefined }, hubActorReady: true, actor: "hub.v1.person", currentPack: new Uint8Array(1), currentSpr: new Uint8Array(1), frontier: {}, verifiedColdPair: { assertCurrent: () => undefined, drop: () => undefined }, socket });

  const domain = { id: "e1", actor: "person", document: "document", schemaVersion: "fixture.schema", deps: [], payloadHash: "0", diff: { schemaId: "fixture.schema", payload: {} }, inverse: { targetOperation: "e1", inverseDiff: { schemaId: "fixture.schema", payload: null }, baseVersion: 0, dependencies: [], undoPolicy: "exactBaseOnly" as const } };
  const exact = { ...exactWireEnvelope(toWireEnvelope(domain, { actor: 1, physical_ms: 1, logical: 1 })), references: `${job.result!.root}:${width}x${height}` };
  const envelope = opaqueEnvelopeFromWire(exact);
  state.exactLocalEnvelopes.set(envelope, { envelope: exact, bytes: 0, messages: 0 });
  state.pendingMutations.push(envelope);
  relayMutationsToHub(state, [envelope]);
  expect(batches).toEqual([]);

  for (let turn = 0; turn < 500 && state.pendingMutations.length > 0; turn++) await new Promise((resolve) => setTimeout(resolve, 5));
  expect([batches.length, state.pendingMutations.length, state.outbox.length, held.size]).toEqual([2, 0, 0, blobs.size]);
  expect(rejections).toEqual(["accepted"]);
});
