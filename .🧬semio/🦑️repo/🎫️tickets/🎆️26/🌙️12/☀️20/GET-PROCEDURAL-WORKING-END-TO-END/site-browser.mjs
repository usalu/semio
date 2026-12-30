/** 🧪️ One headless Chromium against the trial on 127.0.0.1:6199: `node site-browser.mjs <steps.json>`; steps are `{goto|click|wait|shot|eval|offline|viewport|scheme}`. */
import { createRequire } from "node:module";
import { readFileSync } from "node:fs";
const require = createRequire(new URL("../../../../../../../package.json", import.meta.url));
const { chromium } = require("playwright-core");
const { steps, viewport = { width: 1440, height: 900 }, scheme = "dark", locale = "en-US", profile } = JSON.parse(readFileSync(process.argv[2], "utf8"));
const deadline = setTimeout(() => { console.log("TIMEOUT"); process.exit(2); }, 280000);
const options = { headless: true, channel: "chromium", args: ["--js-flags=--max-old-space-size=1024", "--enable-unsafe-webgpu", "--use-angle=metal"], viewport, colorScheme: scheme, locale };
const context = await chromium.launchPersistentContext(profile ?? "", options);
const page = context.pages()[0] ?? (await context.newPage());
const started = Date.now();
const stamp = () => ((Date.now() - started) / 1000).toFixed(1);
page.on("console", (message) => ["error", "warning"].includes(message.type()) && console.log(stamp(), message.type(), message.text().slice(0, 400)));
page.on("pageerror", (error) => console.log(stamp(), "pageerror", String(error).slice(0, 400)));
try {
  for (const step of steps) {
    if (step.goto) await page.goto(step.goto, { timeout: 60000 });
    if (step.click) await page.locator(step.click).first().click({ timeout: 30000 }).catch((error) => console.log("click failed", step.click, error.message.split("\n")[0]));
    if (step.waitFor) await page.waitForSelector(step.waitFor, { timeout: step.timeout ?? 60000 }).catch(() => console.log("not seen", step.waitFor));
    if (step.wait) await page.waitForTimeout(step.wait * 1000);
    if (step.offline !== undefined) await context.setOffline(step.offline);
    if (step.eval) console.log(stamp(), "eval", JSON.stringify(await page.evaluate(step.eval)));
    if (step.shot) await page.screenshot({ path: step.shot });
  }
} finally {
  clearTimeout(deadline);
  await context.close();
}
