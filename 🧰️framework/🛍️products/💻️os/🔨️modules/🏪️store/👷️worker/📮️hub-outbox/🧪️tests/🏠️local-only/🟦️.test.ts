/** 🏠️ LAW: writer and readers hold one operation limit, the per-edit limit: an edit far above the former 256 KiB bound, an
 * imported image among them, is encoded, decoded by a peer's reader and sent to the hub. Run against the worker's own port
 * and outbox code.
 * @see ../../🟦️.ts */
import { afterAll, beforeAll, expect, test } from "bun:test";
import { decodeDocumentBackboneEnvelopeBatchExact, decodeLocalDocumentBackboneBatch, encodeDocumentBackboneEnvelopeBatchExact, DOCUMENT_BACKBONE_OPERATION_MAXIMUM_PAYLOAD_BYTES } from "@semio-tech/framework-replication";
import { encodeBackboneMessage } from "../../../../../../../../🔨️modules/🛰️backbone/🔀️message/🟦️.ts";
import { IndexedDbDouble } from "../../../🧱️blob-cache/🧪️tests/🗄️indexeddb-double/🟦️.ts";
import { handleLocalMsg } from "../../../♻️artifact-lifecycle/🟦️.ts";
import { setWorkerPostTestSink, type ArtifactState } from "../../../🧾️document-state/🟦️.ts";
import { bindHubPayloadTransportV1 } from "../../../🫥️payload-transfer/🚚️document/🟦️.ts";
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
/** 🛰️ The space's blob routes, which the worker binds at start: a payload too large for the batch is stored there first. */
const blobs = new Map<string, number>(), refusedBatches: unknown[] = [];
bindHubPayloadTransportV1({
  request: async (_, path, init) => {
    const held = blobs.has(path);
    if (init.method === "PUT") blobs.set(path, (init.body as Uint8Array).byteLength);
    return { ok: init.method === "PUT" || held, status: init.method === "PUT" || held ? 200 : 404 };
  },
  reject: (_, __, error) => void refusedBatches.push(error),
});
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

const documentId = "large-operation-document";
const row = (edit: (typeof fixture.edits)[number]) => ({ mutation_id: edit.id, document_id: documentId, actor: "hub.v1.person", dependencies: edit.dependencies as string[], observed: null, target: [], diff: { schema: "fixture.schema", payload: new Uint8Array(edit.payloadBytes).fill(7) }, inverse: { schema: "fixture.schema", payload: new Uint8Array() }, timestamp: { actor: 1n, physical_ms: 1n, logical: 0n }, transaction: null, verb: null, line: null });
const author = (state: ArtifactState, edit: (typeof fixture.edits)[number]) => handleLocalMsg(state, { kind: "documentBackbone", message: encodeBackboneMessage({ kind: "mutations", envelopes: encodeDocumentBackboneEnvelopeBatchExact([row(edit)]) }) });
const turn = () => new Promise((resolve) => setTimeout(resolve, 20));
const everyEdit = fixture.edits.map((edit) => edit.id);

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

test("writer and readers hold the same limit", () => {
  expect(DOCUMENT_BACKBONE_OPERATION_MAXIMUM_PAYLOAD_BYTES).toBe(fixture.operationMaximumPayloadBytes);
  for (const edit of fixture.edits.filter((entry) => entry.dependencies.length === 0)) {
    const batch = encodeDocumentBackboneEnvelopeBatchExact([row(edit)]);
    expect(decodeDocumentBackboneEnvelopeBatchExact(batch)[0]!.diff.payload).toHaveLength(edit.payloadBytes);
    expect(decodeLocalDocumentBackboneBatch(batch)[0]!.diff.payload).toHaveLength(edit.payloadBytes);
  }
});

test("others receive every edit, the imported image among them, and nothing is withheld", async () => {
  const tab = openTab(documentId);
  try {
    await tab.online();
    for (const edit of fixture.edits) await author(tab.state, edit);
    await tab.settled();
    await turn();

    expect(await drain(tab)).toEqual(everyEdit);
    expect(blobs.size).toBeGreaterThan(0);
    expect(refusedBatches).toEqual([]);
    expect([...tab.state.localOnly.keys()]).toEqual([]);
    expect(tab.state.pendingMutations).toHaveLength(0);
    expect(tab.state.pendingDocumentBackboneBytes).toBe(0);
  } finally { await tab.close(); }
});
