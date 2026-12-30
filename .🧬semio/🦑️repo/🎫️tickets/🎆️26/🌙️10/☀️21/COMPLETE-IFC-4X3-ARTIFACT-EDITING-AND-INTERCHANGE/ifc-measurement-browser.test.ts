import { expect, test } from "bun:test";
import { chromium } from "playwright";
import { Box3, Vector3 } from "three";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import vector from "./ifc-measurement.json";

const directory = resolve(process.env.IFC_POC_TEST_DIR ?? join(import.meta.dirname, "🗑️generated/ifc-prototype"));
const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);

test("viewport measurement returns IFC world distance and clears on a new document", async () => {
  const { server, origin } = await serveStaticSite(directory);
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage({ viewport: { width: 1100, height: 900 } });
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#sample").click();
    const status = page.locator("#status"), view = page.locator("#view"), button = page.locator("#measure");
    await page.waitForFunction(() => document.querySelector("#status")?.textContent?.startsWith("Ready"));
    expect(await status.textContent()).toContain("Ready");
    await button.click({ timeout: 5000 });
    expect(await button.getAttribute("aria-pressed")).toBe("true");
    await page.waitForFunction(() => !document.querySelector<HTMLButtonElement>("#download-preview")?.disabled);
    await view.scrollIntoViewIfNeeded();
    const geometry = await view.evaluate((canvas: HTMLCanvasElement) => {
      const box = canvas.getBoundingClientRect();
      return { x: box.left + canvas.clientLeft, y: box.top + canvas.clientTop, width: canvas.clientWidth, height: canvas.clientHeight };
    });
    const center = new Vector3(...vector.center as [number, number, number]);
    const dimensions = new Box3(new Vector3(-2, -0.1, 0), new Vector3(2, 0.1, 3));
    const selected = vector.points.map(values => new Vector3(...values as [number, number, number]));
    expect(dimensions.containsPoint(selected[0]!) && dimensions.containsPoint(selected[1]!)).toBe(true);
    expect(selected[0]!.distanceTo(selected[1]!)).toBe(vector.metres);
    for (const point of selected) {
      const projected = point.clone().sub(center).divideScalar(vector.radius)
        .applyAxisAngle(new Vector3(0, 0, 1), vector.camera.yaw)
        .applyAxisAngle(new Vector3(1, 0, 0), -vector.camera.pitch);
      const scale = Math.min(geometry.width, geometry.height) * 0.35;
      const x = geometry.x + geometry.width / 2 + projected.x * scale;
      const y = geometry.y + geometry.height / 2 - projected.z * scale;
      expect(await view.evaluate((canvas, { x, y }) => document.elementFromPoint(x, y) === canvas, { x, y })).toBe(true);
      await page.mouse.click(x, y);
    }
    const result = page.locator("#measure-status");
    await page.waitForFunction(() => document.querySelector("#measure-status")?.textContent?.endsWith(" m"));
    const measured = await result.textContent();
    expect(Math.abs(Number(measured!.slice(0, -2)) - vector.metres)).toBeLessThan(vector.tolerance);
    await page.locator("#measure-clear").click();
    expect(await result.textContent()).toContain("Choose the first point");
    await page.locator("#measure-center").click();
    expect(await result.textContent()).toContain("Choose the second point");
    await page.locator("#new-edition").selectOption(vector.edition);
    await page.locator("#new-document").click();
    await page.waitForFunction(() => document.querySelector("#status")?.textContent?.startsWith("No supported geometry"));
    expect(await result.isVisible()).toBe(false);
    expect(await button.getAttribute("aria-pressed")).toBe("false");
  } finally {
    await browser.close();
    await closeStaticSite(server);
  }
}, 120000);
