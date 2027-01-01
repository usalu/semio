import assert from "node:assert/strict";
import { chromium } from "playwright";
import { savedDocumentReceipt, verifyOfflineSavedDocument } from "./🧪️browser-saved-document.ts";

const address = "http://127.0.0.1:49191/";
const browser = await chromium.launch({ channel: "chrome" });
try {
  const page = await browser.newPage({ locale: "en-US" });
  await page.route(address, route => route.fulfill({
    contentType: "text/html",
    body: `<!doctype html><html lang="en"><title>Saved document test</title>
      <button id="documents">Documents</button>
      <section data-semio-document-library hidden>
        <button data-semio-action="create">Create</button>
        <div data-semio-document-id="assembled"><button data-semio-action="open">Open assembled</button></div>
      </section>
      <script>
        const key = "semio-local-documents:last";
        localStorage.setItem(key, localStorage.getItem(key) || "assembled");
        const storage = indexedDB.open("semio-local-documents", 1);
        storage.onupgradeneeded = () => {
          const db = storage.result;
          const heads = db.createObjectStore("heads");
          const references = db.createObjectStore("references");
          heads.put({ revision: 5 }, ["assembled"]);
          heads.put({ revision: 0 }, ["blank"]);
          references.put(["primary-root", "secondary-root"], ["assembled"]);
        };
        storage.onsuccess = () => {
          storage.result.close();
          document.documentElement.dataset.ready = "true";
        };
        const library = document.querySelector("[data-semio-document-library]");
        document.querySelector("#documents").onclick = () => { library.hidden = false; };
        for (const [action, id] of [["create", "blank"], ["open", "assembled"]]) {
          library.querySelector('[data-semio-action="' + action + '"]').onclick = () => {
            localStorage.setItem(key, id);
            library.hidden = true;
          };
        }
      </script>`,
  }));
  assert.ok((await page.goto(address))?.ok());
  const ready = async () => { await page.locator("html[data-ready=true]").waitFor({ state: "attached" }); };
  const library = async () => {
    await page.getByRole("button", { name: "Documents" }).click();
    const panel = page.locator("[data-semio-document-library]");
    await panel.waitFor();
    return panel;
  };
  await ready();
  const roots = ["primary-root", "secondary-root"];
  const saved = await savedDocumentReceipt(page, roots);
  assert.deepEqual(saved, { id: "assembled", revision: 5 });
  let verified = 0;
  const verify = async () => {
    verified++;
    assert.equal(await page.evaluate(() => navigator.onLine), false);
    assert.deepEqual(await savedDocumentReceipt(page, roots), saved);
  };
  await verifyOfflineSavedDocument(page, library, ready, saved, roots, verify);
  assert.equal(verified, 1);
  await page.waitForFunction(() => navigator.onLine);
  const marker = new Error("Intentional consumer check failure");
  await assert.rejects(verifyOfflineSavedDocument(page, library, ready, saved, roots, async () => { throw marker; }), error => error === marker);
  await page.waitForFunction(() => navigator.onLine);
  console.log("The browser reopened the exact two-root document offline and restored connectivity after success and failure.");
} finally {
  await browser.close();
}
