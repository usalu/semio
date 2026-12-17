import { chromium } from "playwright";

const browser = await chromium.launch({ channel: "chrome", headless: true });
try {
  const page = await browser.newPage();
  await page.setContent("<title>Process browser readiness</title><p>ready</p>");
  if (await page.title() !== "Process browser readiness") throw new Error("Browser did not render the readiness page");
  console.log(`Browser launched: ${browser.version()}`);
} finally {
  await browser.close();
}
