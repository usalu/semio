import {chromium} from "./site-context.ts";

const browser = await chromium.launch({headless: true, args: ["--enable-unsafe-webgpu", "--ignore-gpu-blocklist", ...(process.platform === "darwin" ? ["--use-angle=metal"] : [])]});
const page = await (await browser.newContext({viewport: {width: 1600, height: 1000}})).newPage();
await page.goto(process.env.ENERGY_URL!, {waitUntil: "domcontentloaded"});
await page.waitForSelector("[data-surface-id]", {timeout: 180000});
await page.keyboard.press("F10");
await page.keyboard.press("Escape");
for (let i = 0; i < 80; i++) {
  await page.keyboard.press("Tab");
  const detail = await page.evaluate(() => {
    const e = document.activeElement as HTMLElement;
    const name = e.getAttribute("aria-label") || (e.getAttribute("aria-labelledby") && document.getElementById(e.getAttribute("aria-labelledby")!)?.textContent) || (e as HTMLInputElement).labels?.[0]?.textContent || e.textContent || e.getAttribute("title") || "";
    return name.trim() ? null : {outer: e.outerHTML.slice(0, 1500), parent: e.parentElement?.outerHTML.slice(0, 2000)};
  });
  if (detail) console.log(JSON.stringify(detail));
}
await browser.close();
