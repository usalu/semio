import { resolve } from "node:path";
import { chromium } from "playwright";
import { dismissIntroduction } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/🧮️program-matrix/🎛️ui.ts";
import { serveStaticSite } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts";
import { browserArgs } from "../🔬️raster-check-driver.ts";

const { server, origin } = await serveStaticSite(resolve(process.argv[2]!));
const browser = await chromium.launch({ headless: true, args: browserArgs });
try {
  const context = await browser.newContext({ locale: "en-US", viewport: { width: 390, height: 844 }, deviceScaleFactor: 2, isMobile: true, hasTouch: true });
  const page = await context.newPage();
  await page.goto(origin, { waitUntil: "commit", timeout: 90000 });
  await page.waitForSelector("[data-semio-os-ready]", { timeout: 90000 });
  await dismissIntroduction(page);
  const button = page.getByRole("button", { name: "Add pixel layer", exact: true }).filter({ visible: true }).first();
  await button.waitFor({ timeout: 90000 });
  const inspect = () => page.evaluate(() => {
    const b = document.querySelector<HTMLElement>('[data-paint2d-no-layer] button')!, n = b.closest<HTMLElement>('[data-paint2d-no-layer]')!, d = document.querySelector<HTMLElement>('[data-window-id="raster-navigator"][data-slot="mode-dock-tab"]')!;
    const rect = (e: Element) => { const r = e.getBoundingClientRect(); return { x:r.x,y:r.y,width:r.width,height:r.height }; };
    const r = b.getBoundingClientRect(), hit = document.elementFromPoint(r.x+r.width/2,r.y+r.height/2);
    return { button:rect(b), notice:rect(n), dock:rect(d), hit:hit?.outerHTML.slice(0,250) };
  });
  console.log("BEFORE", JSON.stringify(await inspect()));
  await page.locator("[data-paint2d-no-layer]").evaluate((e: HTMLElement) => { e.style.top = "50%"; e.style.transform = "translate(-50%, -50%)"; });
  console.log("CENTER", JSON.stringify(await inspect()));
  await button.tap({ timeout: 10000 });
  console.log("TAP succeeded");
  await context.close();
} finally { await browser.close(); server.closeAllConnections(); server.close(); }
