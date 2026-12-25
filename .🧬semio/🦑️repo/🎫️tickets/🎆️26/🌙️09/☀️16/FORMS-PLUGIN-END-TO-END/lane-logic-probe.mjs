/** 🔭️ Boots the running Forms site headless, runs one step module `(page, log, out)` and keeps screenshots under `🗑️generated/logic-site`. */
import { createRequire } from "node:module";
import { join, resolve } from "node:path";
const repository = join(import.meta.dirname, "../../../../../../..");
const { chromium } = createRequire(join(repository, "package.json"))("@playwright/test");
const out = join(import.meta.dirname, "🗑️generated/logic-site");
const browser = await chromium.launch({ channel: "chrome", headless: true, args: ["--use-angle=metal", "--enable-gpu", "--ignore-gpu-blocklist"] });
const context = await browser.newContext({ viewport: { width: 1600, height: 1000 }, locale: process.env.PROBE_LOCALE ?? "en-US", acceptDownloads: true });
const page = await context.newPage();
page.setDefaultTimeout(15000);
const log = (...parts) => console.log(...parts);
page.on("pageerror", error => log("pageerror", String(error).slice(0, 300)));
try {
  await page.goto("http://127.0.0.1:6059/", { waitUntil: "domcontentloaded" });
  await page.locator("html[data-semio-os-ready], [data-shell-ready]").first().waitFor({ state: "attached", timeout: 180000 });
  await page.waitForTimeout(6000);
  await (await import(resolve(process.argv[2]))).default(page, log, out);
} catch (error) { log("failed", String(error.message ?? error).slice(0, 1500)); await page.screenshot({ path: join(out, "failed.png") }).catch(() => {}); }
await browser.close();
