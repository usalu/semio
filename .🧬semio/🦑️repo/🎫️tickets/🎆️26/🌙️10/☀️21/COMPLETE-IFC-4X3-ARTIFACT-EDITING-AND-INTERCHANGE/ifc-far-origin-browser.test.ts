import { expect, test } from "bun:test";
import { readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { chromium } from "playwright";
import { Box3, Matrix4, Vector3 } from "three";

const directory = resolve(process.env.IFC_POC_TEST_DIR ?? join(import.meta.dirname, "🗑️generated/ifc-far-origin"));
const { serveStaticSite, closeStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);

test("far-origin wall frames, clips, picks, and exports without rewriting", async () => {
  const { server, origin } = await serveStaticSite(directory);
  const browser = await chromium.launch();
  try {
    const source = await readFile(join(directory, "wall.ifc"), "utf8");
    expect(source).toContain("#9=IFCLOCALPLACEMENT($,#4);");
    const translation = 1000000000.1;
    const records = `#100=IFCCARTESIANPOINT((${translation},${translation},${translation}));\n#101=IFCAXIS2PLACEMENT3D(#100,#2,#3);\n`;
    const relocated = source.replace("#9=IFCLOCALPLACEMENT($,#4);", "#9=IFCLOCALPLACEMENT($,#101);");
    const tail = relocated.lastIndexOf("ENDSEC;");
    const bytes = Buffer.from(relocated.slice(0, tail) + records + relocated.slice(tail));
    const box = new Box3(new Vector3(-2, -.1, 0), new Vector3(2, .1, 3)).applyMatrix4(new Matrix4().makeTranslation(translation, translation, translation));
    const page = await browser.newPage({ acceptDownloads: true, viewport: { width: 1280, height: 900 } });
    const errors: string[] = [];
    page.on("pageerror", error => errors.push(error.message));
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#editor").waitFor({ state: "visible" });
    await page.locator("#file").setInputFiles({ name: "far.ifc", mimeType: "application/x-ifc", buffer: bytes });
    await page.locator("#entity option[value='16']").waitFor({ state: "attached" });
    await page.locator("#section-enabled").waitFor({ state: "visible" });
    await page.locator("#view-direction").selectOption("front");
    expect(Number(await page.locator("#section-offset").getAttribute("min"))).toBe(box.min.x);
    expect(Number(await page.locator("#section-offset").getAttribute("max"))).toBe(box.max.x);
    const settle = () => page.evaluate(() => new Promise<void>(resolve => requestAnimationFrame(() => requestAnimationFrame(() => resolve()))));
    const canvas = page.locator("#view");
    const sample = () => canvas.evaluate((surface: HTMLCanvasElement) => {
      const scale = Math.min(surface.width, surface.height) * .35, ctx = surface.getContext("2d")!;
      return [-1, 1].map(x => ctx.getImageData(Math.round(surface.width / 2 + x / 2 * scale), Math.round(surface.height / 2), 1, 1).data[3]);
    });
    const click = async (x: number) => {
      const point = await canvas.evaluate((surface: HTMLCanvasElement, value) => {
        const rect = surface.getBoundingClientRect(), scale = Math.min(surface.width, surface.height) * .35;
        return { x: rect.left + surface.clientLeft + (surface.width / 2 + value / 2 * scale) * surface.clientWidth / surface.width, y: rect.top + surface.clientTop + surface.height / 2 * surface.clientHeight / surface.height };
      }, x);
      await page.mouse.click(point.x, point.y);
    };
    await settle();
    expect(await sample()).toEqual([255, 255]);
    await page.locator("#section-enabled").check();
    await page.locator("#section-offset").fill(String(translation));
    await page.locator("#section-side").selectOption("positive");
    await settle();
    expect(await sample()).toEqual([0, 255]);
    await page.locator("#entity").selectOption("8");
    await click(-1);
    expect(await page.locator("#entity").inputValue()).toBe("8");
    await click(1);
    await page.waitForFunction(() => document.querySelector<HTMLSelectElement>("#entity")?.value === "16");
    await page.locator("#section-side").selectOption("negative");
    await settle();
    expect(await sample()).toEqual([255, 0]);
    const [download] = await Promise.all([page.waitForEvent("download"), page.locator("#export").click()]);
    expect(await readFile((await download.path())!)).toEqual(bytes);
    expect(errors).toEqual([]);
  } finally {
    await browser.close();
    await closeStaticSite(server);
  }
}, 120000);
