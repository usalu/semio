import { createBrowserStoreV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🟦️.ts";
import { openIndexedRecordStoreV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🗄️indexed-db/🟦️.ts";
import { createBrowserTabV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🤝️handover/🟦️.ts";
import { createBrowserDocumentWritersV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🗄️browser-documents/🎟️writers/🟦️.ts";
import { createBrowserDocumentKeepV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🗄️browser-documents/💾️keep/🟦️.ts";

const key = "fixture-document";
let store: Awaited<ReturnType<typeof createBrowserStoreV1>>;
let tab: ReturnType<typeof createBrowserTabV1>;
let writer: ReturnType<typeof createBrowserDocumentWritersV1>;
let binding: any;
let keptBinding: any;
const hooks = { handOver: async () => true, handedOver: () => {}, lost: () => {} };
(globalThis as any).probe = {
  async setup(database: string, label: string) {
    const records = await openIndexedRecordStoreV1(indexedDB, database);
    store = await createBrowserStoreV1(records);
    tab = createBrowserTabV1({ store, locks: navigator.locks, channel: new BroadcastChannel(database), hooks, tab: label });
    writer = createBrowserDocumentWritersV1(async () => tab);
  },
  async create() { await store.create(key, "Fixture", "fixture"); },
  async open() {
    binding = await writer.open(key, { handle: { pluginId: "fixture" }, instanceId: 1 }, new AbortController().signal, async value => value);
    return binding;
  },
  async claim(document = key) { return await tab.claim(document); },
  async refuseStartup(document: string, epoch: number) {
    const initial = await store.write(document, new Uint8Array([55]), null, { schema: "fixture", epoch });
    const receipt = await writer.open(document, { handle: {}, instanceId: 4 }, new AbortController().signal, async () => null);
    await writer.releaseUnattached(document, epoch);
    return { initial, receipt, epoch: tab.epoch(document) ?? null };
  },
  release() { return writer.release(binding); },
  async write(epoch: number, expected: number | null, value: number) { return await store.write(key, new Uint8Array([value]), expected, { epoch }); },
  async read() { const row = await store.read(key); return row && { revision: row.revision, bytes: [...row.bytes] }; },
  async refuseRetiredKeep() {
    const keep = createBrowserDocumentKeepV1(async () => ({ store, library: { remove: store.remove, purge: store.purge } }), writer);
    let current = true, retiredKey: string | undefined, closed = false, fault: string | undefined;
    try {
      await keep({ handle: { pluginId: "fixture" }, instanceId: 3, name: "Retired document", schema: "fixture",
        signal: new AbortController().signal, current: () => current, identity: async () => "retired-id", archive: async () => new Uint8Array([99]),
        attach: async (_id, value) => {
          retiredKey = value.key;
          current = false;
          return { runtimeKey: "retired", clientInstanceId: "retired" };
        },
        close: async () => { closed = true; },
      });
    } catch (error) { fault = (error as Error).message; }
    if (retiredKey === undefined) throw new Error("kept document never attached");
    const rows = [...await store.list(), ...await store.list({ deleted: true })];
    return { fault, closed, checkpoint: (await store.read(retiredKey)) !== null, visible: rows.some(row => row.id === retiredKey), writer: tab.epoch(retiredKey) !== undefined };
  },
  async keep() {
    const keep = createBrowserDocumentKeepV1(async () => ({ store, library: { remove: store.remove, purge: store.purge } }), writer);
    const result = await keep({ handle: { pluginId: "fixture" }, instanceId: 2, name: "Named document", schema: "fixture", signal: new AbortController().signal, current: () => true, identity: async () => "document-id", archive: async () => new Uint8Array([44]), attach: async (_id, value) => { keptBinding = value; return { runtimeKey: "r", clientInstanceId: "c" }; }, close: async () => {} });
    const entry = (await store.list()).find(row => row.id === result.key);
    const stored = await store.read(result.key);
    await writer.release(keptBinding);
    return { name: entry?.name, schema: entry?.schema, bytes: stored && [...stored.bytes] };
  },
};
