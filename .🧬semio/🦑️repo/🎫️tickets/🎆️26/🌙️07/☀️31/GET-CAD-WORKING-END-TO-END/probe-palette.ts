import { boot, cad, names, panelNames, recordNotices, noticesSeen, runJourneys, session, type Browser } from "./journey-kit.ts";
async function journey(browser: Browser, language: "en" | "de") {
  const s = await session(browser, language);
  const { page, settle } = s; const c = cad(page);
  page.on("filechooser", () => console.log("FILECHOOSER"));
  page.on("download", d => console.log("DOWNLOAD", d.suggestedFilename()));
  try {
    await boot(s); await c.awaitDocumentLoaded(); await c.openPanel(panelNames[language].artifact);
    await recordNotices(page);
    for (const q of (process.env.QS ?? "").split("|")) {
      await page.evaluate(() => { (document.activeElement as HTMLElement)?.blur(); document.body.focus(); });
      await page.keyboard.press("Meta+p");
      const input = page.locator("[role='dialog'] [data-slot='command-input']").first();
      await input.waitFor({ state: "visible", timeout: 15000 });
      await page.keyboard.type(q); await settle(2500);
      const opts = await page.getByRole("option").evaluateAll(es => es.map(e => (e as HTMLElement).innerText.replace(/\s+/g," ") + " #" + e.getAttribute("data-command-item-id") + (e.getAttribute("aria-selected")==="true"?" [SEL]":"")));
      console.log("Q", q, JSON.stringify(opts));
      await page.keyboard.press("Escape"); await settle(1200); console.log('dialogs left', await page.locator("[role='dialog']").count());
    }
  } finally { await s.context.close(); }
}
await runJourneys("probe-palette", journey);
