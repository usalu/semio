import { chromium } from "playwright";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);
const { server, origin } = await serveStaticSite(resolve(process.argv[2]));
const browser = await chromium.launch();
const strategies = ["", ".viewport-column { top: 12px }", ".viewport-column { position: static }"];
try {
  for (const style of strategies) {
    const page = await browser.newPage();
    try {
      await page.goto(origin);
      if (style) await page.addStyleTag({ content: style });
      await page.locator("#language").selectOption("en");
      await page.locator("#sample").click();
      await page.locator("#entity").selectOption("16");
      const view = page.locator("#view");
      const geometry = () => view.evaluate((canvas: HTMLCanvasElement) => {
        const { x, y, width, height } = canvas.getBoundingClientRect();
        return { x, y, width, height, image: canvas.toDataURL(), windowTop: scrollY, innerWidth, documentWidth: document.documentElement.clientWidth };
      });
      const firstScreenshot = await view.screenshot();
      const { image: first, ...before } = await geometry();
      await page.locator("#hide-selection").click();
      await page.locator("#name").fill("Edited while hidden");
      await page.locator("#apply").click();
      await page.locator("#undo").click();
      await page.locator("#show-hidden").click();
      const finalScreenshot = await view.screenshot();
      const { image: final, ...after } = await geometry();
      console.log(JSON.stringify({ style, before, after, canvasExact: first === final, screenshotExact: firstScreenshot.equals(finalScreenshot) }));
    } finally { await page.close(); }
  }
} finally {
  await browser.close();
  await closeStaticSite(server);
}
