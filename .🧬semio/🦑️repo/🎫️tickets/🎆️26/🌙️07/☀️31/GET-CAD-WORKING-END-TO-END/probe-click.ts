import { writeFile, mkdir } from "node:fs/promises";
import { boot, cad, join, out, panelNames, recordNotices, noticesSeen, runJourneys, session, type Browser } from "./journey-kit.ts";
const obj = "o tri\nv 0 0 0\nv 1000 0 0\nv 0 1000 0\nv 0 0 1000\nf 1 2 3\nf 1 2 4\nf 1 3 4\nf 2 3 4\n";
async function journey(browser: Browser, language: "en" | "de") {
  const s = await session(browser, language);
  const { page, settle } = s; const c = cad(page);
  const dir = join(out, "io-files"); await mkdir(dir, { recursive: true }); const good = join(dir, "tetra.obj"); await writeFile(good, obj);
  page.on("filechooser", async ch => { console.log("FILECHOOSER multiple=" + ch.isMultiple()); await ch.setFiles([good]); });
  page.on("download", d => console.log("DOWNLOAD", d.suggestedFilename()));
  try {
    await boot(s); await c.awaitDocumentLoaded(); await c.openPanel(panelNames[language].artifact);
    await recordNotices(page);
    for (const [q, id] of (process.env.CL ?? "").split("|").map(x => x.split("="))) {
      const before = await c.treeCount();
      await page.evaluate(() => { (document.activeElement as HTMLElement)?.blur(); document.body.focus(); });
      await page.keyboard.press("Meta+p");
      await page.locator("[role='dialog'] [data-slot='command-input']").first().waitFor({ state: "visible", timeout: 15000 });
      await page.keyboard.type(q); await settle(1500);
      const item = page.locator(`[data-command-item-id$="${id}"]`).first();
      console.log("ITEM", id, await item.count());
      await item.click(); await settle(3000);
      const dlg = await page.evaluate(() => [...document.querySelectorAll("[role=dialog],form,[data-slot*=popover],[data-slot*=args],input[type=file]")].map(e => e.tagName + "/" + e.getAttribute("data-slot") + ":" + (e as HTMLElement).innerText?.replace(/\s+/g," ").slice(0, 300)));
      console.log("RESULT", q, "tree", before, "->", await c.treeCount(), JSON.stringify(dlg), JSON.stringify(await noticesSeen(page)));
      await s.shot("click-" + id); 
      await page.keyboard.press("Escape"); await settle(800);
    }
  } finally { await s.context.close(); }
}
await runJourneys("probe-click", journey);
