import { expect, test } from "bun:test";
import { chromium } from "playwright";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { makeIfcTexturePreviewFixture } from "./ifc-texture-preview-fixture.ts";
import vector from "./ifc-texture-preview.json";

const directory = resolve(process.env.IFC_POC_TEST_DIR ?? join(import.meta.dirname, "🗑️generated/ifc-prototype"));
const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);

test("the actual type preview renders each IFC texture corner in orientation", async () => {
  const { server, origin } = await serveStaticSite(directory);
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage();
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#editor").waitFor({ state: "visible" });
    const file = page.locator("#file");
    const entity = page.locator("#entity");
    const view = page.locator("#view");
    const open = async () => {
      await entity.selectOption(vector.typeId);
      await page.locator("#type-preview").click();
      await page.waitForFunction(() => document.querySelector("#status")?.textContent?.startsWith("Type geometry"));
      await view.screenshot();
    };
    await file.setInputFiles({ name: "texture-corners.ifc", mimeType: "application/x-ifc", buffer: await makeIfcTexturePreviewFixture() });
    await open();
    const readColours = () => view.evaluate((canvas: HTMLCanvasElement, points) => {
      const { width, height } = canvas;
      const scale = Math.min(width, height) * 0.35;
      const cos = Math.cos(0.7), sin = Math.sin(0.7), pitch = Math.sin(0.5);
      const ctx = canvas.getContext("2d")!;
      return points.map(([x, y]) => {
        const px = Math.round(width / 2 + (cos * x - sin * y) * scale);
        const py = Math.round(height / 2 + pitch * (sin * x + cos * y) * scale);
        return [...ctx.getImageData(px, py, 1, 1).data];
      });
    }, vector.expectedPixels.map(pixel => pixel.xy));
    const colours = vector.expectedPixels.map(pixel => pixel.rgba);
    expect(await readColours()).toEqual(colours);
    expect(await page.locator("#status").textContent()).toContain("Pixel texture");
    await file.setInputFiles(vector.fixture);
    await open();
    expect(await page.locator("#status").textContent()).toContain("Texture transform unsupported");
    await file.setInputFiles({ name: "placed-texture-corners.ifc", mimeType: "application/x-ifc", buffer: await makeIfcTexturePreviewFixture({ placed: true }) });
    await entity.selectOption("1001");
    await page.waitForFunction(() => document.querySelector("#status")?.textContent?.startsWith("Ready"));
    await view.screenshot();
    expect(await readColours()).toEqual(colours);
    expect(await page.locator("#status").textContent()).toContain("Pixel texture");
  } finally {
    await browser.close();
    await closeStaticSite(server);
  }
}, 120000);
