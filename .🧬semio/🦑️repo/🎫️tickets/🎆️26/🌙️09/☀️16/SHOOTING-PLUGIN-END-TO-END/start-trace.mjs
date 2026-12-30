/** 🔬️ Records a browser timeline of a cold start of the published bundle. Usage: bun start-trace.mjs <origin> <trace.json> [seconds] */
import { loadPlaywrightV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧰️tools/🟦️.ts";
import { findWorkspaceRoot } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { browserLaunchOptionsV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🟦️.ts";
const [origin, out, seconds = "4"] = process.argv.slice(2);
const { chromium } = await loadPlaywrightV1(findWorkspaceRoot());
const browser = await chromium.launch({ ...browserLaunchOptionsV1(), channel: "chromium" });
const page = await (await browser.newContext({ locale: "en-US", viewport: { width: 1600, height: 1000 } })).newPage();
page.on("console", message => { if (message.text().includes("not-calm")) console.log(message.text()); });
await browser.startTracing(page, { path: out, categories: ["devtools.timeline", "disabled-by-default-devtools.timeline", "toplevel", "v8.execute", "blink.user_timing", "gpu"] });
await page.goto(origin, { waitUntil: "domcontentloaded" });
await page.locator(".semio-icon-render-host img").first().waitFor({ timeout: 120_000 });
console.log("drawing shown", Math.round(await page.evaluate(() => performance.now())));
await page.waitForTimeout(Number(seconds) * 1000);
await browser.stopTracing();
await browser.close();
