/** 🔬️ Ctrl+1 right after the page preview closes, with 0.3 s and 3 s between, and without a preview before it: where the focus goes and what took it. */
import { log } from "./log.ts";
export default async (j: any) => {
  const parts: string[] = [], read = await log(j);
  const at = () => j.page.evaluate(() => { const e = document.activeElement; return e?.closest('[role="gridcell"]') ? `cell ${e.tagName}` : `${e?.tagName} ${e?.id}`; });
  for (const [name, preview, pause] of [["no preview", false, 300], ["preview, 3 s", true, 3_000], ["preview, at once", true, 0]] as const) {
    await j.select("Data", "B4"); await j.page.waitForTimeout(500);
    if (preview) { await j.page.keyboard.press("ControlOrMeta+p"); const shut = j.page.getByRole("button", { name: "Close preview" }).first(); await shut.waitFor({ timeout: 15_000 }); await shut.scrollIntoViewIfNeeded(); await shut.click({ timeout: 5_000 }); await shut.waitFor({ state: "detached", timeout: 15_000 }); await j.page.waitForTimeout(pause); await j.select("Data", "B4"); await j.page.waitForTimeout(400); }
    await read(); const before = await at(); await j.page.keyboard.press("ControlOrMeta+1"); await j.page.waitForTimeout(1_500);
    parts.push(`== ${name}: ${before} -> ${await at()}\n${(await read()).split("\n").slice(0, 25).join("\n")}`);
    await j.shot(`after-${name.replace(/\W+/gu, "-")}`); await j.page.keyboard.press("Escape"); await j.page.waitForTimeout(500);
    const chip = j.page.locator('[data-slot="window"]').filter({ has: j.page.locator("[data-cell-grid]") }).locator('[data-slot="window-pane-chrome-toggle"]').first(); if (await chip.getAttribute("aria-expanded") === "true") await chip.click(); await j.page.waitForTimeout(500);
  }
  return parts.join("\n");
};
