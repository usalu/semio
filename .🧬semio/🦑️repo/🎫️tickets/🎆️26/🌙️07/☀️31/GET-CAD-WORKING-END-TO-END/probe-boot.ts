import { awaitBeacon, chromium, out, url } from "./journey-kit.ts";
import { writeFile } from "node:fs/promises";
import { join } from "node:path";

/** 🔬️ Boot probe: loads the cad host once and records console, page errors, failed or 404 requests, the boot beacon and the visible text into `🗑️generated/journey/probe-boot.json`.
 * @see ./journey-kit.ts */
const browser = await chromium.launch();
const page = await (await browser.newContext({ locale: "en-US", viewport: { width: 1800, height: 1100 } })).newPage();
const log: string[] = [], bad: string[] = [];
page.on("console", message => log.push(`${message.type()}: ${message.text()}`.slice(0, 6800)));
page.on("pageerror", error => log.push(`pageerror: ${error.message}\n${error.stack ?? ""}`.slice(0, 6800)));
page.on("response", response => { if (response.status() >= 400) bad.push(`${response.status()} ${response.url()}`); });
page.on("requestfailed", request => bad.push(`failed ${request.url()} ${request.failure()?.errorText}`));
if (process.env.CAD_ARCHIVE_DIAGNOSTICS === "1") await page.addInitScript(() => localStorage.setItem("SEMIO_RUNTIME_DIAGNOSTICS", "1"));
await page.goto(url);
const beacon = await awaitBeacon(page, Date.now() + 240_000);
await page.waitForTimeout(3000);
const dataset = await page.evaluate(() => ({ ...document.documentElement.dataset }));
const text = await page.evaluate(() => document.body.innerText.slice(0, 3000));
await page.screenshot({ path: join(out, "probe-boot.png") });
await writeFile(join(out, "probe-boot.json"), JSON.stringify({ beacon, dataset, text, bad, log: log.slice(0, 80) }, null, 2));
console.log(JSON.stringify({ beacon, dataset, bad: bad.slice(0, 20) }));
await browser.close();
