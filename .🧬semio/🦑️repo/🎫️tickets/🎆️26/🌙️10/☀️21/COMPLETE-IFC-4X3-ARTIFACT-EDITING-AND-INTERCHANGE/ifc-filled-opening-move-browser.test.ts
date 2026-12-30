/** 🪟 Verifies that a known window follows a coordinated opening move through history. */
import { expect, test } from "bun:test";
import { readFile, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { chromium } from "playwright";
import { captureIfcViewport } from "./ifc-viewport-raster.ts";
import plan from "./ifc-filled-opening-move-browser.json";

const candidate = resolve(process.env.IFC_POC_TEST_DIR ?? join(import.meta.dirname, "🗑️generated/ifc-prototype"));
const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);

test("moves a supported window with its opening and keeps the original native fill records", async () => {
  const source = await readFile(new URL("./" + plan.fixture, import.meta.url));
  const { server, origin } = await serveStaticSite(candidate);
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage({ acceptDownloads: true, viewport: { width: 1200, height: 900 } });
    page.setDefaultTimeout(5000);
    const save = async () => {
      const [file] = await Promise.all([page.waitForEvent("download"), page.locator("#export").click()]);
      return readFile((await file.path())!);
    };
    const rows = (buffer: Buffer) => new Map([...buffer.toString().matchAll(/^#(\d+)=[^\n]+;$/gm)].map(([row, id]) => [id, row]));
    const opening = page.locator("#opening-title"), entity = page.locator("#entity"), viewport = page.locator("#view");
    const completeFrame = () => page.locator("#frame-controls").waitFor({ state: "hidden" });
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#file").waitFor({ state: "visible" });
    await page.locator("#file").setInputFiles({ name: plan.fixture, mimeType: "application/x-ifc", buffer: source });
    await entity.selectOption(plan.opening);
    await page.locator("#view-direction").selectOption("front");
    await opening.click();
    await page.locator("#opening-filling-title").click();
    const glazing = page.getByRole("radio", { name: "Window", exact: true });
    await glazing.focus();
    await glazing.press("Space");
    await page.locator("#opening-filling-name").fill(plan.name);
    await page.getByRole("button", { name: "Create window", exact: true }).click();
    const original = await save();
    await entity.selectOption(plan.opening);
    await completeFrame();
    const first = await captureIfcViewport(viewport);
    await opening.getByText("Edit opening", { exact: true }).click({ timeout: 3000 });
    const move = page.getByRole("button", { name: "Move opening and filling", exact: true });
    await move.waitFor({ state: "visible", timeout: 3000 });
    expect(await opening.textContent()).toBe("Move filled opening");
    for (const field of ["length", "thickness", "height"]) expect(await page.locator("#opening-" + field).isDisabled()).toBe(true);
    await page.locator("#opening-x").fill("99");
    await move.click();
    await page.locator("#status").getByText("Place the opening inside the wall", { exact: false }).waitFor();
    expect(await save()).toEqual(original);
    for (const [direction, offset] of Object.entries(plan.position)) await page.locator("#opening-" + direction).fill(String(offset));
    await move.click();
    const actual = await save(), nextRows = rows(actual), previousRows = rows(original);
    expect([...nextRows.keys()]).toEqual([...previousRows.keys()]);
    expect([...nextRows].filter(([id, row]) => row !== previousRows.get(id)).map(([id]) => id)).toEqual([plan.point]);
    expect(await entity.inputValue()).toBe(plan.opening);
    await completeFrame();
    const next = await captureIfcViewport(viewport);
    expect(next).not.toBe(first);
    await page.locator("#undo").click();
    expect(await save()).toEqual(original);
    await completeFrame();
    expect(await captureIfcViewport(viewport)).toBe(first);
    await page.locator("#redo").click();
    expect(await save()).toEqual(actual);
    await completeFrame();
    expect(await captureIfcViewport(viewport)).toBe(next);
    await page.locator("#file").setInputFiles({ name: "moved-window.ifc", mimeType: "application/x-ifc", buffer: actual });
    await entity.selectOption(plan.opening);
    await opening.click();
    await move.waitFor({ state: "visible" });
    expect(Number(await page.locator("#opening-x").inputValue())).toBe(plan.position.x);
    expect(await page.locator("#opening-length").isDisabled()).toBe(true);
    expect(await page.locator("#undo").isEnabled()).toBe(false);
    expect(await save()).toEqual(actual);
    if (process.env.IFC_CAPTURE_FILLED_MOVE === "1") {
      await writeFile(join(process.env.IFC_CAPTURE_DIR ?? join(import.meta.dirname, "🗑️generated"), "ifc-filled-opening-before-move.ifc"), original);
      await writeFile(join(process.env.IFC_CAPTURE_DIR ?? join(import.meta.dirname, "🗑️generated"), "ifc-filled-opening-after-move.ifc"), actual);
    }
  } finally {
    await browser.close();
    await closeStaticSite(server);
  }
}, 30_000);
