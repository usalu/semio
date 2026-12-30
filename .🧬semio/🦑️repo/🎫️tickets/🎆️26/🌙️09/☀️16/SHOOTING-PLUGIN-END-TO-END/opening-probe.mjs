/** 🔬️ Prints when the opening cover of the published bundle goes up and down and when the drawing appears. Usage: bun opening-probe.mjs <origin> [seconds] */
import { loadPlaywrightV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧰️tools/🟦️.ts";
import { findWorkspaceRoot } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { browserLaunchOptionsV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🟦️.ts";
const [origin, seconds = "8"] = process.argv.slice(2);
const { chromium } = await loadPlaywrightV1(findWorkspaceRoot());
const browser = await chromium.launch({ ...browserLaunchOptionsV1(), ...process.env.SEMIO_PROBE_GPU ? { args: ["--use-angle=metal", "--ignore-gpu-blocklist"] } : {}, channel: "chromium" });
const page = await (await browser.newContext({ locale: "en-US", viewport: { width: 1600, height: 1000 } })).newPage();
await page.addInitScript(() => {
  let cover = false, drawing = false;
  const say = what => console.log(`PROBE ${Math.round(performance.now())} ${what}`);
  new MutationObserver(() => {
    const now = document.querySelector("[data-semio-document-switch]");
    if (!!now !== cover) { cover = !!now; say(cover ? `cover up: ${now.textContent.slice(0, 60)}` : "cover down"); }
    if (!drawing && document.querySelector(".semio-icon-render-host img")) { drawing = true; say("drawing shown"); }
  }).observe(document, { subtree: true, childList: true });
});
page.on("console", message => { if (message.text().startsWith("PROBE") || message.text().includes("os-shell")) console.log(message.text().slice(0, 200)); });
await page.goto(origin, { waitUntil: "domcontentloaded" });
await page.waitForTimeout(Number(seconds) * 1000);
await browser.close();
