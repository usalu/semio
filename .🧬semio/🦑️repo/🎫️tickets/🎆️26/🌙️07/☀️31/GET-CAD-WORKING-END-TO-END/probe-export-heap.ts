import { writeFile, mkdir } from "node:fs/promises";
import { boot, cad, join, out, panelNames, recordNotices, noticesSeen, runJourneys, session, type Browser, type Page } from "./journey-kit.ts";
const mem = async (page: Page, label: string) => {
  const cdp = await page.context().newCDPSession(page);
  const m = Object.fromEntries((await cdp.send("Performance.getMetrics")).metrics.map(x => [x.name, x.value]));
  const js = await page.evaluate(() => { const p = (performance as unknown as { memory?: { usedJSHeapSize: number; totalJSHeapSize: number } }).memory; return p ? { used: p.usedJSHeapSize, total: p.totalJSHeapSize } : null; });
  console.log("MEM", label, JSON.stringify({ jsHeapMB: Math.round(m.JSHeapUsedSize / 1048576), jsTotalMB: Math.round(m.JSHeapTotalSize / 1048576), perfMemory: js }));
  await cdp.detach();
};
async function journey(browser: Browser, language: "en" | "de") {
  const s = await session(browser, language); const { page, settle } = s; const c = cad(page);
  const dir = join(out, "io-files"); await mkdir(dir, { recursive: true });
  const big = join(dir, "big.obj"); await writeFile(big, `o big\n${"v 1 2 3\n".repeat(2_500_000)}`);
  page.on("download", d => console.log("DOWNLOAD", d.suggestedFilename()));
  page.on("console", m => { if (/export|envelope|refused|error/iu.test(m.text())) console.log("CONSOLE", m.type(), m.text().slice(0, 600)); });
  page.on("crash", () => console.log("PAGE CRASH"));
  page.on("filechooser", ch => { console.log("CHOOSER"); void ch.setFiles([big]); });
  try {
    await boot(s); await c.awaitDocumentLoaded(); await c.openPanel(panelNames[language].artifact); await recordNotices(page);
    await mem(page, "loaded");
    await c.palette(language === "en" ? "Export Document" : "Dokument exportieren", "editor.exportArtifactDocument"); await settle(8000);
    console.log("NOTICES-EXPORT", JSON.stringify(await noticesSeen(page)));
    await mem(page, "after-export");
    if (process.env.OVERSIZE) {
      const before = await page.evaluate(() => document.body.innerText);
      await c.palette(language === "en" ? "Import CAD File" : "CAD-Datei importieren", "editor.loadRawRequest"); await settle(10000);
      const after = await page.evaluate(() => document.body.innerText);
      console.log("OVERSIZE-NEW-TEXT", JSON.stringify(after.split("\n").filter(l => !before.includes(l)).slice(0, 12)), JSON.stringify(await noticesSeen(page)));
      await mem(page, "after-oversize");
    }
  } finally { await s.context.close(); }
}
await runJourneys("probe-export-heap", journey);
