/** 🧱️ Are walls lost when one draws right after select all + Delete? Demo House, then four walls typed as points without spaces after a pause of 0, 1 and 8 s, the stored walls read from an IFC4 export, every
 * notice about a changed document kept. usage from the repository root: bun redraw-probe.mjs <url> <folder> [runs per pause]. */
import { createRequire } from "node:module";
import { mkdirSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { createDriver } from "../bim-editor-driver.ts";
import { readHouse } from "./ifc-walls.mjs";

const [url, out, runs = "2"] = process.argv.slice(2), folder = resolve(out), points = ["0,0", "10<0", "6<90", "10<180", "6<270"], rows = [];
const { chromium } = createRequire(process.cwd() + "/package.json")("playwright");
const browser = await chromium.launch({ channel: "chrome", args: ["--enable-gpu", "--use-angle=metal"] });
for (const [name, steps] of [["typed", ["load", "focus", "arm", "first", "second", "third", "escape"]], ["typed-slowly", ["load", "focus", "arm", "wait", "first", "wait", "second"]], ["clicked", ["load", "focus", "arm", "clickA", "clickB", "clickC", "escape"]]]) {
  const context = await browser.newContext({ viewport: { width: 1600, height: 1000 }, locale: "en-GB" });
  const page = await context.newPage(), driver = createDriver(page, url, folder, "en"), row = { name, seen: [] }; page.setDefaultTimeout(10000); rows.push(row);
  const at = async (fx, fy) => { await page.mouse.click(...(await driver.within("plan", fx, fy))); };
  const act = { load: async () => { await page.goto(url); await page.locator("[data-semio-os-ready]").first().waitFor({ state: "attached", timeout: 90000 }); await page.waitForTimeout(8000); }, focus: () => driver.focus("plan"), arm: () => driver.arm("w"), wait: () => page.waitForTimeout(6000), first: () => driver.enter("0,-3"), second: () => driver.enter("4<0"), third: () => driver.enter("2<90"), clickA: () => at(0.2, 0.75), clickB: () => at(0.7, 0.75), clickC: () => at(0.7, 0.85), escape: () => driver.idle() };
  try {
    mkdirSync(folder, { recursive: true });
    for (const step of steps) {
      await act[step](); await page.waitForTimeout(3000);
      const shown = await page.getByText(/changed while/u).count();
      row.seen.push(`${step}:${shown ? "notice" : "-"}`);
      if (shown) { await page.screenshot({ path: join(folder, `${name}-${step}.png`) }); await page.getByRole("button", { name: /^(Close|Schließen)$/u }).first().click().catch(() => {}); await page.waitForTimeout(500); }
    }
  } catch (error) { row.stopped = String(error.message).split("\n")[0]; }
  console.log(JSON.stringify(row));
  await context.close();
}
writeFileSync(join(folder, "redraw.json"), JSON.stringify(rows, null, 1));
await browser.close();
