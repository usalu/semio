import { expect, test } from "bun:test";
import { chromium } from "playwright";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { makeIfcLargePreviewFixture } from "./ifc-large-preview-fixture.ts";
import vector from "./ifc-large-preview.json";

const directory = resolve(process.env.IFC_POC_TEST_DIR ?? join(import.meta.dirname, "🗑️generated/ifc-prototype"));
const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);

test("a large viewport renders every face and accepts controls during frame preparation", async () => {
  const { server, origin } = await serveStaticSite(directory);
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage();
    await page.addInitScript(() => {
      type Target = { x: number; y: number; area: number };
      const state = { fills: new WeakMap<object, number>(), publications: [] as number[], target: undefined as Target | undefined };
      const points = new WeakMap<object, number[]>();
      const targets = new WeakMap<object, Target>();
      Object.assign(window, { ifcFrameEvidence: state });
      const context = CanvasRenderingContext2D.prototype;
      const fill = context.fill, drawImage = context.drawImage, moveTo = context.moveTo, lineTo = context.lineTo, clearRect = context.clearRect;
      context.clearRect = function (x, y, width, height) {
        if(x===0&&y===0&&width===this.canvas.width&&height===this.canvas.height){state.fills.delete(this.canvas);targets.delete(this.canvas);}
        return clearRect.call(this,x,y,width,height);
      };
      context.moveTo = function (x, y) {
        let path = points.get(this);
        if (!path) { path = []; points.set(this, path); }
        path.length = 0;
        path.push(x, y);
        return moveTo.call(this, x, y);
      };
      context.lineTo = function (x, y) {
        const path = points.get(this);
        if (path && path.length < 6) path.push(x, y);
        return lineTo.call(this, x, y);
      };
      context.fill = function (...args: Parameters<typeof fill>) {
        state.fills.set(this.canvas, (state.fills.get(this.canvas) ?? 0) + 1);
        const path = points.get(this);
        if (path?.length === 6) {
          const [ax, ay, bx, by, cx, cy] = path as [number, number, number, number, number, number];
          const area = Math.abs((bx - ax) * (cy - ay) - (by - ay) * (cx - ax));
          const x = (ax + bx + cx) / 3, y = (ay + by + cy) / 3;
          if (x > 3 && x < this.canvas.width - 3 && y > 3 && y < this.canvas.height - 3 &&
              area > (targets.get(this.canvas)?.area ?? 0)) targets.set(this.canvas, { x, y, area });
        }
        return fill.apply(this, args);
      };
      context.drawImage = function (...args: Parameters<typeof drawImage>) {
        if (this.canvas.id === "view") {
          state.publications.push(state.fills.get(args[0]) ?? 0);
          state.target = targets.get(args[0]);
        }
        return (Reflect.apply(drawImage, this, args) as void);
      };
    });
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#editor").waitFor({ state: "visible" });
    const canvas = page.locator("#view");
    const progress = page.locator("#frame-progress");
    const stop = page.locator("#frame-stop");
    const total = vector.occurrences * vector.trianglesPerOccurrence;
    await page.locator("#file").setInputFiles({ name: "many-beams.ifc", mimeType: "application/x-ifc", buffer: await makeIfcLargePreviewFixture() });
    await page.waitForFunction(() => /^(Ready|Could not complete)/.test(document.querySelector("#status")?.textContent ?? ""), undefined, { timeout: 90000 });
    expect(await page.locator("#status").textContent()).toBe("Ready · 0 diagnostics");
    await progress.waitFor({ state: "visible", timeout: 15000 });
    await stop.click();
    expect(await progress.isVisible()).toBe(false);
    await page.evaluate(() => { (window as unknown as { ifcFrameEvidence: { publications: number[] } }).ifcFrameEvidence.publications.length = 0; });
    await page.locator("#left").click();
    await page.waitForFunction(() => (window as unknown as { ifcFrameEvidence: { publications: number[] } }).ifcFrameEvidence.publications.length > 0, undefined, { timeout: 90000 });
    await progress.waitFor({ state: "hidden", timeout: 90000 });
    await page.locator("#download-preview:enabled").waitFor({ timeout: 90000 });
    const baseline = await canvas.evaluate((surface: HTMLCanvasElement) => surface.toDataURL());
    const previousPublications = await page.evaluate(() => (window as unknown as { ifcFrameEvidence: { publications: number[] } }).ifcFrameEvidence.publications.length);
    await page.locator("#right").click();
    await progress.waitFor({ state: "visible" });
    await page.locator("#left").click();
    await page.waitForFunction(count => (window as unknown as { ifcFrameEvidence: { publications: number[] } }).ifcFrameEvidence.publications.length > count, previousPublications, { timeout: 90000 });
    await progress.waitFor({ state: "hidden", timeout: 90000 });
    await page.locator("#download-preview:enabled").waitFor({ timeout: 90000 });
    const publish = await page.evaluate(() => (window as unknown as { ifcFrameEvidence: { publications: number[] } }).ifcFrameEvidence.publications);
    expect(publish.length).toBeGreaterThan(previousPublications);
    expect(publish.at(-1)).toBe(total);
    expect(await canvas.evaluate((surface: HTMLCanvasElement) => surface.toDataURL())).toBe(baseline);
    const opaquePixels = await canvas.evaluate((surface: HTMLCanvasElement) => {
      const pixels = surface.getContext("2d")!.getImageData(0, 0, surface.width, surface.height).data;
      return pixels.reduce((count, channel, index) => count + (index % 4 === 3 && channel !== 0 ? 1 : 0), 0);
    });
    expect(opaquePixels).toBeGreaterThan(500);
    const selection = page.locator("#entity");
    const previous = await selection.inputValue();
    await canvas.scrollIntoViewIfNeeded();
    const click = await canvas.evaluate((surface: HTMLCanvasElement) => {
      const evidence = (window as unknown as { ifcFrameEvidence: { target?: { x: number; y: number } } }).ifcFrameEvidence;
      if (!evidence.target) return null;
      const box = surface.getBoundingClientRect();
      return {
        x: box.left + surface.clientLeft + evidence.target.x * surface.clientWidth / surface.width,
        y: box.top + surface.clientTop + evidence.target.y * surface.clientHeight / surface.height,
      };
    });
    expect(click).not.toBeNull();
    await page.mouse.click(click!.x, click!.y);
    await page.waitForFunction(previous => {
      const current = document.querySelector<HTMLSelectElement>("#entity");
      return current?.value !== previous && current?.selectedOptions[0]?.textContent?.includes("IFCBEAM");
    }, previous, { timeout: 5000 });
  } finally {
    await browser.close();
    await closeStaticSite(server);
  }
}, 180000);
