/** 🏠️ LAW: an operation too large to be shared stays with its author — saved, counted, restored after a reload — while
 * everything others can receive still reaches the hub. Run against the worker's own port, outbox and restore code.
 * @see ../../🟦️.ts */
import { afterAll, beforeAll, expect, test } from "bun:test";
import { decodeDocumentBackboneEnvelopeBatchExact, decodeLocalDocumentBackboneBatch, encodeDocumentBackboneEnvelopeBatchExact, DOCUMENT_BACKBONE_OPERATION_MAXIMUM_PAYLOAD_BYTES } from "@semio-tech/framework-replication";
import { decodeBackboneMessage, encodeBackboneMessage } from "../../../../../../../../🔨️modules/🛰️backbone/🔀️message/🟦️.ts";
import { IndexedDbDouble } from "../../../🧱️blob-cache/🧪️tests/🗄️indexeddb-double/🟦️.ts";
import { handleLocalMsg } from "../../../♻️artifact-lifecycle/🟦️.ts";
import { setWorkerPostTestSink, type ArtifactState } from "../../../🧾️document-state/🟦️.ts";
import { emitLocalOnly } from "../../../🌉️wire-bridge/🟦️.ts";
import { notSharedTextV1 } from "../../../../../📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/💾️saved-state/🟦️.ts";
import { restoreHubOutbox } from "../../🔁️restore/🟦️.ts";
import { authorityBody, openTab, signIn, type Tab } from "../🧰️harness/🟦️.ts";
import fixture from "../../../../🔄️sync/🧪️tests/🧫️fixtures/🧫️local-only-operation/🔣️.json";

const held = new Set<string>();
const locks = {
  async request(name: string, body: () => Promise<unknown>) {
    held.add(name);
    try {
      return await body();
    } finally {
      held.delete(name);
    }
  },
  async query() {
    return { held: [...held].map((name) => ({ name })) };
  },
};
const double = new IndexedDbDouble();
const original = { fetch: globalThis.fetch, indexedDB: globalThis.indexedDB, locks: navigator.locks };
beforeAll(() => {
  globalThis.indexedDB = { open: (name: string, version: number) => double.factory.open(name, version) } as IDBFactory;
  Object.defineProperty(navigator, "locks", { configurable: true, value: locks });
  globalThis.fetch = (async () => new Response(authorityBody("author"))) as unknown as typeof fetch;
  signIn();
});
afterAll(() => {
  setWorkerPostTestSink(null);
  globalThis.fetch = original.fetch;
  globalThis.indexedDB = original.indexedDB;
  Object.defineProperty(navigator, "locks", { configurable: true, value: original.locks });
});

const row = (edit: (typeof fixture.edits)[number]) => ({ mutation_id: edit.id, document_id: "document", actor: "hub.v1.person", dependencies: edit.dependencies as string[], observed: null, target: [], diff: { schema: "fixture.schema", payload: new Uint8Array(edit.payloadBytes).fill(7) }, inverse: { schema: "fixture.schema", payload: new Uint8Array() }, timestamp: { actor: 1n, physical_ms: 1n, logical: 0n }, transaction: null, verb: null, line: null });
const author = (state: ArtifactState, edit: (typeof fixture.edits)[number]) => handleLocalMsg(state, { kind: "documentBackbone", message: encodeBackboneMessage({ kind: "mutations", envelopes: encodeDocumentBackboneEnvelopeBatchExact([row(edit)]) }) });
const turn = () => new Promise((resolve) => setTimeout(resolve, 20));
const shared = fixture.edits.filter((edit) => edit.shared).map((edit) => edit.id);
const kept = fixture.edits.filter((edit) => !edit.shared).map((edit) => edit.id);

async function drain(tab: Tab): Promise<string[]> {
  const received: string[] = [];
  while (tab.inFlight().length > 0) {
    received.push(...tab.inFlight().map((operation) => operation.id));
    await tab.acknowledge();
    await tab.settled();
    await turn();
  }
  return received;
}

test("the limit is the one the hub enforces", () => {
  expect(DOCUMENT_BACKBONE_OPERATION_MAXIMUM_PAYLOAD_BYTES).toBe(fixture.operationMaximumPayloadBytes);
  for (const edit of fixture.edits.filter((entry) => entry.dependencies.length === 0)) {
    const batch = encodeDocumentBackboneEnvelopeBatchExact([row(edit)]);
    if (edit.shared) expect(decodeDocumentBackboneEnvelopeBatchExact(batch)).toHaveLength(1);
    else expect(() => decodeDocumentBackboneEnvelopeBatchExact(batch)).toThrow("payload-bytes");
    expect(decodeLocalDocumentBackboneBatch(batch)[0]!.diff.payload).toHaveLength(edit.payloadBytes);
  }
});

test("others receive every edit but the oversized one, and the author keeps it across a reload", async () => {
  const first = openTab();
  await first.online();
  for (const edit of fixture.edits) await author(first.state, edit);
  await first.settled();
  await turn();

  expect(await drain(first)).toEqual(shared);
  expect([...first.state.localOnly.keys()]).toEqual(kept);
  expect(first.state.status.localOnly).toBe(kept.length);
  expect(first.state.pendingMutations).toHaveLength(0);
  expect(first.state.pendingDocumentBackboneBytes).toBe(0);
  expect(notSharedTextV1(first.state.status, "en")).toBe("This image is too large to be shared, it is only saved here.");
  expect(notSharedTextV1(first.state.status, "de")).toBe("Dieses Bild ist zu groß, um geteilt zu werden, es ist nur hier gespeichert.");
  expect(double.rows("semio-outbox", "entries").map((entry) => entry.id)).toEqual(kept);
  await first.close();

  const second = openTab();
  const delivered: string[] = [];
  setWorkerPostTestSink((message) => {
    if (message.kind !== "event" || message.event.kind !== "documentBackbone") return;
    const decoded = decodeBackboneMessage(message.event.message);
    if (decoded.kind === "mutations") delivered.push(...decodeLocalDocumentBackboneBatch(decoded.envelopes).map((envelope) => envelope.mutation_id));
  });
  await second.online();
  await second.settled();

  expect([...second.state.localOnly.keys()]).toEqual(kept);
  expect(second.state.status.localOnly).toBe(kept.length);
  expect(second.inFlight()).toEqual([]);
  expect(second.state.outbox).toHaveLength(0);
  emitLocalOnly(second.state);
  expect(delivered).toEqual(kept);
  await second.close();

  delivered.length = 0;
  const third = openTab();
  setWorkerPostTestSink((message) => {
    if (message.kind !== "event" || message.event.kind !== "documentBackbone") return;
    const decoded = decodeBackboneMessage(message.event.message);
    if (decoded.kind === "mutations") delivered.push(...decodeLocalDocumentBackboneBatch(decoded.envelopes).map((envelope) => envelope.mutation_id));
  });
  await restoreHubOutbox(third.state, false);
  expect(delivered).toEqual(kept);
  await third.close();
});

test("a batch is one edit: with one oversized operation none of it is sent", async () => {
  const tab = openTab();
  await tab.online();
  const [small, large] = [fixture.edits.find((edit) => edit.shared)!, fixture.edits.find((edit) => !edit.shared)!];
  const batch = [{ ...small, id: "batch-small" }, { ...large, id: "batch-large" }];
  await handleLocalMsg(tab.state, { kind: "documentBackbone", message: encodeBackboneMessage({ kind: "mutations", envelopes: encodeDocumentBackboneEnvelopeBatchExact(batch.map(row)) }) });
  await tab.settled();
  await turn();

  expect(tab.inFlight()).toEqual([]);
  expect([...tab.state.localOnly.keys()].slice(-2)).toEqual(["batch-small", "batch-large"]);
  expect(tab.state.pendingDocumentBackboneBytes).toBe(0);
  expect(tab.state.pendingDocumentBackboneMessages).toBe(0);
  await tab.close();
});
