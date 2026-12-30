/** 🧪️ Drives the block 2D canvas fixture with real touch input on a 375 by 812 screen: pan, pinch, handle drag, marquee and page scroll. */
import { chromium } from "playwright";

const browser = await chromium.launch({ channel: "chrome" });
const context = await browser.newContext({ viewport: { width: 375, height: 812 }, hasTouch: true, isMobile: true, deviceScaleFactor: 2 });
const page = await context.newPage();
page.on("pageerror", (error) => console.log("pageerror", error.message));
await page.goto("http://127.0.0.1:8765/index.html");
await page.waitForSelector("[data-drawing-surface] canvas");
await page.waitForTimeout(1500);
const cdp = await context.newCDPSession(page);
const touch = (type: "touchStart" | "touchMove" | "touchEnd", points: readonly (readonly [number, number])[]) => cdp.send("Input.dispatchTouchEvent", { type, touchPoints: points.map(([x, y], id) => ({ x, y, id })) });

async function gesture(name: string, from: readonly (readonly [number, number])[], to: readonly (readonly [number, number])[]) {
  await page.evaluate(() => ((window as unknown as { sent: unknown[] }).sent.length = 0));
  await touch("touchStart", from);
  for (let step = 1; step <= 10; step += 1) {
    await touch("touchMove", from.map(([x, y], at) => [x + ((to[at]![0] - x) * step) / 10, y + ((to[at]![1] - y) * step) / 10] as const));
    await page.waitForTimeout(30);
  }
  await touch("touchEnd", []);
  await page.waitForTimeout(800);
  const seen = await page.evaluate(() => {
    const sent = (window as unknown as { sent: { action: string; args: Record<string, unknown> }[] }).sent;
    const cameras = sent.filter((entry) => entry.action === "setCamera");
    return { actions: sent.filter((entry) => entry.action !== "setCamera"), camera: cameras.at(-1)?.args.camera ?? null, scroll: [window.scrollX, window.scrollY] };
  });
  console.log(name, JSON.stringify(seen));
}

const width = (await page.locator("[data-drawing-surface]").boundingBox())!.width;
const centre = [width / 2, 200] as const;
const at = (x: number, y: number) => [centre[0] + x * 3, centre[1] + y * 3] as const;
console.log("surface width", width, "scroll height", await page.evaluate(() => document.documentElement.scrollHeight));
await gesture("one finger on empty", [[60, 350]], [[60, 290]]);
await page.reload();
await page.waitForTimeout(1500);
await gesture("two fingers apart", [[centre[0] - 30, 330], [centre[0] + 30, 330]], [[centre[0] - 90, 330], [centre[0] + 90, 330]]);
await page.reload();
await page.waitForTimeout(1500);
await gesture("press and drag handle b", [at(36, 0)], [[at(36, 0)[0] + 15, at(36, 0)[1] - 60]]);
await gesture("drag selected handle b", [at(36, 0)], [[at(36, 0)[0], at(36, 0)[1] + 60]]);
console.log("gesture bar", await page.locator("[data-gesture-bar] button").allTextContents());
const add = page.locator('[data-gesture-command="add"]');
if (await add.count()) {
  await add.tap();
  await gesture("one finger with add to selection", [[20, 60]], [[width - 20, 360]]);
}
await gesture("control: one finger below the canvas scrolls the page", [[180, 700]], [[180, 500]]);
await browser.close();
