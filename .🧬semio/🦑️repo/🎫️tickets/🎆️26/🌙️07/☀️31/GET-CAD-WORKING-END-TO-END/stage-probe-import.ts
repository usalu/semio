import { boot, cad, names, noticesSeen, runJourneys, session, type Browser } from "./journey-kit.ts";

/** 🔬️ Probe: runs the Import CAD File picker row from the palette and records filechooser, notices and console faults.
 * @see ./journey-kit.ts */
async function journey(browser: Browser, language: "en" | "de") {
  const s = await session(browser, language), { page, step, settle } = s, c = cad(page), n = names[language];
  try {
    await boot(s); await c.awaitDocumentLoaded();
    await step("loadRawRequest row runs", async () => {
      let chooser = false; page.on("filechooser", () => { chooser = true; });
      const ids = await (async () => { await page.keyboard.press(process.platform === "darwin" ? "Meta+p" : "Control+p"); await page.keyboard.type(n.importFile); await settle(1500); const r = await page.getByRole("option").evaluateAll(rows => rows.map(row => `${row.getAttribute("data-command-item-id")}|${row.textContent?.slice(0, 40)}|${row.getAttribute("aria-selected")}`)); await page.keyboard.press("Escape"); return r; })();
      await c.palette(n.loadRaw, "editor.loadRawRequest");
      await settle(5000);
      return { chooser, ids, notices: await noticesSeen(page), dialogOpen: await page.locator("[role='dialog']").count(), input: await page.locator("input[type=file]").count() };
    });
  } finally { await s.context.close(); }
}
await runJourneys("stage-probe-import", journey);
