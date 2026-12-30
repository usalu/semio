import { loadavg } from "node:os";
import { chromium } from "playwright";

const browser = await chromium.launch({ channel: "chrome" });
const samples: number[] = [];
for (let run = 0; run < 3; run += 1) {
  const context = await browser.newContext({ viewport: { width: 375, height: 812 }, locale: "de-DE", isMobile: true, hasTouch: true });
  const page = await context.newPage();
  await page.goto("http://localhost:6310/block5d/");
  await page.waitForSelector("[data-semio-os-ready]", { state: "attached" });
  await page.locator("[data-semio-document-switch]").waitFor({ state: "hidden" });
  const tab = page.getByRole("tab", { name: "Welt", exact: true });
  const mesh = page.waitForResponse(response => response.url().endsWith(".glb"));
  const started = Date.now();
  await tab.tap();
  await mesh;
  samples.push(Date.now() - started);
  await context.close();
}
console.log(JSON.stringify({ tapToMeshResponseMs: samples, median: samples.sort((a, b) => a - b)[1], load: loadavg()[0] }));
await browser.close();
