import type { Page } from "playwright";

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
