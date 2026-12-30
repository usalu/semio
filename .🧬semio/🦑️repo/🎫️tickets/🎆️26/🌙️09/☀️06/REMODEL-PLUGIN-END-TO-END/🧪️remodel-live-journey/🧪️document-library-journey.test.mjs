import { afterAll, beforeAll, expect, test } from "bun:test";
import { mkdirSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { join } from "node:path";
import { chromium } from "playwright";
import { browserDocumentRowV1, currentBrowserDocumentRowV1, openBrowserDocumentFileV1, saveCurrentBrowserDocumentV1, showDocumentLibraryV1, waitForBrowserDocumentSavedV1 } from "./📜️document-library-journey.mjs";

let browser;
const directory = join(import.meta.dir, "..", "🗑️generated");
beforeAll(async () => {
  mkdirSync(directory, { recursive: true });
  browser = await chromium.launch();
});
afterAll(async () => { await browser?.close(); });

const words = [
  ["en", "Documents in this browser", "Open file"],
  ["de", "Dokumente in diesem Browser", "Datei öffnen"],
];

for (const [locale, title, open] of words) test(`the ${locale} Documents route downloads the active row and reopens those bytes`, async () => {
  const output = mkdtempSync(join(directory, "library-journey-"));
  const page = await browser.newPage({ acceptDownloads: true });
  try {
    await page.setContent(`<!doctype html><html lang="${locale}"><button id="file">File</button>
      <button role="menuitem" id="documents" hidden>${title}…</button>
      <section data-semio-document-library hidden>
        <button id="open">${open}</button>
        <div data-semio-document-id="donor"><button data-semio-action="open" aria-current="true">Donor</button><button data-semio-action="save" id="backup">Save</button></div>
        <div data-semio-document-id="other"><button data-semio-action="open">Other</button></div>
      </section><div data-semio-save-state="saved">Saved</div>`);
    await page.evaluate(() => {
      const library = document.querySelector("[data-semio-document-library]");
      const menu = document.getElementById("documents");
      const unused = () => { throw Error("The operating system picker ran"); };
      window.showSaveFilePicker = unused;
      window.showOpenFilePicker = unused;
      window.fixturePicker = unused;
      document.getElementById("file").onclick = () => { menu.hidden = false; };
      menu.onclick = () => { library.hidden = false; menu.hidden = true; };
      document.addEventListener("keydown", event => { if (event.key === "Escape") library.hidden = true; });
      document.getElementById("backup").onclick = () => {
        if (window.showSaveFilePicker) return window.showSaveFilePicker();
        const link = document.createElement("a");
        link.href = URL.createObjectURL(new Blob(["Fixture archive"]));
        link.download = "fixture.semio-document";
        link.click();
      };
      document.getElementById("open").onclick = () => {
        if (window.showOpenFilePicker) return window.showOpenFilePicker();
        const input = document.createElement("input");
        input.type = "file";
        input.onchange = async () => {
          window.recoveredFixture = await input.files[0].text();
          library.hidden = true;
        };
        input.click();
      };
    });
    const session = { page, panel: () => page.locator("#file") };
    const first = await showDocumentLibraryV1(session);
    expect(await browserDocumentRowV1(first, "donor").getAttribute("data-semio-document-id")).toBe("donor");
    expect(await currentBrowserDocumentRowV1(first).getAttribute("data-semio-document-id")).toBe("donor");
    const file = await saveCurrentBrowserDocumentV1(session, join(output, "backup.semio-document"), 5000);
    expect(readFileSync(file, "utf8")).toBe("Fixture archive");
    await openBrowserDocumentFileV1(session, file, 5000);
    await waitForBrowserDocumentSavedV1(session, 5000);
    expect(await page.evaluate(() => ({
      text: window.recoveredFixture,
      restored: window.showSaveFilePicker === window.fixturePicker && window.showOpenFilePicker === window.fixturePicker,
    }))).toEqual({ text: "Fixture archive", restored: true });
  } finally {
    await page.close();
    rmSync(output, { recursive: true, force: true });
  }
});
