/** ⏱️ Prints what the map says while it starts. Usage: node watch-start.mjs <origin> <seconds> <screenshot> */
import { launchBrowser } from "../site/tests/browser.mjs";
const [origin, seconds, shot] = process.argv.slice(2);
const { context, close } = await launchBrowser();
try {
  const page = await context.newPage();
  page.on("console", (message) => { if (["error", "warning"].includes(message.type())) console.log("console", message.text().slice(0, 400)); });
  page.on("pageerror", (error) => console.log("page error", error.message));
  await page.goto(`${origin}/map/`);
  let last;
  for (const start = Date.now(); Date.now() - start < Number(seconds) * 1000; await page.waitForTimeout(100)) {
    const text = await page.evaluate(() => [...document.querySelectorAll("[role=status],[role=alert]")].map((node) => node.textContent.trim()).filter(Boolean).join(" | "));
    if (text !== last) console.log(Date.now() - start, last = text);
  }
  await page.screenshot({ path: shot, quality: 60 });
} finally { await close(); }
