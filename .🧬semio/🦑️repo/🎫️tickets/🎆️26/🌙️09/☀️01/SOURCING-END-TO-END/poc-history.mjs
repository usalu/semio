import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { chromium } from "playwright";
import { exerciseCurationHistory } from "./pages-smoke.mjs";
const cases = JSON.parse(await readFile(new URL("./pages-smoke.json", import.meta.url), "utf8"));
const browser = await chromium.launch({ channel: "chrome", headless: true });
try {
  for (const labels of cases) {
    const page = await browser.newPage({ locale: labels.locale, viewport: { width: 1800, height: 1100 } });
    try {
      await page.goto(process.argv[2] ?? "http://127.0.0.1:53265/", { waitUntil: "domcontentloaded" });
      const panel = name => page.getByRole("tabpanel", { name, exact: true });
      const control = panel(labels.pool).getByRole("button", { name: new RegExp("^" + labels.increase, "u") }).first();
      await control.waitFor({ timeout: 60000 });
      const label = await control.getAttribute("aria-label");
      assert.ok(label.includes(", "));
      const title = label.slice(label.indexOf(", ") + 2);
      const veil = page.locator('[data-slot="introduction-veil"]');
      if (await veil.count()) {
        const skip = veil.getByRole("button", { name: new RegExp(labels.skip, "iu") }).first();
        if (await skip.count()) await skip.click({ force: true });
        else await page.keyboard.press("Escape");
        await veil.waitFor({ state: "detached", timeout: 5000 });
      }
      await control.press("Enter");
      if (!await panel(labels.curated).isVisible()) await page.getByRole("tab", { name: labels.curated, exact: true }).click();
      await exerciseCurationHistory(page, panel(labels.curated), title);
      console.log(labels.locale + " keyboard undo and redo passed for " + title);
    } finally { await page.close(); }
  }
} finally { await browser.close(); }
