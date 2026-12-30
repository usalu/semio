/** 🔭️ Third walk: every content export in a fresh session, theme through its command, and the failing script request: <bun> <this file> <packed site> <screenshot folder>. */
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";
import { browserArgs } from "../🔬️raster-check-driver.ts";
import { dismissIntroduction } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/🧮️program-matrix/🎛️ui.ts";
import { serveStaticSite } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts";

const [site, shots] = process.argv.slice(2).map((path) => resolve(path));
const { server, origin } = await serveStaticSite(site!);
const browser = await chromium.launch({ headless: true, args: browserArgs });
const context = await browser.newContext({ locale: "en-US", viewport: { width: 1400, height: 900 } });
await context.addInitScript({ path: fileURLToPath(new URL("acceptance-harness.js", import.meta.url)) });
const page = await context.newPage();
context.on("requestfailed", (request) => console.log(`REQUEST FAILED ${decodeURIComponent(new URL(request.url()).pathname)} ${request.failure()?.errorText}`));
context.on("response", (response) => { if (response.status() >= 400) console.log(`HTTP ${response.status()} ${decodeURIComponent(new URL(response.url()).pathname)}`); });
page.on("console", (message) => { if (message.type() === "error") console.log(`CONSOLE error: ${message.text().split("\n")[0]!.slice(0, 400)}`); });
const banner = async () => String(await page.evaluate(`[...document.querySelectorAll('[data-notice-code],[role=alert]')].map(n => n.textContent.trim()).filter(Boolean).slice(0, 2).join(" | ")`));
const within = <T,>(work: Promise<T>, milliseconds: number) => Promise.race([work, new Promise<string>((done) => setTimeout(() => done(`no result within ${milliseconds / 1000} s`), milliseconds))]);
try {
  await page.goto(origin, { waitUntil: "commit" });
  await (await page.waitForFunction(() => document.querySelector("[data-semio-os-ready],[data-semio-os-error]"), undefined, { polling: 250, timeout: 120_000 })).dispose();
  await dismissIntroduction(page);
  await page.waitForTimeout(10_000);
  for (const kind of ["PNG", "JPEG", "SVG", "PDF", "WebP", "TIFF", "BMP", "GIF", "JSON"]) console.log(`EXPORT ${kind}: ${String(await within(page.evaluate(`window.__h.exportAs(${JSON.stringify(kind)}).then(f => f ? f[0] + " " + f[1].size + " bytes" : "no file")`).then(String).catch((error) => error.message.split("\n")[0]), 12_000)).slice(0, 200)} ${await banner()}`);
  const background = () => page.evaluate("getComputedStyle(document.body).backgroundColor + ' dark=' + document.documentElement.classList.contains('dark')");
  const before = await background();
  await page.emulateMedia({ colorScheme: "dark" });
  await page.waitForTimeout(3000);
  console.log(`THEME system dark: ${before} -> ${await background()}`);
  await page.getByRole("button", { name: "View", exact: true }).or(page.getByRole("menubar").getByRole("menuitem", { name: "View", exact: true })).first().click({ timeout: 8000 });
  await page.getByRole("menuitem", { name: /Set Theme/u }).first().click({ timeout: 6000 });
  await page.waitForTimeout(2000);
  await page.screenshot({ path: join(shots!, "c01-set-theme.png") });
  console.log(`THEME command opened; screenshot ${join(shots!, "c01-set-theme.png")}`);
} finally {
  await browser.close();
  server.closeAllConnections();
  server.close();
}
