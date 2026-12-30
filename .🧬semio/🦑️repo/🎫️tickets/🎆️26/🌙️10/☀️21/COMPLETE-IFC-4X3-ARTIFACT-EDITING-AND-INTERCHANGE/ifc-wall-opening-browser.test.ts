/** 🪟 Verifies the actual wall opening preview and native STEP history. */
import { expect, test } from "bun:test";
import { readFile, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { chromium } from "playwright";
import vector from "./ifc-wall-opening-author-cases.json";

const candidate = resolve(process.env.IFC_POC_TEST_DIR ?? join(import.meta.dirname, "🗑️generated/ifc-prototype"));
const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);

test("a native opening cuts the selected wall and preserves STEP bytes on undo", async () => {
  const { server, origin } = await serveStaticSite(candidate);
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage({ acceptDownloads: true, viewport: { width: 1200, height: 900 } });
    page.setDefaultTimeout(5000);
    const save = async () => {
      const [file] = await Promise.all([page.waitForEvent("download"), page.locator("#export").click()]);
      return readFile((await file.path())!);
    };
    const centre = (opaque: boolean) => page.waitForFunction(value => {
      const canvas = document.querySelector<HTMLCanvasElement>("#view");
      const alpha = canvas?.getContext("2d")?.getImageData(Math.floor(canvas.width / 2), Math.floor(canvas.height / 2), 1, 1).data[3];
      return alpha !== undefined && (alpha > 127) === value;
    }, opaque);
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#sample").click();
    const host = page.locator("#entity"), author = page.locator("#opening-authoring");
    await host.selectOption("16");
    await page.locator("#view-direction").selectOption("front");
    await centre(true);
    const before = await save();
    await author.locator(":scope > summary").click({ timeout: 3000 });
    const [x, y, z] = vector.opening.localOrigin;
    const { length, thickness, height } = vector.opening;
    for (const [field, value] of Object.entries({ x, y, z, length, thickness, height })) {
      await page.locator("#opening-" + field).fill(String(value));
    }
    const create = author.getByRole("button", { name: "Create opening", exact: true });
    await page.locator("#opening-x").fill(String(length * 10));
    await create.click();
    await page.locator("#status", { hasText: "Place the opening inside the wall" }).waitFor();
    await centre(true);
    expect(await save()).toEqual(before);
    await page.locator("#opening-x").fill(String(x));
    await create.click();
    await centre(false);
    expect(await host.inputValue()).toBe("16");
    const after = await save();
    const step = after.toString();
    const opening = step.match(/#([1-9][0-9]*)=IFCOPENINGELEMENT\(/u);
    expect(opening).not.toBeNull();
    expect(step).toMatch(new RegExp("IFCRELVOIDSELEMENT\\([^\\n]*,#16,#" + opening?.[1] + "\\);", "u"));
    expect(step).not.toContain("IFCRELCONTAINEDINSPATIALSTRUCTURE");
    await page.locator("#undo").click();
    await centre(true);
    expect(await save()).toEqual(before);
    await page.locator("#redo").click();
    await centre(false);
    expect(await save()).toEqual(after);
    await page.locator("#undo").click();
    await centre(true);
    await page.locator("#opening-z").fill(String(vector.floorOpening.bottom));
    await page.locator("#opening-height").fill(String(vector.floorOpening.height));
    await create.click();
    await centre(false);
    const floorOpening = await save();
    expect(floorOpening.toString()).toMatch(/IFCRELVOIDSELEMENT\([^\n]*,#16,#[1-9][0-9]*\);/u);
    await page.locator("#undo").click();
    await centre(true);
    expect(await save()).toEqual(before);
    if (process.env.IFC_CAPTURE_OPENING === "1") {
      await writeFile(join(import.meta.dirname, "🗑️generated/ifc-wall-opening-browser.ifc"), after);
      await writeFile(join(import.meta.dirname, "🗑️generated/ifc-wall-opening-browser-floor.ifc"), floorOpening);
    }
  } finally {
    await browser.close();
    await closeStaticSite(server);
  }
}, 30_000);
