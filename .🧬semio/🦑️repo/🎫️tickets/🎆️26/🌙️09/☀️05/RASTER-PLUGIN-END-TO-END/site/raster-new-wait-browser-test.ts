/** 🕰️ Exercises the release wait against Playwright and a synthetic delayed shell prompt. */
import assert from "node:assert/strict";
import { chromium } from "playwright";
import type { Page } from "playwright";
import { currentRasterDocumentIdV1, waitForDocumentOpening, waitForNewRasterDocumentV1 } from "./raster-opening-gate.ts";

/** 🆕️ Waits for File New to publish an empty composite and finish opening. */
async function baseline(page: Page, locale: string, timeout: number): Promise<void> {
  const name = locale.startsWith("de") ? "Ohne Speichern fortfahren" : "Continue without saving";
  const discard = page.getByRole("alertdialog").getByRole("button", { name, exact: true });
  if (await discard.waitFor({ timeout: 5000 }).then(() => true, () => false)) await discard.click();
  const empty = page.locator('[data-surface-id$=":raster-composite"][data-layers-json="[]"]').filter({ visible: true });
  await empty.waitFor({ timeout });
  await waitForDocumentOpening(page, timeout);
}

const browser = await chromium.launch({ args: ["--js-flags=--max-old-space-size=96", "--disable-gpu"] });
try {
  const page = await browser.newPage();
  for (const [locale, label, delay, wait] of [
    ["de", "Ohne Speichern fortfahren", 5250, baseline],
    ["de", "Ohne Speichern fortfahren", 5250, waitForNewRasterDocumentV1],
    ["en", null, 0, waitForNewRasterDocumentV1],
  ] as const) {
    await page.setContent('<main data-surface-id="test:raster-composite" data-layers-json="[{}]">Old document</main>');
    await page.evaluate(({ label, delay }) => {
      const current = document.querySelector("main")!;
      const settle = () => {
        current.setAttribute("data-layers-json", "[]");
        current.textContent = "Empty document";
        const cover = document.createElement("aside");
        cover.dataset.semioDocumentSwitch = "";
        cover.textContent = "Opening";
        document.body.append(cover);
        setTimeout(() => cover.remove(), 100);
      };
      setTimeout(() => {
        if (label === null) return settle();
        const dialog = document.createElement("section");
        dialog.setAttribute("role", "alertdialog");
        const button = document.createElement("button");
        button.textContent = label;
        button.onclick = () => { dialog.remove(); settle(); };
        dialog.append(button);
        document.body.append(dialog);
      }, delay);
    }, { label, delay });
    if (wait === baseline) {
      await assert.rejects(() => wait(page, locale, 1200), /Timeout/);
      assert.equal(await page.getByRole("alertdialog").count(), 1);
      console.log("The previous wait missed the delayed prompt");
      continue;
    }
    assert.equal(await wait(page, locale, 7500), label !== null);
    assert.equal(await page.locator("main").textContent(), "Empty document");
    assert.equal(await page.getByRole("alertdialog").count(), 0);
    assert.equal(await page.locator("[data-semio-document-switch]").count(), 0);
    console.log(`File New waited for settlement in ${locale} (prompt delay: ${label === null ? "no prompt" : delay})`);
  }

  await page.setContent(
    '<section data-slot="window" data-active="false"><div data-slot="window-dead-line-scroll" data-surface-document-id="previous"><main class="composite">Previous Raster</main></div></section>' +
    '<section data-slot="window" data-active="true" hidden><div data-slot="window-dead-line-scroll" data-surface-document-id="current"><main class="composite">Current Raster</main></div></section>',
  );
  const target = { selector: "main.composite", previous: "previous" };
  assert.equal(await page.evaluate(currentRasterDocumentIdV1, target), null);
  await page.locator('[data-slot="window"][data-active="true"]').evaluate(node => node.removeAttribute("hidden"));
  const identity = await page.waitForFunction(currentRasterDocumentIdV1, target, { timeout: 5000 });
  assert.equal(await identity.jsonValue(), "current");
  await identity.dispose();
  console.log("File New read the document identity from the visible active Raster scroll surface");
} finally { await browser.close(); }
