import assert from "node:assert/strict";
import type { Locator, Page } from "playwright";

/** 📴 Verifies a warm installed catalog in the same document during a short outage. */
export async function verifyOfflineCatalogReopen(page: Page, group: Locator, entry: Locator, machineId: string, installedTotal: number, timeout = 30_000): Promise<void> {
  const surface = page.locator('[data-surface-window-kind-id="process-workpiece"]:visible').first();
  const instance = await surface.getAttribute("data-surface-session-instance-id");
  assert.ok(instance, "No active Process document for offline catalog reopen");
  const timeOrigin = await page.evaluate(() => performance.timeOrigin);
  const installed = page.locator('[data-tree-window-key="process3d-play-workshop.machines"]').filter({ visible: true }).first();
  const machine = page.locator('[id$="/machine:' + machineId + '"]');
  try {
    await page.context().setOffline(true);
    assert.equal(await page.evaluate(() => navigator.onLine), false, "Browser did not enter offline mode");
    await group.click();
    await entry.waitFor({ timeout });
    assert.equal(await page.evaluate(() => performance.timeOrigin), timeOrigin, "Offline catalog reopen reloaded the page");
    assert.equal(await surface.getAttribute("data-surface-session-instance-id"), instance, "Offline catalog reopen replaced the document");
    assert.equal(await page.locator("html").getAttribute("data-semio-os-ready"), "process3d", "Process stopped being ready during offline reopen");
    assert.equal(Number(await installed.getAttribute("data-tree-window-total")), installedTotal, "Offline catalog reopen changed installed machines");
    await machine.waitFor({ timeout });
  } finally {
    await page.context().setOffline(false);
  }
}
