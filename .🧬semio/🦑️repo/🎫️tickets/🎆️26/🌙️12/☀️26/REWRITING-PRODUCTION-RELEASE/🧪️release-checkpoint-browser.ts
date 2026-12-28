import { chromium, webkit } from "playwright";
import { equal } from "node:assert/strict";
import { durableBrowserDocumentRevision } from "../../../../../../../✏️s/🧑‍💻dev/🎭️variants/♻️rewriting/🧪️tests/🌐️release/💾️checkpoint.ts";

const server = Bun.serve({ hostname: "127.0.0.1", port: 0, fetch: () => new Response("<!doctype html><title>Checkpoint test</title>", { headers: { "content-type": "text/html" } }) });
try {
  for (const [name, launch] of [["Chromium", () => chromium.launch({ channel: "chrome" })], ["WebKit", () => webkit.launch()]] as const) {
    const browser = await launch();
    try {
      const page = await browser.newPage();
      await page.goto(server.url.href);
      equal(await page.evaluate(durableBrowserDocumentRevision), 0);
      await page.evaluate(async () => {
        const name = "semio-local-documents";
        const database = await new Promise<IDBDatabase>((resolve, reject) => {
          const opening = indexedDB.open(name, 1);
          opening.onupgradeneeded = () => opening.result.createObjectStore("heads");
          opening.onsuccess = () => resolve(opening.result);
          opening.onerror = () => reject(opening.error);
        });
        await new Promise<void>((resolve, reject) => {
          const transaction = database.transaction("heads", "readwrite");
          transaction.objectStore("heads").put({ revision: 1 }, ["test-document"]);
          transaction.objectStore("heads").put({ revision: 3 }, ["other-document"]);
          transaction.oncomplete = () => resolve();
          transaction.onabort = () => reject(transaction.error);
        });
        database.close();
        localStorage.setItem(`${name}:last`, "test-document");
      });
      equal(await page.evaluate(durableBrowserDocumentRevision), 1);
      const probe = `(${durableBrowserDocumentRevision.toString()})()`;
      equal(await page.evaluate(probe), 1);
      await page.evaluate(() => localStorage.setItem("semio-local-documents:last", "other-document"));
      equal(await page.evaluate(durableBrowserDocumentRevision), 3);
      console.log(`${name}: no active document, committed revision, serialized probe, document isolation`);
    } finally {
      await browser.close();
    }
  }
} finally {
  server.stop(true);
}
