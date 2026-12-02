import { chromium } from "/Users/ueli/Documents/semio/node_modules/playwright-core/index.mjs";
const [, , base, out, ...jobs] = process.argv;
const viewports = { desktop: { width: 1440, height: 900 }, mobile: { width: 390, height: 844 }, tablet: { width: 820, height: 1180 }, landscape: { width: 844, height: 390 } };
const browser = await chromium.launch({ executablePath: "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome", headless: true, args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--ignore-gpu-blocklist"] });
for (const job of jobs) {
  const [name, viewport, hash, scheme = "dark", wait = "1500", lang = "en"] = job.split("|");
  const context = await browser.newContext({ viewport: viewports[viewport], deviceScaleFactor: 1, colorScheme: scheme, hasTouch: viewport !== "desktop", isMobile: viewport === "mobile" || viewport === "landscape" });
  await context.addInitScript((language) => { try { localStorage.setItem("semio.volleyball.v2", JSON.stringify({ version: 2, state: { preferences: { language, theme: "system", motion: "system", contrast: "system", textSize: "normal", units: "m", hand: "right", layout: "auto", view: "broadcast", speed: 1, overlap: false }, setup: { discipline: "indoor", role: "S", rotation: 1, serving: false, bestOf: 1 }, session: null } })); } catch {} }, lang);
  const page = await context.newPage();
  const logs = [];
  page.on("console", (message) => message.type() === "error" && logs.push(message.text()));
  page.on("pageerror", (error) => logs.push(String(error)));
  try {
    await page.goto(`${base}/${hash}`, { waitUntil: "load" });
    await page.waitForTimeout(Number(wait));
    await page.screenshot({ path: `${out}/${name}.png` });
    console.log(name, viewport, logs.length ? `ERRORS: ${logs.slice(0, 3).join(" | ")}` : "ok");
  } catch (error) {
    console.log(name, viewport, "FAILED", String(error).slice(0, 120));
  }
  await context.close().catch(() => undefined);
}
await browser.close();
