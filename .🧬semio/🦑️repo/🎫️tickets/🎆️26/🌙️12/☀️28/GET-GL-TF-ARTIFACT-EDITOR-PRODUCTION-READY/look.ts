import { existsSync, mkdirSync } from "node:fs";
import { resolve } from "node:path";
import { chromium } from "playwright";
/** 👀️ Opens a built site, records every message and takes timed screenshots. */
const { serveStaticSite, closeStaticSite } = await import(resolve(process.cwd(), "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts"));
const [folder, out, ...marks] = process.argv.slice(2);
mkdirSync(out!, { recursive: true });
const { server, origin } = await serveStaticSite(folder);
const browser = await chromium.launch({ headless: true, channel: existsSync(chromium.executablePath()) ? undefined : "chrome" });
try {
  const page = await (await browser.newContext({ locale: "en-US", viewport: { width: 1440, height: 900 } })).newPage(), start = performance.now(), at = () => `${((performance.now() - start) / 1000).toFixed(1)}s`;
  page.on("pageerror", (error) => console.log(at(), "PAGEERROR", (error.stack ?? error.message).slice(0, 1200)));
  page.on("console", (message) => console.log(at(), "CONSOLE", message.type(), message.text().slice(0, 700)));
  page.on("requestfailed", (request) => console.log(at(), "FAILED", request.url(), request.failure()?.errorText));
  page.on("response", (response) => { if (response.status() >= 400) console.log(at(), "HTTP", response.status(), response.url()); });
  await page.goto(origin, { waitUntil: "domcontentloaded" });
  void page.locator("[data-semio-os-ready]").first().waitFor({ state: "attached", timeout: 180_000 }).then(() => console.log(at(), "READY"), () => console.log(at(), "NOT READY"));
  void page.locator(".semio-world-3d-host canvas").first().waitFor({ state: "visible", timeout: 180_000 }).then(() => console.log(at(), "CANVAS"), () => console.log(at(), "NO CANVAS"));
  for (const mark of marks.map(Number)) {
    await page.waitForTimeout(Math.max(0, mark * 1000 - (performance.now() - start)));
    await page.screenshot({ path: `${out}/${mark}.png` });
    console.log(at(), "BODY", (await page.locator("body").innerText()).slice(0, 900).replaceAll("\n", " / "));
  }
} finally { await browser.close(); await closeStaticSite(server); }
