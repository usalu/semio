import { chromium } from "playwright";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);
const { server, origin } = await serveStaticSite(resolve(process.argv[2]));
const browser = await chromium.launch();
try {
  for (const [label, width, height, touch] of [["desktop", 1440, 1000, false], ["mobile", 390, 844, true]] as const) {
    const page = await browser.newPage({ viewport: { width, height }, hasTouch: touch, isMobile: touch });
    try {
      await page.goto(origin);
      await page.locator("#language").selectOption("en");
      await page.locator("#sample").click();
      await page.locator("#entity").selectOption("16");
      await page.locator("#view").screenshot();
      await page.screenshot({ path: join(import.meta.dirname, "🗑️generated", "ifc-visual-" + label + ".png"), fullPage: true });
    } finally { await page.close(); }
  }
} finally {
  await browser.close();
  await closeStaticSite(server);
}
