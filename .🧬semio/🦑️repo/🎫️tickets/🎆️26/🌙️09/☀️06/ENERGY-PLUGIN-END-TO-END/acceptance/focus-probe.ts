import { chromium } from "playwright";
const browser = await chromium.launch({ headless: true, ...(process.platform === "darwin" ? { executablePath: "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" } : {}), args: ["--enable-unsafe-webgpu", "--ignore-gpu-blocklist", ...(process.platform === "darwin" ? ["--use-angle=metal"] : [])] });
try {
  const page = await browser.newPage({ viewport: { width: 1440, height: 900 } });
  await page.goto("http://127.0.0.1:18754/", { waitUntil: "domcontentloaded" });
  await page.locator('[data-surface-id]').first().waitFor({ timeout: 120000 });
  for (let i=0;i<100;i++) {
    await page.keyboard.press("Tab");
    const info = await page.evaluate(() => { const e=document.activeElement as HTMLElement; return { id:e.id, tag:e.tagName, attrs:Object.fromEntries([...e.attributes].filter(a => !a.name.endsWith("json")).map(a=>[a.name,a.value])), parent:e.parentElement?.outerHTML.slice(0,700), text:e.textContent?.trim().slice(0,100) }; });
    if (info.id.includes("_r_23_") || (info.tag === "DIV" && !info.attrs["aria-label"] && !info.attrs["aria-labelledby"])) console.log(JSON.stringify({ i, ...info }));
  }
} finally { await browser.close(); }
