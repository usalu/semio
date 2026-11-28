import { runSteps, session, unfoldActionsRail } from "./journey-kit.ts";
import type { Browser } from "playwright";
import { join } from "node:path";
const content = join(import.meta.dir, "🗑️generated/fixtures/content.pdf");
const sleep = (ms: number) => new Promise(r => setTimeout(r, ms));
async function explore(browser: Browser) {
  const pane = await session(browser, "en-US", "explore12");
  try {
    await pane.open(content);
    await sleep(3000);
    await unfoldActionsRail(pane.page);
    console.log(JSON.stringify(await pane.page.evaluate(() => [...new Set([...document.querySelectorAll('[data-slot="window-action-pane"] [id^="action."]')].map(e => e.id))].filter(id => /select|clear|granular|mode|copy|cut|paste/i.test(id)))));
    const hash = async () => (await pane.canvasHash()).join();
    const forms = async (id: string) => { await pane.press(id); await sleep(1200); return pane.page.evaluate((camel) => [...document.querySelectorAll(`[id*="action.${camel}."]`)].map(e => `${e.tagName}:${e.id.split("action.")[1]}:${(e as HTMLInputElement).value ?? ""}`).filter(l => /arg|execute/.test(l)).slice(0, 12), id); };
    const base = await hash();
    const box = await pane.page.evaluate(() => { const r = document.querySelector("canvas")!.getBoundingClientRect(); return [r.left, r.top, r.width]; });
    console.log("canvas width", box[2]);
    console.log("setSelectionMode form", JSON.stringify(await forms("setSelectionMode")));
    console.log("setInteractionGranularity form", JSON.stringify(await forms("setInteractionGranularity")));
    await pane.press("selectAll"); await sleep(2500); const all = await hash(); console.log("selectAll changed canvas", all !== base);
    await pane.press("clearSelection"); await sleep(2500); const cleared = await hash(); console.log("clear restores canvas", cleared === base);
    await pane.shot("explore12");
  } finally { await pane.context.close(); }
}
await runSteps(["explore"], { explore });
