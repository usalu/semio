import { chromium } from "@playwright/test";

const browser = await chromium.launch({ channel: "chrome", args: ["--disable-dev-shm-usage"] });
try {
  const page = await browser.newPage({ locale: "en-US", viewport: { width: 1600, height: 1000 } });
  page.on("console", message => console.log(`console ${message.type()}: ${message.text()}`));
  page.on("pageerror", error => console.log(`pageerror: ${error.message}`));
  page.on("crash", () => console.log("page crashed"));
  page.on("requestfailed", request => console.log(`failed ${request.url()}: ${request.failure()?.errorText}`));
  page.on("response", response => { if (response.status() >= 400) console.log(`http ${response.status()}: ${response.url()}`); });
  await page.goto("http://127.0.0.1:6322/?example=demo&role=editor", { waitUntil: "domcontentloaded", timeout: 90000 });
  await page.waitForTimeout(30000);
  await page.getByRole("button", { name: "Artifact", exact: true }).click();
  await page.waitForTimeout(5000);
  console.log((await page.locator("body").innerText()).slice(0, 10000));
} finally {
  await browser.close();
}
