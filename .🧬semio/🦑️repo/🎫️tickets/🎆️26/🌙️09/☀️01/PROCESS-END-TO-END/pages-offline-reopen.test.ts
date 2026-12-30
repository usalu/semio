import { expect, test } from "bun:test";
import { chromium } from "playwright";
import { ensureRepositoryBrowserPathV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🧰️preparation/🟦️.ts";
import { verifyOfflineCatalogReopen } from "./pages-offline-reopen.ts";

test("warm catalog reopens offline and restores networking on success and failure", async () => {
  ensureRepositoryBrowserPathV1(process.cwd(), process.env);
  const browser = await chromium.launch({ headless: true, executablePath: process.env.PROCESS_SMOKE_TEST_CHROMIUM });
  const context = await browser.newContext();
  const page = await context.newPage();
  page.setDefaultTimeout(2_000);
  try {
    await page.setContent(`<html data-semio-os-ready="process3d"><body><div data-surface-window-kind-id="process-workpiece" data-surface-session-instance-id="7">Workpiece</div><button aria-expanded="false" onclick="this.setAttribute('aria-expanded','true');document.body.dataset.offline=String(!navigator.onLine);document.querySelector('#entry').hidden=false">Concrete</button><div id="entry" hidden>Diamond Saw</div><div data-tree-window-key="process3d-play-workshop.machines" data-tree-window-total="2"><div id="installed/machine:saw">Installed saw</div></div></body></html>`);
    const group = page.getByRole("button", { name: "Concrete" });
    const entry = page.locator("#entry");
    await verifyOfflineCatalogReopen(page, group, entry, "saw", 2);
    expect(await page.evaluate(() => document.body.dataset.offline)).toBe("true");
    expect(await page.evaluate(() => navigator.onLine)).toBe(true);
    await page.evaluate(() => { document.querySelector("#entry")!.setAttribute("hidden", ""); });
    await expect(verifyOfflineCatalogReopen(page, group, entry, "missing", 2, 100)).rejects.toThrow();
    expect(await page.evaluate(() => navigator.onLine)).toBe(true);
  } finally { await context.close(); await browser.close(); }
}, 30000);
