/** 🧪️ Boots the 2D editor on the instrumented site copy and records every console line with time: `node panic-2d-browser.mjs <steps.json> <log>`; serve with `site-serve.py` on 127.0.0.1:6199. */
import { createRequire } from "node:module";
import { readFileSync, appendFileSync, writeFileSync } from "node:fs";
const require = createRequire(new URL("../../../../../../../package.json", import.meta.url));
const { chromium } = require("playwright-core");
const { steps } = JSON.parse(readFileSync(process.argv[2], "utf8"));
const log = process.argv[3];
writeFileSync(log, "");
const started = Date.now();
const write = (...parts) => appendFileSync(log, `${((Date.now() - started) / 1000).toFixed(3)} ${parts.join(" ")}\n`);
const deadline = setTimeout(() => process.exit(2), 280000);
const context = await chromium.launchPersistentContext("", { headless: true, channel: "chromium", args: ["--js-flags=--max-old-space-size=1024", "--enable-unsafe-webgpu", "--use-angle=metal"], viewport: { width: 1440, height: 900 }, colorScheme: "dark", locale: "en-US" });
const page = context.pages()[0] ?? (await context.newPage());
page.on("console", (message) => write(message.type(), message.text().slice(0, 20000)));
page.on("pageerror", (error) => write("pageerror", String(error.stack ?? error)));
try {
  for (const step of steps) {
    if (step.goto) await page.goto(step.goto, { timeout: 60000 });
    if (step.waitFor) await page.waitForSelector(step.waitFor, { timeout: step.timeout ?? 60000 }).catch(() => write("not seen", step.waitFor));
    if (step.click) await page.locator(step.click).first().click({ timeout: 10000 }).catch((error) => write("click failed", step.click, error.message.split("\n")[0]));
    if (step.wait) await page.waitForTimeout(step.wait * 1000);
    if (step.eval) write("eval", JSON.stringify(await page.evaluate(step.eval)));
    if (step.shot) await page.screenshot({ path: step.shot });
  }
} finally {
  clearTimeout(deadline);
  await context.close();
}
