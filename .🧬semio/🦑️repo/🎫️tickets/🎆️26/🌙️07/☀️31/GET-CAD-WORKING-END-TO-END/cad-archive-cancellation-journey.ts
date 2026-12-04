/** 📐️ Cancels a real CAD archive transfer from the Tasks panel after guest admission. */

import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import type { Page } from "playwright";
import { installArchiveCancellationProbe, instrumentArchivePollingModule } from "./cad-archive-cancellation-barrier.ts";
import { assert, boot, cad, names, noticesSeen, runJourneys, session, type Browser } from "./journey-kit.ts";

const ARCHIVE_TRANSFER_MODULE = "/🧰️framework/🔨️modules/🧾️app-channel/🧳️archive-transfer/🟦️.ts";
const labels = {
  en: { import: "Import Document", tasks: "Open Tasks" },
  de: { import: "Dokument importieren", tasks: "Aufgaben öffnen" },
} as const;

async function installPollBarrier(page: Page) {
  await page.addInitScript(installArchiveCancellationProbe);
  await page.route(url => decodeURIComponent(url.pathname).endsWith(ARCHIVE_TRANSFER_MODULE), async route => {
    const response = await route.fetch();
    if (!response.ok()) {
      await route.fulfill({ response });
      return;
    }
    try {
      await route.fulfill({ response, body: instrumentArchivePollingModule(await response.text()) });
    } catch (error) {
      await route.fulfill({ status: 409, contentType: "text/plain", body: String(error) });
    }
  });
}

async function exportArchive(page: Page, language: keyof typeof labels) {
  const before = await page.evaluate(() => window.__cadArchiveCancellationProbe.snapshot().reads);
  const download = page.waitForEvent("download", { timeout: 30_000 });
  await cad(page).palette(names[language].exportDocument, "editor.exportArtifactDocument");
  const file = await download;
  assert.match(file.suggestedFilename(), /\.semio-archive$/u);
  const bytes = await readFile(await file.path());
  assert.ok(bytes.length > 0);
  const trace = await page.evaluate(() => window.__cadArchiveCancellationProbe.snapshot());
  assert.ok(trace.reads > before && trace.readInstance !== null, "archive export did not read an identifiable CAD owner");
  return { bytes, instance: trace.readInstance };
}

async function journey(browser: Browser, language: keyof typeof labels) {
  const view = await session(browser, language);
  const { page } = view;
  const editor = cad(page);
  try {
    await installPollBarrier(page);
    assert.ok(await boot(view), "CAD shell did not publish its readiness beacon");
    await editor.awaitDocumentLoaded();
    await view.step("an admitted CAD document import cancels from Tasks and preserves the prior document", async () => {
      const initialCount = await editor.stableCount();
      assert.ok(initialCount > 0, "the running CAD document has no objects");
      const originalArchive = await exportArchive(page, language);
      await editor.palette(labels[language].tasks, "os.openTaskManager");
      const filename = `cad-cancel-${language}.semio-archive`;
      const chooser = page.waitForEvent("filechooser", { timeout: 20_000 });
      await editor.palette(labels[language].import, "editor.importArtifactDocument");
      const file = await chooser;
      await page.evaluate(() => window.__cadArchiveCancellationProbe.arm());
      await file.setFiles({ name: filename, mimeType: "application/octet-stream", buffer: originalArchive.bytes });
      await page.waitForFunction(() => window.__cadArchiveCancellationProbe.snapshot().held !== null, undefined, { timeout: 30_000 });
      const held = await page.evaluate(() => window.__cadArchiveCancellationProbe.snapshot().held);
      assert.ok(held && (held.state === "pending" || held.state === "running"));
      const row = page.locator(`[data-semio-task-manager-task][data-semio-document-load-operation="${held.operation}"]`).filter({ hasText: filename });
      await row.waitFor({ state: "visible", timeout: 15_000 });
      const task = await row.getAttribute("data-semio-task-manager-task");
      const instance = await row.getAttribute("data-semio-document-load-instance");
      assert.ok(task && instance !== null && /^\d+$/u.test(instance));
      assert.equal(Number(instance), held.instance, "the Tasks row must own the held archive instance");
      assert.notEqual(Number(instance), originalArchive.instance, "the admitted archive must own a new unpublished instance");
      assert.equal(await row.getAttribute("data-semio-document-load-state"), held.state);
      await row.locator("[data-semio-task-manager-cancel]").click({ timeout: 10_000 });
      await page.waitForFunction(() => window.__cadArchiveCancellationProbe.snapshot().outcome !== null, undefined, { timeout: 45_000 });
      const trace = await page.evaluate(() => window.__cadArchiveCancellationProbe.snapshot());
      assert.equal(trace.aborted, true, "the Tasks button must abort the held archive's own signal");
      assert.deepEqual(trace.terminal, { operation: held.operation, state: "cancelled", instance: held.instance });
      assert.equal(trace.outcome, "cancelled", "the archive driver must reach its acknowledged cancellation outcome");
      await page.locator(`[data-semio-task-manager-task="${task}"]`).waitFor({ state: "detached", timeout: 30_000 });
      await view.eventually(async () => assert.ok((await noticesSeen(page))["shell.documentTransfer.import-cancelled"]), 10_000);
      assert.equal(await editor.stableCount(), initialCount);
      const preserved = await exportArchive(page, language);
      assert.equal(preserved.instance, originalArchive.instance, "the current CAD owner changed during cancellation");
      assert.ok(preserved.bytes.equals(originalArchive.bytes), "the prior CAD archive must remain byte-identical");
      await editor.palette(names[language].addObject);
      await view.eventually(async () => assert.equal(await editor.treeCount(), initialCount + 1), 30_000);
      return { task, instance: Number(instance), operation: held.operation, admitted: held.state, terminal: trace.terminal.state, acknowledged: trace.outcome, preservedInstance: preserved.instance, archiveSha256: createHash("sha256").update(preserved.bytes).digest("hex"), before: initialCount, afterEdit: initialCount + 1 };
    });
  } finally {
    await view.context.close();
  }
}

await runJourneys("cad-archive-cancellation-journey", journey);
