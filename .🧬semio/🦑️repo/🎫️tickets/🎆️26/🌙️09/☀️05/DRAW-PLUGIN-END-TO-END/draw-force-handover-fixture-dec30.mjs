/** 🔑 Exercises production tab handover through the browser's real storage and locks. */
import { BROWSER_STORE_POLICY_V1, createBrowserStoreV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🟦️.ts";
import { createBrowserTabV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🤝️handover/🟦️.ts";
import { openIndexedRecordStoreV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🗄️indexed-db/🟦️.ts";
import { browserLibraryV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/📚️library/🟦️.ts";
import { withBrowserCustodyV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🔒️custody/🟦️.ts";
import { browserBlobStore } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧱️blob-cache/🗄️store/🟦️.ts";

const id = "forced-handover";
const original = location.pathname === "/original";
const records = await openIndexedRecordStoreV1(indexedDB, "draw-forced-handover-test");
const store = await createBrowserStoreV1(records);
const channel = new BroadcastChannel("draw-forced-handover-test");
const receivedAsks = [];
const losses = [];
const graceful = [];
const tab = createBrowserTabV1({
  store,
  locks: navigator.locks,
  channel: {
    postMessage: message => channel.postMessage(message),
    addEventListener: (type, listener) => channel.addEventListener(type, event => {
      if (original && event.data?.handover === "ask") receivedAsks.push(event.data.id);
      else listener(event);
    }),
    close: () => channel.close(),
  },
  hooks: {
    async handOver(key) { graceful.push(key); return true; },
    handedOver(key) { graceful.push(key); },
    lost(key) { losses.push({ key, epochCleared: tab.epoch(key) === undefined }); },
  },
  hearMs: 180,
});
if (original) {
  const blobs = browserBlobStore({ factory: indexedDB });
  await browserLibraryV1(store, blobs, () => id).create("Forced handover", "s.draw");
}
window.fixture = {
  claim: () => tab.claim(id),
  takeOver: () => tab.takeOver(id),
  events: () => ({ receivedAsks, losses, graceful, hasEpoch: tab.epoch(id) !== undefined }),
  async write(epoch, value, revision) {
    return await withBrowserCustodyV1(navigator.locks, id, async permit => {
      const row = await store.readCustody(id, permit);
      if (!row) throw new Error("Missing active document custody");
      return await store.write(id, new TextEncoder().encode(value), revision, {
        epoch,
        custody: { permit, generation: row.generation },
      });
    });
  },
  async read() {
    const saved = await store.read(id);
    return saved && { revision: saved.revision, value: new TextDecoder().decode(saved.bytes) };
  },
  async writerCount() {
    const state = await navigator.locks.query();
    return state.held.filter(lock => lock.name === `${BROWSER_STORE_POLICY_V1.name}:${id}`).length;
  },
};
