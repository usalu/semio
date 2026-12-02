import { chromium, url } from "./journey-kit.ts";
const browser = await chromium.launch();
browser.on("disconnected", () => console.log("browser disconnected"));
const page = await browser.newPage();
page.on("crash", () => console.log("page crashed"));
page.on("close", () => console.log("page closed"));
page.on("pageerror", error => console.log("page error", error.message));
page.on("console", message => { if (message.type() === "error") console.log("console error", message.text().slice(0, 400)); });
try {
  console.log("empty page", await page.evaluate(() => document.readyState));
  const response = await page.goto(url, { waitUntil: "domcontentloaded", timeout: 60000 });
  console.log("HTTP", response?.status());
  for (let i = 0; i < 12; i++) {
    await page.waitForTimeout(5000);
    console.log("tick", i, "title", await page.title(), "body", (await page.locator("body").innerText()).slice(0, 100));
  }
} catch (error) { console.log("failure", String(error)); process.exitCode = 1; }
finally { await browser.close(); }
