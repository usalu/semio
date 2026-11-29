const assert = require("node:assert/strict");
const { chromium } = require("playwright");

const url = process.env.STAFFAGE_URL ?? "http://127.0.0.1:6071/#/playground";

async function verify(browser, viewport, tab) {
  const page = await browser.newPage({ viewport, hasTouch: viewport.width < 640, reducedMotion: "reduce" });
  await page.goto(url + (tab === "plan" ? "/plan" : ""));
  const panel = page.locator(`[data-stage="${tab}"]`);
  const stage = panel.locator(":scope > [data-staffage-scroll]");
  const selector = `[data-stage="${tab}"] > [data-staffage-scroll]`;
  const settled = (overflow) => page.waitForFunction(({ selector, overflow }) => {
    const element = document.querySelector(selector);
    if (!element || element.clientWidth === 0) return false;
    const horizontal = element.scrollWidth > element.clientWidth + 1;
    return horizontal === overflow && element.hasAttribute("data-scroll-overflow") === overflow;
  }, { selector, overflow });

  await settled(false);
  const settings = page.locator("summary", { hasText: "Scene settings" });
  await settings.click();
  await page.getByRole("textbox", { name: "Ground length" }).fill("200");
  if (tab === "plan") await page.getByRole("textbox", { name: "Ground depth" }).fill("2");
  await page.getByRole("checkbox", { name: "100 % = print size" }).check();
  await settings.click();
  await settled(true);

  const scrollbar = await stage.evaluate((element) => ({
    gutter: element.offsetHeight - element.clientHeight,
    size: getComputedStyle(element, "::-webkit-scrollbar").height,
    overlay: Boolean(element.querySelector('[aria-orientation="horizontal"]')),
  }));
  assert(scrollbar.overlay || (scrollbar.gutter > 0 && parseFloat(scrollbar.size) >= 12));

  const box = await stage.boundingBox();
  await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
  await page.mouse.wheel(300, 0);
  await page.waitForFunction((selector) => {
    const element = document.querySelector(selector);
    return element.scrollLeft > 50 && element.hasAttribute("data-scroll-active") && getComputedStyle(element.parentElement).outlineWidth === "2px";
  }, selector);
  const left = await stage.evaluate((element) => element.scrollLeft);
  await stage.focus();
  assert.equal(await stage.getAttribute("tabindex"), "0");
  await page.keyboard.press("ArrowRight");
  await page.waitForFunction(({ selector, left }) => document.querySelector(selector).scrollLeft > left, { selector, left });

  await page.addStyleTag({ content: `${selector}::-webkit-scrollbar { display: none !important; }` });
  const overlay = stage.getByRole("scrollbar");
  await overlay.waitFor();
  const bar = await overlay.boundingBox();
  assert(bar.height >= 12 && Math.abs(bar.y + bar.height - box.y - box.height) <= 1);
  const beforeDrag = await stage.evaluate((element) => element.scrollLeft);
  await page.mouse.move(bar.x + bar.width / 3, bar.y + bar.height / 2);
  await page.mouse.down();
  await page.mouse.move(bar.x + bar.width / 2, bar.y + bar.height / 2, { steps: 4 });
  await page.mouse.up();
  assert(await stage.evaluate((element) => element.scrollLeft) > beforeDrag + 50);
  await overlay.focus();
  await page.keyboard.press("End");
  await page.waitForFunction((selector) => {
    const element = document.querySelector(selector);
    return element.scrollLeft === element.scrollWidth - element.clientWidth;
  }, selector);

  await settings.click();
  await page.getByRole("textbox", { name: "Custom 1 :" }).fill("1");
  await page.getByRole("button", { name: "Fit to width" }).click();
  await settings.click();
  await settled(false);
  assert.equal(await stage.getAttribute("tabindex"), null);
  assert.equal(await stage.evaluate((element) => element.scrollLeft), 0);
  assert.equal(await overlay.count(), 0);
  if (tab === "plan") {
    await page.getByRole("button", { name: /^Place .* on the ground line$/ }).first().click();
    await page.getByRole("textbox", { name: /^Yaw/ }).fill("90");
    await stage.locator('[data-yaw-deg="90"]').waitFor({ state: "attached" });
    await settled(false);
  }
  const track = scrollbar.overlay ? "persistent overlay track" : "native track";
  console.log(`${tab}, ${viewport.width} × ${viewport.height}: ${track}, overlay drag, wheel, keyboard, panel outline and fit`);
  await page.close();
}

async function main() {
  const browser = await chromium.launch(process.env.STAFFAGE_CHROME_CHANNEL ? { channel: process.env.STAFFAGE_CHROME_CHANNEL } : {});
  try {
    await verify(browser, { width: 1380, height: 900 }, "section");
    await verify(browser, { width: 390, height: 844 }, "plan");
  } finally {
    await browser.close();
  }
}

main().catch(error => { console.error(error); process.exitCode = 1; });
