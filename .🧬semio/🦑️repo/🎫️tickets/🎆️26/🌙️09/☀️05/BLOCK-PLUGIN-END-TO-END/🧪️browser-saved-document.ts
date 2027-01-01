import assert from "node:assert/strict";
import type { Locator, Page } from "playwright";

export type SavedDocumentReceipt = { id: string; revision: number };

export async function savedDocumentReceipt(
  page: Page,
  hashes: string[],
  prior?: SavedDocumentReceipt,
): Promise<SavedDocumentReceipt> {
  const end = Date.now() + 20_000;
  let observed: { id: string | null; revision?: number; recorded: boolean } | undefined;
  while (Date.now() < end) {
    observed = await page.evaluate(async expected => {
      const id = localStorage.getItem("semio-local-documents:last");
      if (!id || !(await indexedDB.databases()).some(db => db.name === "semio-local-documents")) return { id, recorded: false };
      const request = <T>(task: IDBRequest<T>) => new Promise<T>((resolve, reject) => {
        task.onsuccess = () => resolve(task.result);
        task.onerror = () => reject(task.error);
      });
      const db = await request(indexedDB.open("semio-local-documents"));
      try {
        if (!db.objectStoreNames.contains("references")) return { id, recorded: false };
        const records = db.transaction(["heads", "references"]);
        const [head, refs] = await Promise.all([
          request(records.objectStore("heads").get([id])),
          request(records.objectStore("references").get([id])),
        ]);
        const revision = (head as { revision?: number } | undefined)?.revision;
        const recorded = expected.length === 0 || (Array.isArray(refs) && expected.every(hash => refs.includes(hash)));
        return { id, revision, recorded };
      } finally {
        db.close();
      }
    }, hashes);
    const { id, revision, recorded } = observed;
    if (id && typeof revision === "number" && Number.isSafeInteger(revision) && recorded &&
        (!prior || (id === prior.id && revision > prior.revision))) return { id, revision };
    await new Promise(resolve => setTimeout(resolve, 100));
  }
  throw new Error(`The active browser document never recorded the expected revision and mesh roots: ${JSON.stringify({ prior, observed })}`);
}

export async function savedDocument(page: Page, hashes: string[]): Promise<string> {
  return (await savedDocumentReceipt(page, hashes)).id;
}

export async function verifyOfflineSavedDocument(
  page: Page,
  showLibrary: () => Promise<Locator>,
  ready: () => Promise<void>,
  saved: SavedDocumentReceipt,
  hashes: string[],
  verify: () => Promise<void>,
): Promise<void> {
  const documents = await showLibrary();
  await documents.locator('[data-semio-action="create"]').click({ timeout: 15_000 });
  await documents.waitFor({ state: "hidden", timeout: 30_000 });
  await page.waitForFunction(id => localStorage.getItem("semio-local-documents:last") !== id, saved.id, { timeout: 30_000 });
  const blank = await savedDocumentReceipt(page, []);
  assert.notEqual(blank.id, saved.id);
  assert.ok((await page.reload())?.ok());
  await ready();
  assert.equal((await savedDocumentReceipt(page, [])).id, blank.id);

  const persisted = await showLibrary();
  const context = page.context();
  await context.setOffline(true);
  try {
    await page.waitForFunction(() => !navigator.onLine);
    const savedRow = persisted.locator('[data-semio-document-id=' + JSON.stringify(saved.id) + ']');
    await savedRow.locator('[data-semio-action="open"]').click({ timeout: 15_000 });
    await persisted.waitFor({ state: "hidden", timeout: 30_000 });
    await ready();
    await verify();
    const reopened = await savedDocumentReceipt(page, hashes);
    assert.equal(reopened.id, saved.id);
    assert.ok(reopened.revision >= saved.revision);
  } finally { await context.setOffline(false); }
}
