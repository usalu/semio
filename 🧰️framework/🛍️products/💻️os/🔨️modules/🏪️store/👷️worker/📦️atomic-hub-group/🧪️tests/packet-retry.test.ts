import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import Ajv from "ajv";
import { encodeDocumentBackboneEnvelopeBatchExact, encodeServerFrame } from "@semio-tech/framework-replication";
import law from "./packet-retry.json" with { type: "json" };
import schema from "./packet-retry-schema.json" with { type: "json" };
import { deliverAtomicHubPacket } from "../🟦️.ts";
import { decodeServerAtomicDocumentPart } from "../📡️wire.ts";
import { decodeBackboneMessage } from "../../../../../../../🔨️modules/🛰️backbone/🔀️message/🟦️.ts";
import { outgoing } from "../🚿️queue/🟦️.ts";
import { newArtifactState } from "../../♻️artifact-lifecycle/🟦️.ts";
import { artifacts, setWorkerPostTestSink } from "../../🧾️document-state/🟦️.ts";
import { IndexedDbDouble } from "../../🧱️blob-cache/🧪️tests/🗄️indexeddb-double/🟦️.ts";
import { durableOutbox, OUTBOX_DATABASE_NAME, OUTBOX_STORE } from "../../📮️hub-outbox/🗄️durable/🟦️.ts";
import { bindDurableOutbox } from "../../📮️hub-outbox/🟦️.ts";

function packets(): Uint8Array[] {
  const row = { mutation_id: law.mutationId, document_id: law.document, actor: law.actor, dependencies: [], observed: null, target: [], diff: { schema: "test.diff", payload: new Uint8Array(law.payloadLength).fill(1) }, inverse: { schema: "test.diff", payload: new Uint8Array([0]) }, timestamp: { actor: 1n, physical_ms: 1n, logical: 0n }, transaction: { id: "transaction-1", tool: "draw#original-media" }, verb: null, line: null };
  const id = Buffer.from(law.editId);
  const full = Buffer.concat([Buffer.from([0x80, 0, 0x47, 0, id.length]), id, encodeDocumentBackboneEnvelopeBatchExact([row])]);
  const digest = createHash("sha256").update(full).digest();
  const frontier = encodeServerFrame({ Ack: { batch_id: 0, stages: [], frontier: { document_id: law.document, head_edit_ordinal: 1, head_edit_id: law.editId, last_commit_seq: 1, chain_hash: new Uint8Array(32) } } } as never, "command");
  return Array.from({ length: Math.ceil(full.length / 65536) }, (_, ordinal) => {
    const header = Buffer.alloc(42); header.set([0x80, 0, 0x47, 1]); header.set(digest, 4); header.writeUInt32LE(full.length, 36); header.writeUInt16LE(ordinal, 40);
    const meta = ordinal === 0 ? frontier : new Uint8Array(0), carrier = Buffer.alloc(4);
    carrier.set([0, 16]); carrier.writeUInt16LE(meta.length, 2);
    return new Uint8Array(Buffer.concat([carrier, meta, header, full.subarray(ordinal * 65536, (ordinal + 1) * 65536)]));
  });
}

test("multipart committed echo keeps durable custody after refusal and accepts a new socket replay", async () => {
  expect(new Ajv().validate(schema, law)).toBe(true);
  const messages = packets(); expect(messages.length).toBe(2);
  const local = new IndexedDbDouble(), writer = durableOutbox({ factory: local.factory }).writer({ user: "packet", document: law.document });
  const state = newArtifactState({ documentId: law.document, actor: law.actor, schema: "fixture", bindings: [] } as never, law.document, { postMessage() {} } as never, law.client);
  const envelope = { id: "local" } as never;
  const group = { editId: law.editId, rows: [envelope], parts: [] };
  let closed = 0;
  const socket = { close() { closed++; } } as unknown as WebSocket;
  const slot = { assembly: null, queue: [group], heldBytes: 0, heldMessages: 0, flight: { id: 7, socket }, retry: null, refused: false };
  const events: any[] = [];
  state.socket = socket; artifacts.set(state.runtimeKey, state); outgoing.set(state, slot); bindDurableOutbox(state, writer); setWorkerPostTestSink(value => events.push(value));
  try {
    writer.append([{ id: law.mutationId, dependencies: [], payload: {} }]); await writer.settled();
    state.exactLocalEnvelopes.set(envelope, { envelope: { mutation_id: law.mutationId }, bytes: law.bytes, messages: law.messages } as never);
    state.pendingMutations = [envelope]; state.pendingDocumentBackboneBytes = 0; state.pendingDocumentBackboneMessages = law.messages;
    expect(await deliverAtomicHubPacket(state, socket, messages[0]!)).toBe(true);
    expect(slot.queue).toEqual([group]);
    await expect(deliverAtomicHubPacket(state, socket, messages[1]!)).rejects.toThrow();
    await writer.settled();
    expect(closed).toBe(1); expect(slot.queue).toEqual([group]); expect(state.pendingMutations).toEqual([envelope]);
    expect(local.rows(OUTBOX_DATABASE_NAME, OUTBOX_STORE).map(row => row.id)).toEqual([law.mutationId]);
    expect(events.filter(value => value.event?.kind === "documentBackbone")).toEqual([]);
    expect(state.frontier).toBeNull();
    const reopened = { close() {} } as unknown as WebSocket; state.socket = reopened; state.pendingDocumentBackboneBytes = law.bytes;
    expect(await deliverAtomicHubPacket(state, reopened, messages[0]!)).toBe(true);
    expect(await deliverAtomicHubPacket(state, reopened, messages[1]!)).toBe(true);
    await writer.settled();
    expect(slot.queue).toEqual([]); expect(state.pendingMutations).toEqual([]);
    expect(local.rows(OUTBOX_DATABASE_NAME, OUTBOX_STORE)).toEqual([]);
    const published = events.filter(value => value.event?.kind === "documentBackbone");
    expect(published).toHaveLength(2);
    for (let i = 0; i < messages.length; i++) expect(decodeBackboneMessage(published[i].event.message)).toEqual({ kind: "mutations", envelopes: decodeServerAtomicDocumentPart(messages[i]!)!.part });
    expect(state.frontier?.head_edit_id).toBe(law.editId);
  } finally { artifacts.delete(state.runtimeKey); state.docAbort.abort(); setWorkerPostTestSink(null); await writer.close(); }
});
