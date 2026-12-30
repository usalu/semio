import assert from "node:assert/strict";
import storeSchema from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🧬️schema/🔣️.json" with { type: "json" };
import librarySchema from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🧬️schema/🔣️.json" with { type: "json" };

const policy = storeSchema.definitions.Policy.const;
const words = librarySchema.definitions.Words.const;
const marker = "semio-pages:recovery-read-fault";

/** 🧨️ Fails one exact original checkpoint read inside the diagnostic's isolated browser context. */
export function installRecoveryReadFaultV1(key) {
  const encoded = globalThis.sessionStorage.getItem(key);
  if (encoded === null) return;
  const target = JSON.parse(encoded);
  if (target.fired === true) return;
  if (typeof target.database !== "string" || typeof target.id !== "string" || !target.id || !Number.isSafeInteger(target.revision) || target.revision < 1) throw new Error("invalid recovery fault target");
  const original = IDBObjectStore.prototype.get;
  IDBObjectStore.prototype.get = function (recordKey) {
    if (this.name === "checkpoints" && this.transaction.mode === "readonly" && this.transaction.db.name === target.database && Array.isArray(recordKey) && recordKey.length === 2 && recordKey[0] === target.id && recordKey[1] === target.revision) {
      globalThis.sessionStorage.setItem(key, JSON.stringify({ ...target, fired: true }));
      IDBObjectStore.prototype.get = original;
      throw new DOMException("diagnostic checkpoint read", "UnknownError");
    }
    return original.call(this, recordKey);
  };
}

/** 🔎️ Reads only the head and already-proven mark of the actual active browser document. */
export async function readRecoveryProofV1({ database, lastKey }) {
  const id = sessionStorage.getItem(lastKey) ?? localStorage.getItem(lastKey);
  if (!id || !(await indexedDB.databases()).some(entry => entry.name === database)) return null;
  const db = await new Promise((resolve, reject) => {
    const request = indexedDB.open(database);
    request.onsuccess = () => resolve(request.result);
    request.onerror = () => reject(request.error);
  });
  try {
    const transaction = db.transaction(["heads", "meta"], "readonly");
    const read = request => new Promise((resolve, reject) => { request.onsuccess = () => resolve(request.result); request.onerror = () => reject(request.error); });
    const [head, proof] = await Promise.all([read(transaction.objectStore("heads").get([id])), read(transaction.objectStore("meta").get(["proven", id]))]);
    if (!head || !proof || head.revision !== proof.revision || head.sha256 !== proof.sha256 || !Number.isSafeInteger(head.revision) || head.revision < 1) return null;
    return { id, revision: head.revision, sha256: head.sha256 };
  } finally { db.close(); }
}

/** 🛟️ Exercises recovery and a real retry without changing stored document bytes. */
export async function exerciseRecoveryV1(page, url, labels) {
  const language = labels.locale.startsWith("de") ? "de" : "en";
  const target = { database: policy.name, lastKey: `${policy.name}:last` };
  await page.addInitScript(installRecoveryReadFaultV1, marker);
  await page.goto(url, { waitUntil: "domcontentloaded" });
  const ready = () => page.getByRole("tabpanel", { name: labels.pool, exact: true }).locator("tbody tr").first().waitFor({ timeout: 60_000 });
  await ready();
  const originalHandle = await page.waitForFunction(readRecoveryProofV1, target, { timeout: 60_000 });
  const original = await originalHandle.jsonValue();
  await originalHandle.dispose();
  assert.ok(original?.id && Number.isSafeInteger(original.revision), "An exact opened checkpoint is required");
  await page.evaluate(({ marker, database, original }) => sessionStorage.setItem(marker, JSON.stringify({ database, id: original.id, revision: original.revision, fired: false })), { marker, database: policy.name, original });
  await page.reload({ waitUntil: "domcontentloaded", timeout: 60_000 });
  const stalled = words.stalled[language].split("{name}")[1].trim();
  const alert = page.getByRole("alert").filter({ hasText: stalled }).first();
  await alert.waitFor({ timeout: 60_000 });
  const fired = await page.evaluate(key => JSON.parse(sessionStorage.getItem(key) ?? "null"), marker);
  assert.deepEqual(fired, { database: policy.name, id: original.id, revision: original.revision, fired: true }, "Only the selected checkpoint read may fail");
  assert.deepEqual(await page.evaluate(readRecoveryProofV1, target), original, "The fault must not modify the stored checkpoint");
  await Promise.all([page.waitForNavigation({ waitUntil: "domcontentloaded", timeout: 60_000 }), alert.getByRole("button", { name: words.reload[language], exact: true }).click()]);
  await ready();
  const restoredHandle = await page.waitForFunction(readRecoveryProofV1, target, { timeout: 60_000 });
  const restored = await restoredHandle.jsonValue();
  await restoredHandle.dispose();
  assert.deepEqual(restored, original, "Retry must reopen the exact unchanged document checkpoint");
  assert.equal(await alert.isVisible(), false, "Recovery alert must close after retry");
  await page.evaluate(key => sessionStorage.removeItem(key), marker);
  return { locale: labels.locale, fault: "checkpoint-read", recoveryAlert: true, retry: true, checkpointUnchanged: true };
}
