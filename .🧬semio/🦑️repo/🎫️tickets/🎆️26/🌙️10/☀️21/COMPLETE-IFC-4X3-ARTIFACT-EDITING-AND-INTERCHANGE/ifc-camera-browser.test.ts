import { expect, test } from "bun:test";
import { chromium } from "playwright";
import { createHash } from "node:crypto";
import type { Locator } from "playwright";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const directory = resolve(process.env.IFC_POC_TEST_DIR ?? join(import.meta.dirname, "🗑️generated/ifc-prototype"));
const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);

async function frame(view: Locator): Promise<string> {
  const image = await view.evaluate((canvas: HTMLCanvasElement) => new Promise<string>(resolve => {
    requestAnimationFrame(() => requestAnimationFrame(() => resolve(canvas.toDataURL())));
  }));
  return createHash("sha256").update(image).digest("hex");
}

test("the IFC camera pans, fits, and accepts viewport keyboard commands", async () => {
  const { server, origin } = await serveStaticSite(directory);
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage({ viewport: { width: 900, height: 720 } });
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#sample").click();
    await page.locator("#entity").selectOption("16");
    const view = page.locator("#view"), pan = page.locator("#pan"), fit = page.locator("#fit");
    await fit.click();
    const original = await frame(view);
    const drag = async () => {
      await view.scrollIntoViewIfNeeded();
      const box = (await view.boundingBox())!;
      await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
      await page.mouse.down();
      await page.mouse.move(box.x + box.width / 2 + 60, box.y + box.height / 2 + 20, { steps: 4 });
      await page.mouse.up();
    };
    await pan.click({ timeout: 5000 });
    expect(await pan.getAttribute("aria-pressed")).toBe("true");
    await drag();
    const shifted = await frame(view);
    expect(shifted).not.toEqual(original);
    expect(await page.locator("#entity").inputValue()).toBe("16");
    await fit.click();
    expect(await frame(view)).toEqual(original);
    await view.focus();
    await page.keyboard.press("Shift+ArrowLeft");
    expect(await frame(view)).not.toEqual(original);
    await page.keyboard.press("Home");
    expect(await frame(view)).toEqual(original);
    await page.keyboard.press("+");
    expect(await frame(view)).not.toEqual(original);
    await pan.click();
    await drag();
    await fit.click();
    const rotatedFit = await frame(view);
    expect(rotatedFit).not.toEqual(original);
    await view.focus();
    await page.keyboard.press("Home");
    expect(await frame(view)).toEqual(rotatedFit);
  } finally {
    await browser.close();
    await closeStaticSite(server);
  }
}, 120000);

test("the mobile IFC camera pinches and pans without changing product selection", async () => {
  const { server, origin } = await serveStaticSite(directory);
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage({ viewport: { width: 390, height: 844 }, hasTouch: true });
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#sample").click();
    const entity = page.locator("#entity"), view = page.locator("#view");
    await entity.selectOption("16");
    await page.locator("#fit").click();
    await view.scrollIntoViewIfNeeded();
    const original = await frame(view);
    const box = (await view.boundingBox())!;
    const x = box.x + box.width / 2, y = box.y + box.height / 2;
    const touch = await page.context().newCDPSession(page);
    await touch.send("Input.dispatchTouchEvent", { type: "touchStart", touchPoints: [{ x: x - 35, y, id: 1 }, { x: x + 35, y, id: 2 }] });
    await touch.send("Input.dispatchTouchEvent", { type: "touchMove", touchPoints: [{ x: x - 55, y: y + 20, id: 1 }, { x: x + 75, y: y + 20, id: 2 }] });
    await touch.send("Input.dispatchTouchEvent", { type: "touchEnd", touchPoints: [] });
    expect(await frame(view)).not.toEqual(original);
    expect(await entity.inputValue()).toBe("16");
    await page.locator("#fit").click();
    expect(await frame(view)).toEqual(original);
  } finally {
    await browser.close();
    await closeStaticSite(server);
  }
}, 120000);
