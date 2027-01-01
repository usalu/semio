/** 🔑 Exercises production tab handover through the browser's real storage and locks. */
import { BROWSER_STORE_POLICY_V1, createBrowserStoreV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🟦️.ts";
import { createBrowserTabV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🤝️handover/🟦️.ts";
import { openIndexedRecordStoreV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🗄️indexed-db/🟦️.ts";
import { BROWSER_DOCUMENT_FILE_V1, browserLibraryV1, documentFileV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/📚️library/🟦️.ts";
import { savePreparedBrowserFileV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/📄️files/🟦️.ts";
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

const recoveryId = "forced-handover-recovery";
const about = { name: "Forced handover", schema: "s.draw" };
const detached = new TextEncoder().encode("displaced unsaved revision");
document.querySelector("button").addEventListener("click", async () => {
  try {
    if (!losses.length) throw Error("The fixture still owns the original document");
    const { mime, extension } = BROWSER_DOCUMENT_FILE_V1;
    const saved = await savePreparedBrowserFileV1(window, "recovery", () => documentFileV1(about, detached, []), { description: "Semio document", mime, extension });
    if (!saved) throw Error("Recovery save did not complete");
    const { name, file } = window.__drawRecoveryFile;
    const blobs = browserBlobStore({ factory: indexedDB });
    const library = browserLibraryV1(store, blobs, () => recoveryId);
    await library.open(new Uint8Array(await file.arrayBuffer()));
    const recovered = await store.read(recoveryId);
    window.recoveryResult = { name, mime: file.type, value: new TextDecoder().decode(recovered.bytes) };
  } catch (error) {
    window.recoveryResult = { error: String(error) };
  }
});
