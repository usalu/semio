/** 👀️ First visit of the published site, in a supporting browser and in one without JSPI: what it shows, says and downloads. `visit.ts <en|de> <supported|nojspi> <server-log> <out>` */
import { createRequire } from "node:module";
import { readFileSync, mkdirSync } from "node:fs";
import { join } from "node:path";

const { chromium } = createRequire("/Users/ueli/.l/3f08/xlsx-site/🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript/package.json")("playwright") as typeof import("playwright");
const [locale, mode, log, out] = process.argv.slice(2) as [string, string, string, string];
mkdirSync(out, { recursive: true });
const before = readFileSync(log, "utf8").length;
const browser = await chromium.launch({ args: ["--use-angle=swiftshader", "--in-process-gpu", "--disable-accelerated-2d-canvas"] });
const page = await browser.newPage({ locale: locale === "de" ? "de-DE" : "en-US", viewport: { width: 1280, height: 800 } });
const faults: string[] = [];
page.on("pageerror", (error) => faults.push(error.message.slice(0, 300)));
page.on("console", (message) => { if (message.type() === "error") faults.push(message.text().slice(0, 300)); });
if (mode === "nojspi") await page.addInitScript(() => { delete (WebAssembly as any).Suspending; delete (WebAssembly as any).promising; });
const started = Date.now();
await page.goto("http://127.0.0.1:6290/");
if (mode === "nojspi") await page.waitForTimeout(15_000);
else {
  await page.waitForTimeout(1000);
  await page.screenshot({ path: join(out, `loading-${locale}.png`) });
  await page.locator("#root [data-ui-node-id]").first().waitFor({ timeout: 420_000 }).catch((error) => faults.push("not ready: " + String(error).slice(0, 300)));
  await page.waitForTimeout(15_000);
}
const alerts = await page.evaluate(() => [...document.querySelectorAll('[role="alert"]')].filter((node) => (node as HTMLElement).offsetParent !== null || getComputedStyle(node).position === "fixed").map((node) => node.textContent?.slice(0, 500)));
const rows = readFileSync(log, "utf8").slice(before).trim().split("\n").filter(Boolean).map((line) => line.split(" "));
const notFound = rows.filter((row) => row[0] !== "200").map((row) => row[2]);
const passed = mode === "nojspi" ? alerts.some((alert) => alert?.includes("Firefox 153")) : notFound.length === 0 && alerts.length === 0 && !faults.some((fault) => fault.startsWith("not ready") || fault.startsWith("program load failed") || fault.includes("Failed to load resource"));
if (!passed) process.exitCode = 1;
console.log(JSON.stringify({ passed, locale, mode, seconds: Math.round((Date.now() - started) / 1000), title: await page.title(), lang: await page.evaluate(() => document.documentElement.lang), alerts, requests: rows.length, sentBytes: rows.reduce((sum, row) => sum + Number(row[1]), 0), notFound, faults: faults.slice(0, 12), text: (await page.locator("body").innerText()).slice(0, 900) }));
await page.screenshot({ path: join(out, `${mode}-${locale}.png`) });
await browser.close();
