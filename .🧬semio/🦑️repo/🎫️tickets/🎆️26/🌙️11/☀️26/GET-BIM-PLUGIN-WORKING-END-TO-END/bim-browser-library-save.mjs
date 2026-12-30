import assert from "node:assert/strict";

/** 🧾 Binds a browser library head to the exact committed archive bytes. */
export function librarySavedHeadV1(id, record) {
  assert.ok(typeof id === "string" && id && record?.id === id, "The active library document changed");
  const { head, checkpoint } = record;
  assert.ok(head && Number.isSafeInteger(head.revision) && head.revision > 0
    && Number.isSafeInteger(head.bytes) && head.bytes > 0
    && Number.isSafeInteger(head.savedAt) && head.savedAt >= 0
    && /^[a-f0-9]{64}$/u.test(head.sha256), "No committed library head");
  assert.ok(checkpoint && checkpoint.sha256 === head.sha256 && checkpoint.actualSha256 === head.sha256
    && checkpoint.bytes === head.bytes && checkpoint.savedAt === head.savedAt, "No exact checkpoint for the library head");
  return { key: id, sha256: head.sha256, savedAtMs: head.savedAt, revision: head.revision };
}

/** 📚 Reads the selected document head and its checkpoint in a single readonly browser transaction. */
export async function readBrowserLibrarySaveV1(page, id) {
  const record = await page.evaluate(async (id) => {
    const name = "semio-local-documents";
    if (!(await indexedDB.databases()).some(row => row.name === name)) throw Error("No browser library database");
    const db = await new Promise((resolve, reject) => {
      const open = indexedDB.open(name);
      open.onupgradeneeded = () => open.transaction.abort();
      open.onsuccess = () => resolve(open.result);
      open.onerror = () => reject(open.error);
    });
    try {
      const { head, checkpoint } = await new Promise((resolve, reject) => {
        const tx = db.transaction(["heads", "checkpoints"], "readonly");
        let head, checkpoint;
        const request = tx.objectStore("heads").get([id]);
        request.onsuccess = () => {
          head = request.result;
          if (!Number.isSafeInteger(head?.revision) || head.revision < 1) return;
          const archive = tx.objectStore("checkpoints").get([id, head.revision]);
          archive.onsuccess = () => { checkpoint = archive.result; };
        };
        tx.oncomplete = () => resolve({ head, checkpoint });
        tx.onabort = tx.onerror = () => reject(tx.error ?? Error("Browser library read failed"));
      });
      if (!(checkpoint?.bytes instanceof Uint8Array)) return { id, head, checkpoint: null };
      const digest = new Uint8Array(await crypto.subtle.digest("SHA-256", checkpoint.bytes));
      return { id, head, checkpoint: { sha256: checkpoint.sha256, savedAt: checkpoint.savedAt,
        bytes: checkpoint.bytes.byteLength, actualSha256: Array.from(digest, byte => byte.toString(16).padStart(2, "0")).join("") } };
    } finally { db.close(); }
  }, id);
  return librarySavedHeadV1(id, record);
}
