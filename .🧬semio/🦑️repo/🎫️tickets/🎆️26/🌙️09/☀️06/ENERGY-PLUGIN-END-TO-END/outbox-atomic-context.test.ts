import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { encodeDocumentBackboneEnvelopeBatchExact } from "@semio-tech/framework-replication";
import { encodeBackboneMessage } from "../../../../../../../🧰️framework/🔨️modules/🛰️backbone/🔀️message/🟦️.ts";
import { newArtifactState } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/♻️artifact-lifecycle/🟦️.ts";
import { artifacts, setWorkerPostTestSink } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧾️document-state/🟦️.ts";
import { bindDurableOutbox, flushMutationsToHubIfReady } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/📮️hub-outbox/🟦️.ts";
import { outgoing } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/📦️atomic-hub-group/🚿️queue/🟦️.ts";
import { AtomicContextOwner } from "./outbox-atomic-context.ts";
import { encodeCorrelatedSend, decodeCorrelatedSend } from "./outbox-correlated-wire.ts";

const actor = `hub.v1.${"a".repeat(64)}`, client = "00000000-0000-4000-8000-000000000001";
const id = (n: number) => `00000000-0000-4000-8000-${String(n).padStart(12, "0")}`;
function parts(documentId: string): Uint8Array[] {
  const row = { mutation_id: `${documentId}-edit#0`, document_id: documentId, actor, dependencies: [], observed: null, target: [], diff: { schema: "test.diff", payload: new Uint8Array(70000).fill(1) }, inverse: { schema: "test.diff", payload: new Uint8Array([0]) }, timestamp: { actor: 1n, physical_ms: 1n, logical: 0n }, transaction: { id: "transaction-1", tool: "draw#original-media" }, verb: null, line: null };
  const edit = Buffer.from(`atomic-${documentId}`), full = Buffer.concat([Buffer.from([0x80, 0, 0x47, 0, edit.length]), edit, encodeDocumentBackboneEnvelopeBatchExact([row])]);
  const digest = createHash("sha256").update(full).digest();
  return Array.from({ length: Math.ceil(full.length / 65536) }, (_, ordinal) => { const header = Buffer.alloc(42); header.set([0x80, 0, 0x47, 1]); header.set(digest, 4); header.writeUInt32LE(full.length, 36); header.writeUInt16LE(ordinal, 40); return new Uint8Array(Buffer.concat([header, full.subarray(ordinal * 65536, (ordinal + 1) * 65536)])); });
}
function document(documentId: string) {
  const hub = { kind: "hub", dataClass: "persistedShared", baseUrl: "http://127.0.0.1:1", spaceId: "space" };
  const state = newArtifactState({ documentId, schema: "test.document", actor, bindings: [hub], watchExternal: false } as never, `space/${documentId}`, new BroadcastChannel(`atomic-context-${documentId}`), client);
  artifacts.set(state.runtimeKey, state);
  Object.assign(state, { actor, hubActorReady: true, currentPack: new Uint8Array(1), currentSpr: new Uint8Array(1), verifiedColdPair: { assertCurrent() {} }, frontier: { document_id: documentId, head_edit_ordinal: 0, head_edit_id: "", last_commit_seq: 0, chain_hash: Array(32).fill(0) }, executionTargetLease: { live: true, fields: () => ({ grant: { write: true } }) } });
  const stored = new Set<string>();
  bindDurableOutbox(state, { append: (records: readonly { id: string }[]) => records.forEach(row => stored.add(row.id)), remove: (ids: readonly string[]) => ids.forEach(id => stored.delete(id)) } as never);
  const socket = { readyState: WebSocket.OPEN, send() {}, close() {} } as unknown as WebSocket;
  return { state, owner: new AtomicContextOwner(state), stored, socket, close: () => { artifacts.delete(state.runtimeKey); state.channel.close(); } };
}
function send(documentId: string, part: Uint8Array, requestId: string) {
  return decodeCorrelatedSend(encodeCorrelatedSend({ kind: "send", documentId, clientInstanceId: client, spaceId: "space", requestId, message: { kind: "documentBackbone", message: encodeBackboneMessage({ kind: "mutations", envelopes: part }) } }));
}

test("two concurrent real atomic owners retain their own part IDs through reversed durable acknowledgements", async () => {
  setWorkerPostTestSink(() => {});
  const a = document("doc-a"), b = document("doc-b"), ap = parts("doc-a"), bp = parts("doc-b");
  try {
    expect([ap.length, bp.length]).toEqual([2, 2]);
    const firstA = a.owner.receive(send("doc-a", ap[0]!, id(11)));
    const firstB = b.owner.receive(send("doc-b", bp[0]!, id(21)));
    await expect(a.owner.receive(send("doc-a", ap[1]!, id(12)))).rejects.toThrow();
    await Promise.all([firstA, firstB]);
    await expect(a.owner.receive({ ...send("doc-a", ap[1]!, id(12)), spaceId: "wrong" })).rejects.toThrow();
    expect([a.stored.size, b.stored.size]).toEqual([0, 0]);
    await Promise.all([a.owner.receive(send("doc-a", ap[1]!, id(12))), b.owner.receive(send("doc-b", bp[1]!, id(22)))]);
    expect([a.stored.size, b.stored.size]).toEqual([1, 1]);
    a.state.socket = a.socket; b.state.socket = b.socket;
    flushMutationsToHubIfReady(a.state); flushMutationsToHubIfReady(b.state);
    const aid = outgoing.get(a.state)!.flight!.id, bid = outgoing.get(b.state)!.flight!.id;
    const applied = [{ Applied: { outcome: "Accepted" } }] as never;
    expect(a.owner.acknowledge(aid, applied)).toEqual([]);
    expect(b.owner.acknowledge(bid + 1, applied)).toEqual([]);
    const persisted = ["Persisted", { Applied: { outcome: "Accepted" } }] as never;
    expect(b.owner.acknowledge(bid, persisted)).toEqual([id(21), id(22)]);
    expect([a.stored.size, b.stored.size]).toEqual([1, 0]);
    expect(a.owner.acknowledge(aid, persisted)).toEqual([id(11), id(12)]);
    expect([a.stored.size, b.stored.size]).toEqual([0, 0]);
    expect(a.owner.acknowledge(aid, persisted)).toEqual([]);
  } finally { a.close(); b.close(); setWorkerPostTestSink(null); }
});


test("the sealed edit has both request IDs before its final socket send can synchronously acknowledge it", async () => {
  setWorkerPostTestSink(() => {});
  const a = document("doc-immediate"), physical = parts("doc-immediate");
  const receipts: string[][] = []; let sent = 0;
  const socket = { readyState: WebSocket.OPEN, close() {}, send() {
    sent++;
    if (sent === physical.length) {
      const flight = outgoing.get(a.state)!.flight!;
      receipts.push([...a.owner.acknowledge(flight.id, ["Persisted", { Applied: { outcome: "Accepted" } }] as never)]);
    }
  } } as unknown as WebSocket;
  a.state.socket = socket;
  try {
    expect(physical.length).toBe(2);
    await a.owner.receive(send("doc-immediate", physical[0]!, id(31)));
    expect(sent).toBe(0);
    await a.owner.receive(send("doc-immediate", physical[1]!, id(32)));
    expect(sent).toBe(2);
    expect(receipts).toEqual([[id(31), id(32)]]);
    expect([a.stored.size, a.state.pendingMutations.length, outgoing.get(a.state)!.queue.length]).toEqual([0, 0, 0]);
  } finally { a.close(); setWorkerPostTestSink(null); }
});
