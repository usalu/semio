/** 🪪️ LAW: two library entries that carry one document id (a copy) share nothing between the tabs of a machine: not the peer
 * channel and not the durable outbox of unstored edits. Run through the worker's own open, edit and restore code.
 * @see ../../../🚪️artifact-open/🟦️.ts */
import { afterAll, beforeAll, expect, test } from "bun:test";
import { encodeDocumentBackboneEnvelopeBatchExact } from "@semio-tech/framework-replication";
import { encodeBackboneMessage } from "../../../../../../../../🔨️modules/🛰️backbone/🔀️message/🟦️.ts";
import { IndexedDbDouble } from "../../../🧱️blob-cache/🧪️tests/🗄️indexeddb-double/🟦️.ts";
import { handleLocalMsg, newArtifactState } from "../../../♻️artifact-lifecycle/🟦️.ts";
import { artifacts, setWorkerPostTestSink, type ArtifactState } from "../../../🧾️document-state/🟦️.ts";
import { documentRuntimeKeyForConfig } from "../../../🧩️actor-wire-helpers/🟦️.ts";
import { documentSharingKeyV1 } from "../../../🪪️sharing-key/🟦️.ts";
import { OUTBOX_DATABASE_NAME, OUTBOX_STORE } from "../../🗄️durable/🟦️.ts";
import { restoreFolderOutbox } from "../../🔁️restore/🟦️.ts";

const held = new Set<string>();
const locks = {
  async request<T>(name: string, options: LockOptions | LockGrantedCallback<T>, callback?: LockGrantedCallback<T>): Promise<T> {
    const body = typeof options === "function" ? options : callback!;
    if (held.has(name)) {
      if (typeof options !== "function" && options.ifAvailable) return body(null);
      throw new Error("unexpected blocking lock request");
    }
    held.add(name);
    try {
      return await body({ name, mode: "exclusive" });
    } finally {
      held.delete(name);
    }
  },
  async query() {
    return { held: [...held].map((name) => ({ name, mode: "exclusive" as const, clientId: "test" })) };
  },
};
const double = new IndexedDbDouble();
const original = { indexedDB: globalThis.indexedDB, locks: navigator.locks };
beforeAll(() => {
  globalThis.indexedDB = { open: (name: string, version: number) => double.factory.open(name, version) } as IDBFactory;
  Object.defineProperty(navigator, "locks", { configurable: true, value: locks });
  setWorkerPostTestSink(() => {});
});
afterAll(() => {
  setWorkerPostTestSink(null);
  globalThis.indexedDB = original.indexedDB;
  Object.defineProperty(navigator, "locks", { configurable: true, value: original.locks });
});

const documentId = "one-document-in-two-entries";
const turn = () => new Promise((resolve) => setTimeout(resolve, 60));
/** 🗂️ One tab showing `entry`, built from the worker's own state, sharing key and outbox restore. */
async function open(entry: string): Promise<ArtifactState> {
  const config = { documentId, actor: "local", bindings: [{ kind: "browser", dataClass: "persistedLocalOnly", key: entry }] } as never;
  const runtimeKey = documentRuntimeKeyForConfig(config);
  const state = newArtifactState(config, runtimeKey, new BroadcastChannel(`semio-doc-${documentSharingKeyV1((config as { bindings: never[] }).bindings, runtimeKey)}`), crypto.randomUUID());
  artifacts.set(runtimeKey, state);
  state.folderBootstrapped = true;
  await restoreFolderOutbox(state);
  await turn();
  return state;
}
const close = async (state: ArtifactState) => {
  state.docAbort.abort();
  artifacts.delete(state.runtimeKey);
  state.channel.close();
  await turn();
};
const edit = { mutation_id: "edit-of-the-original", document_id: documentId, actor: "local", dependencies: [], observed: null, target: [], diff: { schema: "fixture.schema", payload: new Uint8Array([1]) }, inverse: { schema: "fixture.schema", payload: new Uint8Array([2]) }, timestamp: { actor: 1, physical_ms: 1, logical: 0 }, transaction: null, verb: null, line: null };

test("a copy gets its own channel and never the original's unstored edits", async () => {
  const original = await open("entry-original");
  await handleLocalMsg(original, { kind: "documentBackbone", message: encodeBackboneMessage({ kind: "mutations", envelopes: encodeDocumentBackboneEnvelopeBatchExact([edit as never]) }) });
  await turn();
  const channel = original.channel.name;
  expect(double.rows(OUTBOX_DATABASE_NAME, OUTBOX_STORE).map((row) => row.document)).toEqual([documentSharingKeyV1(original.config.bindings, original.runtimeKey)]);
  await close(original);
  const copy = await open("entry-copy");
  expect(copy.channel.name).not.toBe(channel);
  expect(copy.pendingMutations).toEqual([]);
  await close(copy);
  const again = await open("entry-original");
  expect(again.channel.name).toBe(channel);
  expect(again.pendingMutations).toHaveLength(1);
  await close(again);
});
