/** 🧪️ Uses browser IndexedDB across a persistent-profile restart and an additive schema upgrade. */
import { blake3 } from "@noble/hashes/blake3.js";
import { browserDocumentOriginals, type DocumentOriginalOwners } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🗄️document-originals/🟦️.ts";
import { createClipboardOriginalAuthorityV1, type ClipboardOriginalBindingV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🗄️document-originals/📋️clipboard-authority/🟦️.ts";
import { BLOB_DATABASE_NAME, CACHED_BLOB_STORE, PINNED_BLOB_STORE, browserBlobStore } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧱️blob-cache/🗄️store/🟦️.ts";
import { documentOriginalHolder, originalPreparedHolder } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧱️blob-cache/📋️original-transfer/🧬️schema/🟦️.ts";

const source = "browser-source", destination = "browser-destination";
const owners: DocumentOriginalOwners = { saved: async () => [destination], open: async () => [], claim: () => undefined };
const body = Uint8Array.from({ length: 170_000 }, (_, i) => (i * 13 + (i >> 10)) & 255);
const hex = (bytes: Uint8Array) => Array.from(bytes, byte => byte.toString(16).padStart(2, "0")).join("");
const hash = hex(blake3(body));
const signal = new AbortController().signal;
const control = { signal, progress: () => undefined };

function provider() {
  const store = browserBlobStore({ factory: indexedDB });
  const authority = createClipboardOriginalAuthorityV1();
  return { store, authority, originals: browserDocumentOriginals(() => store, owners, Date.now, authority) };
}

async function oldDatabase(): Promise<string> {
  const seed = new TextEncoder().encode("preexisting content");
  const hash = hex(blake3(seed));
  await new Promise<void>((resolve, reject) => {
    const req = indexedDB.open(BLOB_DATABASE_NAME, 1);
    req.onupgradeneeded = () => {
      req.result.createObjectStore(PINNED_BLOB_STORE, { keyPath: "hash" }).createIndex("holders", "holders", { multiEntry: true });
      req.result.createObjectStore(CACHED_BLOB_STORE, { keyPath: "hash" }).createIndex("recency", ["lastAccessedAt", "size"]);
    };
    req.onerror = () => reject(req.error);
    req.onsuccess = () => {
      const db = req.result, txn = db.transaction(PINNED_BLOB_STORE, "readwrite");
      txn.objectStore(PINNED_BLOB_STORE).put({ hash, mediaType: "application/octet-stream", encoding: "raw", size: seed.length, bytes: seed.buffer, holders: ["prior-owner"] });
      txn.onabort = () => reject(txn.error);
      txn.oncomplete = () => { db.close(); resolve(); };
    };
  });
  return hash;
}

export async function prepare() {
  const seeded = await oldDatabase(), { store, authority, originals } = provider();
  const old = await store.get(seeded, "prior-owner");
  if (new TextDecoder().decode(old?.bytes) !== "preexisting content") throw Error("database upgrade lost its existing data");
  if (await originals.keeperFor(source).keep(new Blob([body]), "image/png", control) !== hash) throw Error("Original address disagrees with Noble BLAKE3");
  const src = { providerId: "browser-profile", documentId: source, revision: "a".repeat(64), operation: "b".repeat(16), generation: "c".repeat(16), instanceId: 1, pluginId: "layout", appId: "editor" };
  const bindings: ClipboardOriginalBindingV1[] = [{
    source: src, destination: { ...src, documentId: destination, instanceId: 2, operation: "5".repeat(16) },
    clipboardGeneration: "e".repeat(16), fragmentDigest: "4".repeat(64), windowId: "blueprint", pageId: "destination-page",
    original: { sourceLinkId: "source-image", destinationLinkId: "pasted-image", address: "blake3:" + hash, byteLength: body.length, mediaType: "image/png" },
  }];
  const reservation = "8".repeat(64);
  const issued = authority.issuePreparation(bindings, reservation, () => true);
  try {
    const result = await originals.prepareClipboardOriginals(issued.permit, bindings, reservation, control);
    if (result.state !== "prepared") throw Error("database did not prepare ownership");
    await store.acknowledge(documentOriginalHolder(hash, source));
    const names = await store.holders();
    if (!names.includes(originalPreparedHolder(result.key)) || names.includes(documentOriginalHolder(hash, destination))) throw Error("prepared ownership escaped its stage");
    return { key: result.key, hash, prior: seeded };
  } finally { issued.retire(); }
}

export async function reopen(key: string) {
  const { store, authority, originals } = provider();
  const [found] = await originals.recoverClipboardOriginals(undefined, 20, signal);
  if (!found || found.identity.key !== key || found.links[0]?.destinationLinkId !== "pasted-image" || found.target.pageId !== "destination-page") throw Error("restart lost exact custody recovery");
  const verdict = { state: "committed", revision: "9".repeat(64), editId: "paste-edit-browser" } as const;
  const proof = authority.issueSettlement(found.identity, verdict, () => true);
  const terminal = await originals.settleClipboardOriginals(proof.permit, found.identity, verdict, signal);
  if (terminal.state !== "committed") throw Error("the recovered edit did not commit");
  proof.retire();
  const retry = authority.issueSettlement(found.identity, verdict, () => true);
  const same = await originals.settleClipboardOriginals(retry.permit, found.identity, verdict, signal);
  retry.retire();
  if (JSON.stringify(terminal) !== JSON.stringify(same)) throw Error("terminal replay did not settle idempotently");
  const names = await store.holders();
  if (names.includes(originalPreparedHolder(key)) || !names.includes(documentOriginalHolder(hash, destination))) throw Error("terminal custody names are invalid");
  if ((await originals.recoverClipboardOriginals(undefined, 20, signal)).length) throw Error("terminal custody remains pending");
  const original = await originals.portFor(undefined).open({ linkId: "pasted-image", hash: "blake3:" + hash }, signal);
  const digest = hex(blake3(await original.read(0, original.length, signal)));
  if (digest !== hash) throw Error("bytes changed through settlement and restart");
  return { state: terminal.state, digest, byteLength: original.length, pending: 0 };
}
