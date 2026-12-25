/** 📷️ First visits and their reloads: the 3D window has to show the whole model each time, and the reload the same view. Pictures are kept; the verdict is `first-visit-judge.mjs`.
 * usage from the repository root: bun first-visit.mjs <url> <folder for pictures> [visits]; exit 1 names every failed check. */
import { createRequire } from "node:module";
import { mkdirSync } from "node:fs";
import { join, resolve } from "node:path";
import { differences, faults, measure } from "./first-visit-judge.mjs";

const [url, out, visits = "2"] = process.argv.slice(2);
if (!url || !out) { console.error("usage: bun first-visit.mjs <url> <folder for pictures> [visits]"); process.exit(2); }
const folder = resolve(out); mkdirSync(folder, { recursive: true });
const { chromium } = createRequire(process.cwd() + "/package.json")("playwright");
const browser = await chromium.launch({ channel: "chrome", args: ["--enable-gpu", "--use-angle=metal"] });
const failed = [];
const check = (name, wrong) => { console.log(`${wrong.length ? "FAILED" : "ok"} ${name}${wrong.length ? `: ${wrong.join("; ")}` : ""}`); if (wrong.length) failed.push(name); };
for (let run = 1; run <= Number(visits); run += 1) {
  const context = await browser.newContext({ viewport: { width: 1600, height: 1000 }, locale: "en-GB" }), page = await context.newPage();
  const look = async (name) => {
    await page.locator("[data-semio-os-ready]").first().waitFor({ state: "attached", timeout: 120000 }); await page.waitForTimeout(9000);
    const window = await page.locator(`[data-surface-id^="window:"][data-surface-id$='"bim-edit-world"]']`).first().boundingBox();
    if (!window) throw new Error("there is no 3D window");
    const found = measure(await page.screenshot({ path: join(folder, `${name}.png`) }), [window.x, window.y, window.width, window.height]);
    console.log(`${name}: model ${(found.share * 100).toFixed(1)} % at ${found.box?.map((value) => value.toFixed(2)).join(" ")}`);
    check(name, faults(found));
    return found;
  };
  try {
    await page.goto(url); const first = await look(`first-${run}`);
    await page.reload(); const again = await look(`again-${run}`);
    check(`reload-agrees-${run}`, differences(first, again));
  } catch (error) { check(`visit-${run}`, [String(error.message).split("\n")[0].slice(0, 200)]); await page.screenshot({ path: join(folder, `visit-${run}-failed.png`) }).catch(() => {}); }
  await context.close();
}
await browser.close();
console.log(failed.length ? `[first-visit] failed: ${failed.join(", ")}` : "[first-visit] all checks passed");
process.exit(failed.length ? 1 : 0);
