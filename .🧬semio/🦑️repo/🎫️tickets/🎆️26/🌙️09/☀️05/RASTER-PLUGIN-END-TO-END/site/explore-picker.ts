/** 🔎️ Lists what the example picker offers in a served bundle: <bun> <this file> <site folder> <screenshot>. */
import { resolve } from "node:path";
import { chromium } from "playwright";
import { browserArgs } from "../🔬️raster-check-driver.ts";
import { dismissIntroduction } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/🧮️program-matrix/🎛️ui.ts";
import { serveStaticSite } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts";

const { server, origin } = await serveStaticSite(resolve(process.argv[2]!));
const browser = await chromium.launch({ headless: true, args: browserArgs });
try {
  const page = await (await browser.newContext({ locale: "en-US", viewport: { width: 1400, height: 900 } })).newPage();
  page.on("pageerror", (error) => console.log(`PAGEERROR ${error.message.slice(0, 300)}`));
  page.on("console", (message) => { if (message.type() === "error") console.log(`CONSOLE ${message.text().slice(0, 300)}`); });
  await page.goto(origin, { waitUntil: "commit" });
  await page.waitForFunction(() => document.querySelector("[data-semio-os-ready],[data-semio-os-error]"), undefined, { polling: 250, timeout: 90_000 });
  await dismissIntroduction(page);
  await page.waitForTimeout(3000);
  const picker = page.getByRole("combobox", { name: "Example", exact: true }).filter({ visible: true }).first();
  console.log("picker shows", await picker.evaluate((node) => (node as HTMLInputElement).value || node.textContent));
  await picker.press("ArrowDown");
  await page.waitForTimeout(1500);
  console.log("options", JSON.stringify(await page.getByRole("option").allTextContents()), "listboxes", await page.getByRole("listbox").count());
  await page.screenshot({ path: resolve(process.argv[3]!) });
} finally {
  await browser.close();
  server.closeAllConnections();
  server.close();
}
