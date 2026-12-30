/** 📱 Inspects the packed Bitmap example picker on a mobile viewport. */
import { chromium } from "playwright";
import { serveStaticSite } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts";
const { server, origin } = await serveStaticSite(process.argv[2]!);
const browser = await chromium.launch({ headless: true, channel: "chrome" });
try {
  const context = await browser.newContext({ locale: "en", viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true });
  const page = await context.newPage();
  await page.goto(origin + "/bitmap/?example=flowers-24");
  await page.waitForSelector("[data-shell-ready]", { timeout: 120000 });
  await page.waitForTimeout(10000);
  console.log(JSON.stringify(await page.evaluate(() => ({ url: location.href, lang: document.documentElement.lang, picker: document.getElementById("playground.navbar.fixture")?.outerHTML ?? null, body: document.body.innerText.slice(0, 5000), buttons: [...document.querySelectorAll("button,[role=button],[role=combobox]")].map(e => ({ text: e.textContent?.trim().slice(0,100), label: e.getAttribute("aria-label"), id: e.id, html: e.outerHTML.slice(0,500) })).filter(e => e.text || e.label || e.id).slice(0,100) })), null, 2));
  for (const selector of ["#ui\\.menuBar\\.compact", "[aria-label=More]", "#ui\\.mobilePanel\\.toggle"]) {
    const control = page.locator(selector).first();
    if (await control.isVisible()) { await control.tap(); console.log(JSON.stringify({ selector, body: await page.locator("body").innerText(), picker: await page.locator("[id=playground\\.navbar\\.fixture]").count() })); await page.keyboard.press("Escape"); }
  }
  await context.close();
} finally { await browser.close(); server.closeAllConnections(); await new Promise<void>(done => server.close(() => done())); }
