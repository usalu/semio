import { chromium } from "playwright";
import { strict as assert } from "node:assert";

const browser = await chromium.launch({ headless: true });
try {
  const page = await browser.newPage();
  await page.setContent("<button>Go</button>");
  await page.evaluate(() => {
    const button = document.querySelector("button")!;
    (window as any).events = [];
    button.addEventListener("keydown", (event) => {
      (window as any).events.push("key " + event.key);
      if ((window as any).cancel) event.preventDefault();
    });
    button.addEventListener("click", () => (window as any).events.push("click"));
  });
  await page.locator("button").focus();
  await page.keyboard.press("Enter");
  assert.deepEqual(await page.evaluate(() => (window as any).events), ["key Enter", "click"]);
  await page.evaluate(() => { (window as any).events = []; (window as any).cancel = true; });
  await page.keyboard.press("Enter");
  assert.deepEqual(await page.evaluate(() => (window as any).events), ["key Enter"]);
  await page.evaluate(() => { (window as any).events = []; (window as any).cancel = false; document.querySelector("button")!.dispatchEvent(new KeyboardEvent("keydown", { key: "Enter", bubbles: true, cancelable: true })); });
  assert.deepEqual(await page.evaluate(() => (window as any).events), ["key Enter"]);
  console.log("Chromium: native Enter clicks; cancelled and synthetic keydowns do not");
} finally { await browser.close(); }
