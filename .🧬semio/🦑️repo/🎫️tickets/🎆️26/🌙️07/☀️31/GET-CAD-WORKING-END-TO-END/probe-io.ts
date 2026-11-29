import { assert, boot, cad, join, names, panelNames, out, recordNotices, noticesSeen, runJourneys, session, type Browser } from "./journey-kit.ts";
import { writeFile } from "node:fs/promises";
async function journey(browser: Browser, language: "en" | "de") {
  const s = await session(browser, language);
  const { page, settle } = s; const n = names[language], c = cad(page);
  page.on("filechooser", () => console.log("FILECHOOSER"));
  page.on("download", d => console.log("DOWNLOAD", d.suggestedFilename()));
  try {
    await boot(s); await c.awaitDocumentLoaded(); await c.openPanel(panelNames[language].artifact);
    await recordNotices(page);
    for (const cmd of (process.env.CMDS ?? "").split("|")) {
      console.log("CMD", cmd);
      await c.palette(cmd); await settle(2500);
      const dlg = await page.evaluate(() => [...document.querySelectorAll("[role=dialog],form,input[type=file]")].map(e => e.tagName + ":" + (e.getAttribute("aria-label") ?? "") + ":" + (e as HTMLElement).innerText?.slice(0, 300)));
      console.log("DIALOGS", JSON.stringify(dlg), JSON.stringify(await noticesSeen(page)));
      await s.shot("probe-" + cmd.replace(/\W/g, "_"));
      await page.keyboard.press("Escape"); await settle(500);
    }
  } finally { await s.context.close(); }
}
await runJourneys("probe-io", journey);
