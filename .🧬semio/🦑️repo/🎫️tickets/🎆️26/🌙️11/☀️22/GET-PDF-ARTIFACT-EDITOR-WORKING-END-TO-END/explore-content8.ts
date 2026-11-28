import { runSteps, session } from "./journey-kit.ts";
import type { Browser } from "playwright";
import { join } from "node:path";
const content = join(import.meta.dir, "🗑️generated/fixtures/content.pdf");
const sleep = (ms: number) => new Promise(r => setTimeout(r, ms));
const MODE = process.env.MODE ?? "none";
async function explore(browser: Browser) {
  const pane = await session(browser, "en-US", "explore8");
  try {
    await pane.open(content);
    await sleep(3000);
    const fields = () => pane.page.evaluate(() => Object.fromEntries([...document.querySelectorAll('[id^="window:pdf.object/pdf-object-"]')].filter(e => e.tagName === "INPUT").map(e => [e.id.replace("window:pdf.object/pdf-object-", ""), (e as HTMLInputElement).value])));
    const clickCss = async (x: number, y: number) => { const b = await pane.page.evaluate(() => { const r = document.querySelector("canvas")!.getBoundingClientRect(); return [r.left, r.top]; }); await pane.page.mouse.click(b[0] + x, b[1] + 792 - y); for (let i = 0; i < 20 && Object.keys(await fields()).length < 2; i++) await sleep(300); };
    const shortcut = async (k: string) => { await pane.page.evaluate(() => (document.activeElement as HTMLElement | null)?.blur()); await pane.page.keyboard.press(k); await sleep(1500); };
    const commit = async (key: string, value: string) => { const i = pane.page.locator(`[id="window:pdf.object/pdf-object-${key}"]`); await i.fill(value); await i.press("Enter"); await sleep(2500); };
    await clickCss(120, 726);
    if (MODE === "edit") await commit("x", "150");
    if (MODE === "undo") { await commit("x", "150"); await shortcut("ControlOrMeta+z"); }
    if (MODE === "undoredo") { await commit("x", "150"); await shortcut("ControlOrMeta+z"); await shortcut("ControlOrMeta+Shift+z"); }
    if (MODE === "railboth") { await commit("x", "150"); await pane.press("undo"); await sleep(1500); await pane.press("redo"); await sleep(1500); }
    if (MODE === "kbundo-railredo") { await commit("x", "150"); await shortcut("ControlOrMeta+z"); await pane.press("redo"); await sleep(1500); }
    if (MODE === "railundo-kbredo") { await commit("x", "150"); await pane.press("undo"); await sleep(1500); await shortcut("ControlOrMeta+Shift+z"); }
    if (MODE === "railundo") { await commit("x", "150"); await pane.press("undo"); await sleep(1500); }
    const before = (await pane.notices()).length;
    await clickCss(172, 592);
    await commit("width", "150");
    console.log(MODE, "fields", JSON.stringify(await fields()).slice(0, 90), "hash", (await pane.canvasHash()).join());
  } finally { await pane.context.close(); }
}
await runSteps(["explore"], { explore });
