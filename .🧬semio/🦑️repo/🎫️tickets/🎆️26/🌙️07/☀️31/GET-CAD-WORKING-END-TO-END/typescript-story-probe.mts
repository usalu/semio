import { chromium } from "playwright";

const browser = await chromium.launch({ channel: "chrome", headless: true });
const page = await browser.newPage();
page.on("console", (message) => console.log("[console]", message.type(), message.text().slice(0, 300)));
page.on("pageerror", (error) => console.log("[pageerror]", error.message.slice(0, 300)));
await page.goto("http://127.0.0.1:6095/iframe.html?id=" + encodeURIComponent("📐️cad--idle") + "&viewMode=story", { waitUntil: "domcontentloaded" });
await page.waitForTimeout(8000);
console.log("[body]", (await page.locator("body").innerText()).slice(0, 300));
await browser.close();
